"""公開面の feature の含意と、通常依存の直接辺を個別に照合する。"""
import re
import sys

CORE = "katana-ui-core"
BASE = {"serde", "serde_json", "unicode-bidi", "unicode-segmentation"}
EDGES = {
    "default": set(),
    "native-ime-evidence": {"dep:sha2"},
    "text-raster": {"dep:cosmic-text", "dep:sha2", "dep:windows-sys"},
    "svg-raster": {"dep:resvg", "dep:tiny-skia"},
    "raster-host": {"text-raster", "svg-raster", "dep:image"},
    "egui": {"dep:egui", "dep:hex", "dep:sha2", "text-raster", "svg-raster"},
    "storybook-artifacts": {"egui", "dep:cap-fs-ext", "dep:cap-std", "dep:image",
                            "dep:same-file", "dep:tempfile"},
}
OPTIONAL = {item[4:] for edges in EDGES.values() for item in edges if item.startswith("dep:")}
RUNTIME = {"eframe", "winit", "tao", "x11rb", "wayland-client", "cocoa"}


def enabled(feature, windows):
    selected = {"all-features": list(EDGES), "none": [],
                "egui-native-ime-evidence": ["egui", "native-ime-evidence"]}.get(feature, [feature])
    direct = BASE.copy()
    while selected:
        key = selected.pop()
        for value in EDGES[key]:
            if value.startswith("dep:"):
                direct.add(value[4:])
            else:
                selected.append(value)
    if not windows:
        direct.discard("windows-sys")
    return direct


def check_core(package):
    errors = []
    for key, edges in EDGES.items():
        if set(package["features"].get(key, [])) != edges:
            errors.append(f"{CORE} feature={key} expected {sorted(edges)}")
    normal = set()
    for dep in package["dependencies"]:
        name = dep["name"]
        kind = dep.get("kind") or "normal"
        target = dep.get("target")
        path = f"{CORE} -> {name} ({kind}, {target or 'all'}, alias={dep.get('rename')})"
        if name in RUNTIME:
            errors.append(path + " GUI runtime")
        if not str(dep.get("source")).startswith("registry+") or dep.get("path"):
            errors.append(path + " unpublished, git or path dependency")
        if kind == "normal":
            normal.add(name)
            if bool(dep.get("optional")) != (name in OPTIONAL):
                errors.append(path + " unexpected optional flag")
            if target != ("cfg(windows)" if name == "windows-sys" else None):
                errors.append(path + " unexpected target")
            if dep.get("rename") not in (None, name):
                errors.append(path + " unexpected rename")
    if normal != BASE | OPTIONAL:
        errors.append(f"{CORE} normal dependencies differ: {sorted(normal ^ (BASE | OPTIONAL))}")
    return errors


def tree_errors(feature, tree, windows=sys.platform == "win32"):
    direct = set()
    errors = []
    parents = []
    label = f"{CORE} feature={feature} kind=normal"
    for line in tree.splitlines():
        match = re.match(r"^(\d+)([A-Za-z_][\w-]*) v\S+", line)
        if not match:
            return [f"{label} malformed tree: {line}"]
        depth = int(match[1])
        name = match[2]
        if depth > len(parents) or (depth == 0 and (parents or name != CORE)):
            return [f"{label} invalid root or depth: {line}"]
        parents = parents[:depth] + [name]
        if depth == 1:
            direct.add(name)
        if name in RUNTIME or (name.startswith("katana-") and depth):
            errors.append(f"{label} forbidden path {' -> '.join(parents)}")
        if feature in ("none", "default", "native-ime-evidence") and name in OPTIONAL - {"sha2", "windows-sys"}:
            errors.append(f"{label} non-neutral path {' -> '.join(parents)}")
        if name == "egui" and name not in enabled(feature, windows):
            errors.append(f"{label} GUI path {' -> '.join(parents)}")
    expected = enabled(feature, windows)
    if direct != expected or not parents:
        errors.append(f"{label} unexpected direct edges {CORE} -> {sorted(direct ^ expected)}")
    return errors
