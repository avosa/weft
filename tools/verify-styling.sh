#!/bin/sh
# What the emitters let the platform decide must be nothing: no manufacturer theme, dynamic colour,
# system appearance or browser default reaches a generated component. Read over the regression
# baseline for every target, so a leak is a named line rather than a tinted switch on one phone.
# Given three directories it reads those instead: an application's own generated Compose, SwiftUI
# and Vue, in that order, so a client's gate can hold its shared components to the same promise.
set -eu
cd "$(dirname "$0")/.."

android="${1:-baseline/generated/android}"
ios="${2:-baseline/generated/ios}"
web="${3:-baseline/generated/web}"

fail=0
leak() {
    echo "verify-styling: $1 reads the platform's $2:" >&2
    echo "$3" | sed 's/^/  /' >&2
    fail=1
}

# Compose: Material's colour scheme, dynamic colour, the content colour a parent happens to set,
# the default ripple and the platform's font families are each a reading of the device's theme.
if found=$(grep -nE 'MaterialTheme\.|dynamic(Light|Dark)ColorScheme|LocalContentColor|rememberRipple|indication = LocalIndication|FontFamily\.(Default|SansSerif|Serif|Monospace|Cursive)' "$android"/*.kt); then
    leak "Compose" "theme" "$found"
fi

# SwiftUI: the accent colour, the semantic primary and secondary, a system font picked by name
# and a button not wearing Weft's own style each follow the system rather than the tokens.
if found=$(grep -nE 'Color\.(accentColor|primary|secondary)|\.foregroundStyle\(\.(primary|secondary|tint)\)|\.font\(\.(body|title[0-9]?|headline|subheadline|caption[0-9]?|footnote|callout|largeTitle)\)|\.tint\(' "$ios"/*.swift); then
    leak "SwiftUI" "appearance" "$found"
fi
if found=$(grep -nE '^\s*Button\(' "$ios"/*.swift | grep -vE 'buttonStyle' ); then
    # A Button's style is applied on the line after; the count of buttons has to match the count
    # of plain styles, or a button somewhere wears the system's tint.
    buttons=$(grep -cE '^\s*Button\(' "$ios"/*.swift | awk -F: '{s+=$2} END {print s}')
    plain=$(grep -cE '\.buttonStyle\(WeftPress\(\)\)' "$ios"/*.swift | awk -F: '{s+=$2} END {print s}')
    if [ "$buttons" != "$plain" ]; then
        leak "SwiftUI" "button tint ($buttons buttons, $plain Weft styles)" "$found"
    fi
fi

# The web: a browser-native control, the user agent's focus ring in place of the contract's,
# and a colour or a font left to inherit from whatever surrounds the component.
if found=$(grep -nE 'appearance:\s*auto|outline:\s*auto|-webkit-appearance:\s*auto|outline-style:\s*auto' "$web"/*.vue "$web"/*.css); then
    leak "the web" "native control or focus ring" "$found"
fi
# And the control the contract draws says so: a stylesheet that never turns the browser's own
# button off is one that left every control wearing it.
if ! grep -q 'appearance: none' "$web"/weft.css; then
    leak "the web" "own button (nothing turns it off)" "$web/weft.css"
fi
if found=$(grep -nE '^\s*(color|background|font-family):\s*inherit' "$web"/*.vue); then
    leak "the web" "inherited colour or font inside a component" "$found"
fi

if [ "$fail" -ne 0 ]; then
    exit 1
fi
echo "verify-styling: nothing generated reads a platform theme, dynamic colour, system appearance or browser default"
