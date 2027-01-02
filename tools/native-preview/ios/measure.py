#!/usr/bin/env python3
"""Compile the measuring programme against a project's own generated source, and read it back.

Only what the compiler can take alone is measured: a component that draws anything the
application owns is the application's to measure. What a browser and this engine disagree about
for a reason somebody looked at is named in the project's own allowed file, never skipped.
"""
import json
import os
import re
import shutil
import subprocess
import sys


# Types a generated file may name that are nobody's model: the platform already has them.
KNOWN = {
    "Int", "String", "Bool", "Double", "Float", "Void", "URL", "Data", "Date", "Decimal",
    "Error", "Sendable", "View", "CGFloat", "Color", "Image", "Text", "Never", "Task",
}


def measurable(generated: str, adapters: set) -> set:
    """Every component whose source, and everything it draws, names nothing the app owns."""
    files = {
        name[:-6]: open(os.path.join(generated, name)).read()
        for name in os.listdir(generated)
        if name.endswith(".swift")
    }
    own = {name for name in files if not name.startswith("Weft")}
    refs = {name: set(re.findall(r"\b([A-Z][A-Za-z0-9]+)\b", text)) for name, text in files.items()}
    clean = set(own)
    changed = True
    while changed:
        changed = False
        for name in list(clean):
            used = refs[name]
            if used & adapters or any(s in own and s not in clean for s in used):
                clean.discard(name)
                changed = True
    return clean


def adapters_of(adapters: str) -> set:
    """The symbols this project's own components are drawn by, which Weft never writes."""
    found = set()
    if not os.path.isdir(adapters):
        return found
    for base, _, names in os.walk(adapters):
        for name in names:
            if not name.endswith(".toml"):
                continue
            for line in open(os.path.join(base, name)):
                said = re.match(r'\s*ios\s*=\s*"([^"]+)"', line)
                if said:
                    found.add(said.group(1).split("(")[0])
    return found


def main() -> int:
    generated, shape_path, work, allow_path, adapters_dir = sys.argv[1:6]
    shape = json.load(open(shape_path))["components"]
    clean = measurable(generated, adapters_of(adapters_dir))
    for name in os.listdir(generated):
        if name.endswith(".swift") and (name.startswith("Weft") or name[:-6] in clean):
            shutil.copy(os.path.join(generated, name), work)
    # What the application answers a capability with is the application's own model: the
    # protocol names it, nothing generated declares it, so the harness stands one in to compile.
    named = set()
    capabilities = os.path.join(work, "WeftCapabilities.swift")
    if os.path.exists(capabilities):
        said = open(capabilities).read()
        for one in re.findall(r"(?::|->)\s*([A-Z][A-Za-z0-9]*)\??", said):
            if one not in KNOWN:
                named.add(one)
    open(os.path.join(work, "models.swift"), "w").write(
        "".join(f"struct {one}: Sendable {{}}\n" for one in sorted(named))
    )
    open(os.path.join(work, "hooks.swift"), "w").write(
        "import SwiftUI\n"
        "func weftImageLoader(_ url: URL, _ mode: ContentMode) -> some View { Color.clear }\n"
        "func t(_ key: String) -> String { key }\n"
        "func t(_ key: String, _ holes: [String: String]) -> String { key }\n"
    )
    # Only the components whose source came along can be asked for.
    kept = []
    for line in open(os.path.join(work, "main.swift")).read().split("\n"):
        said = line.strip()
        if said.startswith('say("') and said.split('"')[1] not in clean:
            continue
        kept.append(line)
    open(os.path.join(work, "main.swift"), "w").write("\n".join(kept))

    binary = os.path.join(work, "measure")
    build = subprocess.run(
        ["xcrun", "swiftc", "-swift-version", "6", "-target", "arm64-apple-macos14", "-o", binary]
        + [os.path.join(work, f) for f in os.listdir(work) if f.endswith(".swift")],
        capture_output=True,
        text=True,
    )
    if build.returncode != 0:
        for line in build.stderr.split("\n"):
            if "error:" in line:
                print(f"native-ios: {line.strip()}", file=sys.stderr)
        return 1

    allowed = {}
    if allow_path and os.path.exists(allow_path):
        for line in open(allow_path):
            said = line.strip()
            if not said or said.startswith("#"):
                continue
            name, cell, *why = said.split()
            allowed[f"{name} {cell}"] = " ".join(why)

    ran = subprocess.run([binary], capture_output=True, text=True)
    agreed, findings, excused = 0, [], []
    for line in ran.stdout.split("\n"):
        if not line.startswith('{"component"'):
            continue
        said = json.loads(line)
        wanted = shape.get(said["component"], {}).get("at", {}).get(said["cell"])
        if not wanted:
            continue
        apart = abs(said["height"] - wanted["height"])
        share = apart / wanted["height"] if wanted["height"] else (0 if apart == 0 else 1)
        if share > 0.12 and apart > 4:
            why = allowed.get(f"{said['component']} {said['cell']}") or allowed.get(f"{said['component']} *")
            if why:
                excused.append(f"{said['component']} at {said['cell']}: {why}")
                continue
            findings.append(
                f"{said['component']} at {said['cell']}: SwiftUI lays it out "
                f"{said['height']:.0f} tall, the solver says {wanted['height']:.0f}"
            )
            continue
        agreed += 1
    for one in excused:
        print(f"native-ios: allowed — {one}")
    for one in findings:
        print(f"native-ios: {one}", file=sys.stderr)
    print(
        f"native-ios: SwiftUI laid {agreed} out where the solver said it would, "
        f"{len(findings)} did not and {len(excused)} differ for a reason somebody wrote down"
    )
    return 1 if findings else 0


if __name__ == "__main__":
    raise SystemExit(main())
