"""構文木上の use と型・式のパスを、再公開と別名を含めてたどる。"""
from dataclasses import replace
import re


def path(node):
    if node is None:
        return ()
    return tuple(re.findall(r"\b[A-Za-z_][A-Za-z_0-9]*\b", node.text.decode()))


def imports(node, prefix=()):
    if node.type == "use_list":
        for item in node.named_children:
            if item.type not in {"line_comment", "block_comment"}:
                yield from imports(item, prefix)
    elif node.type == "scoped_use_list":
        yield from imports(node.child_by_field_name("list"), prefix + path(node.child_by_field_name("path")))
    elif node.type == "use_as_clause":
        alias = node.child_by_field_name("alias").text.decode()
        for parts, _, row in imports(node.child_by_field_name("path"), prefix):
            yield parts, alias, row
    else:
        full = prefix + path(node)
        if full[-1:] == ("self",) and prefix:
            full = prefix
        if full:
            alias = "*" if node.type == "use_wildcard" else full[-1]
            yield full, alias, node.start_point.row + 1


def absolute(module, parts):
    if parts[0] == "crate":
        return parts[1:]
    if parts[0] == "self":
        return module + parts[1:]
    if parts[0] == "super":
        while parts and parts[0] == "super":
            module, parts = module[:-1], parts[1:]
        return module + parts
    return parts


def expand(names, target):
    seen = set()
    while True:
        for i in range(len(target), 0, -1):
            origin = names.get(target[:i])
            if origin and origin != target[:i]:
                if target[:i] in seen:
                    return target
                seen.add(target[:i])
                target = origin + target[i:]
                break
        else:
            break
    return target


def collect(ast, source, names, pending):
    module = source.module
    local = {}
    def walk(node, scope):
        if node.type == "mod_item":
            return
        if node.type == "field_expression" and "stage_output" in module:
            name = node.child_by_field_name("field")
            if name is not None:
                member = name.text.decode()
                pending.append((source, scope, node.start_point.row + 1, ("self", member), module + (member,), False))
        if node.type == "use_declaration":
            for parts, alias, row in imports(node.child_by_field_name("argument")):
                if module + parts[:1] in ast.modules:
                    target = module + parts
                elif parts[0] in local:
                    target = local[parts[0]] + parts[1:]
                else:
                    target = absolute(module, parts)
                if alias not in ("*", "_"):
                    local[alias] = target
                    if node.parent == source.node:
                        names[module + (alias,)] = target
                pending.append((source, scope, row, parts, target, False))
            return
        if node.type in {"scoped_identifier", "scoped_type_identifier"}:
            parts = path(node)
            if parts and parts[0] in {"self", "super", "crate", "egui", "eframe", "winit", *local}:
                target = local[parts[0]] + parts[1:] if parts[0] in local else absolute(module, parts)
                visibility = node.parent.type == "visibility_modifier"
                pending.append((source, scope, node.start_point.row + 1, parts, target, visibility))
            return
        attributes = []
        for child in node.named_children:
            if child.type == "attribute_item":
                attributes.append(child.text.decode())
                continue
            if child.type in {"line_comment", "block_comment"}:
                continue
            child_scope = scope
            if attributes:
                test, state = ast._cfg("\n".join(attributes))
                attributes.clear()
                if state == "skip":
                    continue
                if test:
                    child_scope = "test"
            walk(child, child_scope)
    walk(source.node, source.scope)


def references(ast, edge):
    names = {}
    pending = []
    for source in ast.sources:
        if source.node is not None:
            collect(ast, source, names, pending)
    for source, scope, row, parts, original, visibility in pending:
        target = expand(names, original)
        if not target:
            continue
        if parts[0] not in {"crate", "super", "self"} and target == original and target[0] not in {
            "egui", "eframe", "winit", "text_raster", "raster_host", "text_command_surface", "accesskit_frame",
        }:
            continue
        owner = target
        while owner and owner not in ast.modules:
            owner = owner[:-1]
        missing = (not owner and parts[0] == "crate" and original[:1] not in names
                   and original[:1] not in ast.modules)
        if missing and len(parts) == 2:
            missing = False
        symbol = "::".join(parts)
        if target != original:
            symbol += " => " + "::".join(target)
        ast.edges.append(edge(replace(source, scope=scope, node=None), row, symbol, target, missing, visibility))
        if owner and scope == "product" and owner != source.module:
            ast.graph.setdefault(source.module, set()).add(owner)
