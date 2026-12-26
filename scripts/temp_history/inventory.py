"""旧テストの生成規則と内容が一致するディレクトリだけを候補とする。"""
import os
import re
import stat
from pathlib import Path
import json

# 旧テストのラベル。可変の拡張子と試験条件は生成側と同じ組み合わせに限定する。
MEDIA = r"variable-viewport-motion(?:-manifest\.json|\.mp4|\.gif)"
NAMES = {
    "consumer-plan": r"(?:caller-supplied-pin|cleanup-stage-output(?:-error)?|legacy-unavailable-emoji|"
                     r"manifest-(?:serialization|write)-failure|mismatched-caller-pin|support|"
                     r"typed-unavailable-emoji|unpinned-color-emoji)",
    "full-root": r"(?:full-root-(?:fail|success)|process-full-root-process-(?:manifest-write-error|"
                 r"png-write-error|opaque|success))",
    "motion-process": r"(?:frame-000|motion-invalid-png-output|motion-process(?:-ffmpeg(?:-hash-series)?)?)",
    "motion": r"(?:content|decode|duplicate|empty(?:-version)?|fake-encoder-inode-[ab]|missing|stale|"
              r"validation(?:-invalid)?|parallel-fake-encoder|motion-ffmpeg-(?:decode|discover|discovery-failure|"
              r"empty|encode|encoder-launch|exec|path-discover|process-failures|version-launch|version-status))",
    "variable-motion": r"(?:bounded-receipt-(?:inputs|read)|concurrent-final-publish(?:-scratch)?|"
                       r"concurrent-staging-claim|decoded-(?:hash-)?mismatch|empty|file-png-writer|fixed-contract|"
                       r"full-motion-semantic-receipts|gif-(?:dangling-symlink|hardlink)|late-public-" + MEDIA +
                       r"|late-staging-symlink(?:-source)?|late-" + MEDIA +
                       r"-(?:dangling-symlink|hardlink|regular|symlink)|manifest-hardlink|missing-staged-gif|"
                       r"mp4-symlink|non-utf8-(?:output|scratch-parent)|occupied-output-metadata-io|"
                       r"output-metadata-error|overlapping-staging-directory|pinned-artifact-identity-" + MEDIA +
                       r"|pinned-directory-(?:identity-missing-path|original-symlink|path-swap)|"
                       r"pinned-frame-identity-(?:dangling-symlink|hardlink|regular|symlink)|pinned-output-io|"
                       r"pinned-staging-identity-replacement|public-frame-occupied|readonly-png-writer|"
                       r"receipt-(?:content|pixels|structure)|removed-pinned-output|scratch-output-overlap|"
                       r"scratch-publisher-source-io|semantic|staging-(?:claim-io|encoder-failure|public-frame-io|"
                       r"symlink)|success|working-set)",
    "text-command-root-artifact": r"(?:blocked|file)",
}
PATTERNS = {
    name: re.compile(r"kuc-" + name + "-" + label + r"-(\d+)(?:-\d+)?")
    for name, label in NAMES.items()
}
PATTERNS["native-fake-ffmpeg"] = re.compile(r"kuc-native-fake-ffmpeg-(\d+)")
VARIABLE = re.compile(r"(?:output|source|scratch|displaced-staging|displaced-output|replacement|staging|"
                      r"bin|second|provenance|invalid|corrupt|rgb|empty|output/scratch|(?:output/|displaced-output/)?"
                      r"variable-viewport-frames(?:/frame-\d{3}\.png)?|output/" + MEDIA +
                      r"|(?:source/|second/)?frame-\d{3}\.(?:png|manifest\.json))")
FILES = {
    "variable-motion": VARIABLE,
    "motion-process": re.compile(r"(?:frame-000\.png|bin|second)"),
    "motion": re.compile(r"(?:bin|second|frame-000\.png|empty|invalid|corrupt|rgb)"),
    "full-root": re.compile(r"frame-000\.(?:png|manifest\.json)"),
    "consumer-plan": re.compile(r"consumer-stage-0000\.(?:png|(?:manifest|unicode-evidence|consumer-artifact)\.json)"),
}


def generated(path, info):
    if info[3] != 1:
        return  # ハードリンクは後段で保持する。
    fd = os.open(path, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK)
    try:
        actual = os.fstat(fd)
        if (actual.st_dev, actual.st_ino) != info[:2] or not stat.S_ISREG(actual.st_mode):
            raise ValueError("changed before inspection")
        content = os.read(fd, 65536)
    finally:
        os.close(fd)
    if path.suffix == ".png" and content.startswith(b"\x89PNG\r\n\x1a\n"):
        return
    if path.name.endswith(".json") and info[4] == len(content):
        document = json.loads(content)
        if isinstance(document, dict) and any("sha256" in key or "hash" in key for key in document):
            return
    raise ValueError("unconfirmed file format")


def identity(path):
    data = path.lstat()
    if data.st_uid != os.getuid():
        raise ValueError("foreign owner")
    return (data.st_dev, data.st_ino, data.st_mode, data.st_nlink,
            data.st_size, data.st_ctime_ns, data.st_mtime_ns, data.st_blocks * 512)


def inspect(root: Path):
    metadata = identity(root)
    if not stat.S_ISDIR(metadata[2]):
        raise ValueError("not a real directory")
    for family, regex in PATTERNS.items():
        match = regex.fullmatch(root.name)
        if match:
            break
    else:
        raise ValueError("unknown origin")
    entries = {"": metadata}

    def visit(parent):
        for path in parent.iterdir():
            name = path.relative_to(root).as_posix()
            if family not in FILES or not FILES[family].fullmatch(name):
                raise ValueError("unrecognized content")
            info = identity(path)
            if info[0] != metadata[0] or info[4] > 16 * 1024 * 1024:
                raise ValueError("unexpected device or size")
            entries[name] = info
            if stat.S_ISDIR(info[2]):
                visit(path)
            elif stat.S_ISREG(info[2]):
                generated(path, info)
            elif not stat.S_ISLNK(info[2]):
                raise ValueError("special file")
    visit(root)
    return family, int(match[1]), entries
