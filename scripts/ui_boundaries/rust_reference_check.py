#!/usr/bin/env python3
"""tree-sitter のRust構文木で製品/試験の参照境界を検査する。"""
from __future__ import annotations

import argparse
from dataclasses import dataclass
from pathlib import Path
import sys

try:
    from rust_ast import Edge, RustAst, syntax_parser
except ModuleNotFoundError as error:
    print("rust-boundary: install -r scripts/ui_boundaries/requirements.txt in a temporary venv", file=sys.stderr)
    raise SystemExit(2) from error

FEATURE_CLOSURE = {
    "raster-host": {"raster-host", "text-raster", "svg-raster"},
    "egui": {"egui", "text-raster", "svg-raster"},
    "storybook-artifacts": {"storybook-artifacts", "egui", "text-raster", "svg-raster"},
    "egui,native-ime-evidence": {"egui", "native-ime-evidence", "text-raster", "svg-raster"},
    "all-features": {"egui", "native-ime-evidence", "raster-host", "storybook-artifacts", "text-raster", "svg-raster"},
}


@dataclass(frozen=True)
class Finding:
    path: Path
    line: int
    symbol: str
    target: str
    feature: str
    scope: str
    reason: str

    def text(self) -> str:
        return f"{self.path}:{self.line}: feature={self.feature} scope={self.scope} {self.symbol} -> {self.target}: {self.reason}"


def feature_set(feature: str) -> str:
    return ",".join(sorted(FEATURE_CLOSURE.get(feature, set(feature.split(",")))))


def target_text(edge: Edge) -> str:
    if edge.unresolved:
        return "unresolved"
    return "::".join(edge.target or ()) or "external"


def finding(edge: Edge, feature: str) -> Finding | None:
    source = edge.source.module
    target = target_text(edge)
    if edge.unresolved:
        return Finding(edge.source.path, edge.line, edge.symbol, target, feature, edge.source.scope, "module reference could not be resolved")
    if edge.source.scope == "product" and "accesskit_frame" in source and "text_command_surface" in (edge.target or ()):
        return Finding(edge.source.path, edge.line, edge.symbol, target, feature, edge.source.scope, "shared recording cannot depend on parent")
    if "diagnostics_list" in source and edge.source.scope == "product" and "text_command_surface" in (edge.target or ()):
        return Finding(edge.source.path, edge.line, edge.symbol, target, feature, edge.source.scope, "diagnostics-to-parent reference")
    destination = (edge.target or ("",))[0]
    if source[:1] in {("text_raster",), ("svg_raster",)} and destination == "raster_host" and edge.source.scope == "product":
        return Finding(edge.source.path, edge.line, edge.symbol, target, feature, edge.source.scope, "raster layer must not depend on host")
    if source and source[0] != "egui" and edge.source.scope == "product" and destination in {"egui", "eframe", "winit"}:
        return Finding(edge.source.path, edge.line, edge.symbol, target, feature, edge.source.scope, "neutral and raster modules cannot depend on GUI")
    if "consumer_artifact_plan" in source and edge.source.scope == "product":
        module = source[source.index("consumer_artifact_plan") + 1:]
        shared = module[:1] in {("types",), ("stage_input",), ("encoding",), ("evidence",)}
        owners = {"execution", "issuer", "stage_output", "execution_frame", "stage_interactions"}
        if shared and owners.intersection(edge.target or ()):
            return Finding(edge.source.path, edge.line, edge.symbol, target, feature, edge.source.scope,
                           "artifact data and shared inputs must not depend on their callers")
        if module[:2] == ("stage_interactions", "frame_actions") and "render_stage" in (edge.target or ()):
            return Finding(edge.source.path, edge.line, edge.symbol, target, feature, edge.source.scope,
                           "a frame action cannot dispatch a stage")
    if "font_source" in source and "unicode_evidence" in source and "consumer_artifact_plan" in (edge.target or ()):
        return Finding(edge.source.path, edge.line, edge.symbol, target, feature, edge.source.scope,
                       "shared font source must not depend on artifact plans")
    controls = {"execution", "execution_frame", "progress", "forward_stage_events", "forward_events_once",
                "dispatch_once", "consume_forwarding_receipt_once", "record_issued_receipt"}
    if "stage_output" in source and controls.intersection(edge.target or ()):
        return Finding(edge.source.path, edge.line, edge.symbol, target, feature, edge.source.scope, "stage output may not call progress or execution")
    if "text_raster" in source and "raster_host" in edge.symbol and edge.source.scope == "test" and "raster-host" not in FEATURE_CLOSURE.get(feature, {feature}):
        return Finding(edge.source.path, edge.line, edge.symbol, "gui-adapter", feature, edge.source.scope, "RTL raster_host test requires raster-host feature")
    return None


