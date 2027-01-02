#!/usr/bin/env python3
"""The measuring programme, written from what the solver says it drew.

One line per component and cell: SwiftUI lays the component out through its own engine and the
size it settles on is printed. Nothing here guesses at a value — every prop is the stand-in the
solver used, so both sides measure the same component.

Components holding anything the application draws are left out: their size is the app's.
"""
import json
import sys


def swift(value):
    """One stand-in as Swift spells it."""
    if isinstance(value, dict) and "weft" in value:
        group, name = value["weft"].split(".", 1)
        return f"Weft{group[:1].upper()}{group[1:]}.{name}"
    if isinstance(value, bool):
        return "true" if value else "false"
    if isinstance(value, (int, float)):
        return str(value)
    if value is None:
        return "nil"
    said = str(value).replace("\\", "\\\\").replace('"', '\\"')
    return f'"{said}"'


# What a property is declared as, where the declaration names a type this harness cannot stand
# in for: a colour or a text style a caller chooses is the application's, and a number standing
# in for one is not the component anybody draws.
NAMED = ("Color", "WeftTextStyle", "WeftFill", "LinearGradient")


def chosen_by_the_app(source: str, props: dict) -> bool:
    """Whether any property wants something only a caller can name."""
    import re

    for line in source.split("\n"):
        held = re.match(r"\s*(?:let|var)\s+([A-Za-z_][A-Za-z0-9_]*)\s*:\s*([A-Za-z<>\[\]?]+)", line)
        if not held:
            continue
        prop, kind = held.group(1), held.group(2)
        if prop not in props:
            continue
        given = props[prop]
        if kind in NAMED and not (isinstance(given, dict) and "weft" in given):
            return True
    return False


def order_of(source: str) -> list:
    """The order a component declares its properties, which is the order Swift wants them."""
    import re

    found = []
    for line in source.split("\n"):
        held = re.match(r"\s*(?:let|var)\s+([A-Za-z_][A-Za-z0-9_]*)\s*:", line)
        if held and held.group(1) not in found:
            found.append(held.group(1))
        if line.startswith("    var body"):
            break
    return found


def main() -> int:
    said = json.load(open(sys.argv[1]))
    geometry, room = said["components"], said["cells"]
    fixtures = json.load(open(sys.argv[2]))
    generated = sys.argv[4] if len(sys.argv) > 4 else None
    cells = sorted(room, key=lambda name: room[name]["width"])
    lines = [
        "import SwiftUI",
        "#if canImport(AppKit)",
        "import AppKit",
        "",
        "/// What SwiftUI settles on for one view at one width, through its own layout engine.",
        "@MainActor func measured<V: View>(_ view: V, width: CGFloat) -> CGSize {",
        "    let host = NSHostingView(rootView: view.frame(width: width))",
        "    host.layoutSubtreeIfNeeded()",
        "    return host.fittingSize",
        "}",
        "",
        "@MainActor func say(_ name: String, _ cell: String, _ size: CGSize) {",
        '    print("{\\"component\\":\\"\\(name)\\",\\"cell\\":\\"\\(cell)\\",'
        '\\"width\\":\\(size.width),\\"height\\":\\(size.height)}")',
        "}",
        "",
        "@MainActor func walk() {",
    ]
    drawn = 0
    for name, held in sorted(geometry.items()):
        if held["theirs"]:
            continue
        props = fixtures.get(name, {})
        if any(isinstance(v, (list,)) or (isinstance(v, dict) and "weft" not in v) for v in props.values()):
            continue
        if generated:
            try:
                if chosen_by_the_app(open(f"{generated}/{name}.swift").read(), props):
                    continue
            except OSError:
                pass
        order = []
        if generated:
            try:
                order = order_of(open(f"{generated}/{name}.swift").read())
            except OSError:
                order = []
        named = sorted(props, key=lambda prop: order.index(prop) if prop in order else len(order))
        made = ", ".join(f"{prop}: {swift(props[prop])}" for prop in named)
        for cell in cells:
            if cell not in held["at"]:
                continue
            wide = room[cell]["width"]
            lines.append(f'    say("{name}", "{cell}", measured({name}({made}), width: {wide}))')
        drawn += 1
    lines += [
        "}",
        "",
        "walk()",
        "#endif",
    ]
    open(sys.argv[3], "w").write("\n".join(lines) + "\n")
    print(f"native-ios: {drawn} components to measure", file=sys.stderr)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
