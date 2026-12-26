#!/usr/bin/env python3
"""tree-sitter-rust による module tree と参照の収集。"""
from __future__ import annotations

from functools import lru_cache
import re
import tomllib
from dataclasses import dataclass
from pathlib import Path
from tree_sitter import Language, Parser
import tree_sitter_rust
from rust_module_resolver import module_file
from rust_references import references

from rust_cfg import classify, active

PATH = re.compile(r'path\s*=\s*"([^"]+)"')
PATH_REF = re.compile(r"(?:crate|self|super)(?:::[A-Za-z_][A-Za-z0-9_]*)+")


@dataclass(frozen=True)
class Source:
    path: Path
    module: tuple[str, ...]
    scope: str
    feature: str
    node: object | None = None
    base: Path | None = None


@dataclass(frozen=True)
class Edge:
    source: Source
    line: int
    symbol: str
    target: tuple[str, ...] | None
    unresolved: bool
    visibility: bool = False


def syntax_parser():
    # 共有範囲は1回の解析のみ。構成依存の cfg と参照は毎回解決する。
    return lru_cache(maxsize=4096)(Parser(Language(tree_sitter_rust.language())).parse)


class RustAst:
    def __init__(self, crate: Path, feature: str = "all-features", parse_source=None) -> None:
        self.crate = crate
        self.src = crate / "src"
        self.feature = feature
        self.features = set() if feature == "none" else set(feature.split(","))
        self.parse_source = parse_source or syntax_parser()
        self.modules: set[tuple[str, ...]] = {()}
        self.macros = []
        self.sources: list[Source] = []
        self.edges: list[Edge] = []
        self.graph: dict[tuple[str, ...], set[tuple[str, ...]]] = {}
        self._visited: set[tuple[Path, tuple[str, ...], str]] = set()

    def parse(self) -> "RustAst":
        if not (self.src / "lib.rs").is_file():
            raise ValueError("missing Rust crate root")
        roots = [self.src / "lib.rs", *sorted((self.src / "bin").glob("*.rs"))]
        roots.extend(sorted((self.src / "bin").glob("*/main.rs")))
        manifest = self.crate / "Cargo.toml"
        if manifest.is_file():
            for target in tomllib.loads(manifest.read_text()).get("bin", []):
                if "path" not in target:
                    continue
                path = self.crate / target["path"]
                if path in roots:
                    roots.remove(path)
                if set(target.get("required-features", [])) <= self.features:
                    if not path.is_file():
                        raise ValueError(f"missing binary target: {path}")
                    roots.append(path)
        roots.extend(sorted((self.crate / "tests").glob("*.rs")))
        for path in roots:
            if path.is_file():
                root_base = path.parent if path.parent == self.crate / "tests" else None
                self._visit(path, (), "test" if path.parent.name == "tests" else "product", root_base)
        references(self, Edge)
        unique: dict[tuple[Path, tuple[str, ...], int, tuple[str, ...] | None, bool], Edge] = {}
        for edge in self.edges:
            key = (edge.source.path, edge.source.module, edge.line, edge.target, edge.unresolved)
            if key not in unique or len(edge.symbol) > len(unique[key].symbol):
                unique[key] = edge
        self.edges = list(unique.values())
        return self

    def _attributes(self, node, siblings: list) -> str:
        try: index = siblings.index(node)
        except ValueError: return ""
        attrs = []
        while index and siblings[index - 1].type == "attribute_item":
            index -= 1; attrs.append(siblings[index].text.decode())
        return "\n".join(reversed(attrs))

    def _cfg(self, attrs: str) -> tuple[bool, str]:
        return classify(attrs, self.features)

    def _visit(self, path: Path, module: tuple[str, ...], scope: str, base: Path | None = None) -> None:
        key = (path.resolve(), module, scope)
        if key in self._visited:
            return
        self._visited.add(key)
        self.modules.add(module)
        root = self.parse_source(path.read_bytes()).root_node
        source = Source(path, module, scope, self.feature, root, base or (path.parent if path.stem in {"lib", "main", "mod"} else path.parent / path.stem))
        self.sources.append(source)
        if root.has_error:
            self.edges.append(Edge(source, 1, "syntax error", None, True))
        siblings = list(root.children)
        for node in siblings:
            if node.type in ("macro_invocation", "expression_statement"):
                invocation = node if node.type == "macro_invocation" else node.named_children[0]
                if invocation.type == "macro_invocation":
                    self._macro(source, invocation, self._attributes(node, siblings))
            if node.type != "mod_item": continue
            attrs = self._attributes(node, siblings)
            test, state = self._cfg(attrs)
            attrs = active(attrs, self.features, test or scope == "test") or ""
            if state == "skip": continue
            child_scope = "test" if test or scope == "test" else "product"
            name_node = node.child_by_field_name("name")
            if name_node is None: continue
            name = name_node.text.decode(); child_module = (*module, name)
            body = node.child_by_field_name("body")
            if body is not None:
                self.modules.add(child_module)
                self.sources.append(Source(path, child_module, child_scope, self.feature, body, source.base))
                self._scan_inline_modules(body, path, child_module, child_scope, source.base)
                continue
            child = module_file(path, name, attrs, module, base=source.base)
            if child is None:
                self.edges.append(Edge(Source(path, module, child_scope, self.feature), node.start_point.row + 1, f"mod {name}", None, True))
            else:
                child_base = child.parent if PATH.search(attrs) or child.stem == "mod" else child.parent / child.stem
                self._visit(child, child_module, child_scope, child_base)

    def _scan_inline_modules(self, body, path: Path, module: tuple[str, ...], scope: str, base: Path) -> None:
        module_base = base / module[-1] if module else base
        siblings = list(body.children)
        for node in siblings:
            if node.type != "mod_item":
                continue
            attrs = self._attributes(node, siblings)
            test, state = self._cfg(attrs)
            attrs = active(attrs, self.features, test or scope == "test") or ""
            if state == "skip":
                continue
            name_node = node.child_by_field_name("name")
            if name_node is None:
                continue
            child_module = (*module, name_node.text.decode())
            child_scope = "test" if test or scope == "test" else "product"
            nested = node.child_by_field_name("body")
            if nested is not None:
                self.modules.add(child_module)
                child_base = module_base
                source = Source(path, child_module, child_scope, self.feature, nested, child_base)
                self.sources.append(source)
                self._scan_inline_modules(nested, path, child_module, child_scope, child_base)
            else:
                child = module_file(path, name_node.text.decode(), attrs, module, inline=True, base=module_base)
                if child is None:
                    self.edges.append(Edge(Source(path, module, child_scope, self.feature), node.start_point.row + 1, f"mod {name_node.text.decode()}", None, True))
                else:
                    child_base = child.parent if PATH.search(attrs) or child.stem == "mod" else child.parent / child.stem
                    self._visit(child, (*module, name_node.text.decode()), child_scope, child_base)
    def _macro(self, source, node, attrs):
        test, state = self._cfg(attrs)
        if state == "skip":
            return
        name = node.child_by_field_name("macro").text.decode()
        row = node.start_point.row + 1
        if name != "include":
            self.macros.append((source, row, name))
            return
        match = re.fullmatch(r'include!\s*\(\s*"([^"]+)"\s*\)', node.text.decode())
        if not match or not (source.path.parent / match[1]).is_file():
            self.edges.append(Edge(source, row, node.text.decode(), None, True))
            return
        self._visit(source.path.parent / match[1], source.module, "test" if test else source.scope, source.base)

    def cycles(self) -> list[list[tuple[str, ...]]]:
        result: list[list[tuple[str, ...]]] = []; visiting: list[tuple[str, ...]] = []; active = set()
        visited = set()
        def visit(node: tuple[str, ...]) -> None:
            if node in active:
                result.append(visiting[visiting.index(node):] + [node]); return
            if node in visited: return
            visited.add(node)
            active.add(node); visiting.append(node)
            for child in sorted(self.graph.get(node, ())): visit(child)
            visiting.pop(); active.remove(node)
        for node in self.graph: visit(node)
        return result