def plan_cycle(ast, feature):
    # 全参照の記録は残す。pub(in ...) が定める可視範囲だけでは、親の処理を利用していない。
    from graphlib import CycleError, TopologicalSorter
    graph = TopologicalSorter()
    edges = {}
    for edge in ast.edges:
        source = edge.source.module
        if edge.source.scope != "product" or edge.visibility or "consumer_artifact_plan" not in source:
            continue
        root = source[:source.index("consumer_artifact_plan") + 1]
        target = edge.target or ()
        if target[:len(root)] != root:
            continue
        while target and target not in ast.modules:
            target = target[:-1]
        if target and source != target:
            graph.add(source, target)
            edges[source, target] = edge
    try:
        graph.prepare()
    except CycleError as error:
        cycle = error.args[1]
        edge = edges[cycle[1], cycle[0]]
        chain = " -> ".join("::".join(node) for node in reversed(cycle))
        return Finding(edge.source.path, edge.line, edge.symbol, chain, feature, "product",
                       "artifact plan dependency cycle")
    return None


def scan(root: Path, feature: str = "all-features", report=None, parse_source=None) -> tuple[list[Finding], list[Finding], list[list[tuple[str, ...]]]]:
    ast = RustAst(root, feature_set(feature), parse_source).parse()
    failures: list[Finding] = []
    unresolved: list[Finding] = []
    for edge in ast.edges:
        item = finding(edge, feature)
        if item is None:
            continue
        (unresolved if edge.unresolved else failures).append(item)
    if cycle := plan_cycle(ast, feature):
        failures.append(cycle)
    cycles = ast.cycles()
    if report:
        for edge in ast.edges:
            print(feature, edge.source.scope, f"{edge.source.path}:{edge.line}",
                  edge.symbol, "->", target_text(edge), file=report)
        for source, line, name in ast.macros:
            print(feature, source.scope, f"{source.path}:{line}", "macro not expanded", name, file=report)
        for cycle in cycles:
            print(feature, "product cycle", " -> ".join("::".join(m) for m in cycle), file=report)
    return failures, unresolved, cycles


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", type=Path, required=True, help="crate root containing src/")
    parser.add_argument("--feature", action="append", default=[], help="Cargo feature configuration")
    parser.add_argument("--strict", action="store_true", help="fail on forbidden/unresolved edges")
    parser.add_argument("--report", type=argparse.FileType("w"))
    args = parser.parse_args()
    failures: list[Finding] = []
    unresolved: list[Finding] = []
    cycle_count = 0
    parse_source = syntax_parser()
    for feature in (args.feature or ["all-features"]):
        current, missing, cycles = scan(args.root, feature, args.report, parse_source)
        failures.extend(current); unresolved.extend(missing); cycle_count += len(cycles)
    for item in failures:
        print("rust-boundary: " + item.text(), file=sys.stderr)
    for item in unresolved:
        print("rust-boundary-unresolved: " + item.text(), file=sys.stderr)
    failed = bool(args.strict and (failures or unresolved))
    state = "FAIL" if failed else ("DIAGNOSTIC" if failures or unresolved else "PASS")
    print(f"rust-boundary: {state} (forbidden={len(failures)}, unresolved={len(unresolved)}, cycles={cycle_count})")
    return 1 if failed else 0


if __name__ == "__main__":
    raise SystemExit(main())
