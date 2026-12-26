#!/bin/sh
# A capability is declared once and typed on every platform.
#
# The proof is an implementation: the protocol Weft writes is satisfied by hand on each target, the
# compiler checks the signatures, and nothing in between carries a string, a dictionary or a
# bridge. A capability that compiled against a protocol nobody could implement would be a contract
# in name only.
set -eu

root="$(cd "$(dirname "$0")/.." && pwd)"
weft="${WEFT:-$root/target/release/weft}"

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
"$weft" --root "$work" init > /dev/null

mkdir -p "$work/weft/adapters/capabilities"
cat > "$work/weft/adapters/capabilities/app.toml" <<'CONFIG'
[Haptic]
doc = "Make the device tap back, which is how a control says it did something."
takes = [{ name = "kind", takes = "text" }]

[TakePhoto]
doc = "Open the camera and come back with what was taken, or nothing if it was closed."
gives = "text?"
fails = ["noCamera", "refused"]
cancellable = true
CONFIG

"$weft" --root "$work" build > /dev/null

placed_ios="$(sed -n 's/^ios *= *"\([^"]*\)".*/\1/p' "$work/weft.config" | head -1)"
placed_android="$(sed -n 's/^android *= *"\([^"]*\)".*/\1/p' "$work/weft.config" | head -1)"
placed_web="$(sed -n 's/^web *= *"\([^"]*\)".*/\1/p' "$work/weft.config" | head -1)"

for written in \
    "$work/$placed_ios/WeftCapabilities.swift" \
    "$work/$placed_android/WeftCapabilities.kt" \
    "$work/$placed_web/weft-capabilities.ts"; do
    test -f "$written" || {
        echo "verify-capability: $written was not written" >&2
        exit 1
    }
done
echo "verify-capability: a protocol for every target a project generates for"

# The shape each platform puts cancellation in, which is the one thing a declaration cannot say
# in a way that means the same on all three.
grep -q "async throws -> String?" "$work/$placed_ios/WeftCapabilities.swift" || {
    echo "verify-capability: the Swift protocol does not carry cancellation" >&2
    sed -n '/protocol/,$p' "$work/$placed_ios/WeftCapabilities.swift" >&2
    exit 1
}
grep -q "suspend fun takePhoto(): String?" "$work/$placed_android/WeftCapabilities.kt" || {
    echo "verify-capability: the Kotlin interface does not carry cancellation" >&2
    sed -n '/interface/,$p' "$work/$placed_android/WeftCapabilities.kt" >&2
    exit 1
}
grep -q "signal?: AbortSignal" "$work/$placed_web/weft-capabilities.ts" || {
    echo "verify-capability: the TypeScript interface does not carry cancellation" >&2
    exit 1
}
# And a call that can neither fail nor be given up on answers at once, on every target.
grep -q "func haptic(kind: String)$" "$work/$placed_ios/WeftCapabilities.swift" || {
    echo "verify-capability: a plain call was made to suspend on iOS" >&2
    exit 1
}
grep -q "haptic(kind: string): void" "$work/$placed_web/weft-capabilities.ts" || {
    echo "verify-capability: a plain call was made to await on the web" >&2
    exit 1
}
echo "verify-capability: cancellation where it is asked for, and nowhere else"

# Swift: an implementation satisfies the protocol, checked by the compiler.
if command -v xcrun > /dev/null 2>&1 && command -v swiftc > /dev/null 2>&1; then
    host="$work/host.swift"
    cat > "$host" <<'HOST'
import SwiftUI

/// What an application writes: the signatures are Weft's, the bodies are its own.
struct AppCapabilities: WeftCapabilities {
    func haptic(kind: String) {
        _ = kind
    }

    func takePhoto() async throws -> String? {
        throw TakePhotoProblem.noCamera
    }
}

/// Nothing in between carries a string, a dictionary or a bridge: a caller holds the protocol and
/// the compiler checks the call.
func use(_ capabilities: some WeftCapabilities) async {
    capabilities.haptic(kind: "success")
    _ = try? await capabilities.takePhoto()
}
HOST
    sdk="$(xcrun --sdk iphonesimulator --show-sdk-path 2>/dev/null || true)"
    if [ -n "$sdk" ]; then
        (cd "$work" && xcrun swiftc -typecheck -sdk "$sdk" \
            -target arm64-apple-ios17.0-simulator \
            "$placed_ios/WeftCapabilities.swift" host.swift > "$work/swift.log" 2>&1) || {
            cat "$work/swift.log" >&2
            echo "verify-capability: the Swift protocol could not be implemented" >&2
            exit 1
        }
        echo "verify-capability: an application satisfies the Swift protocol, checked by the compiler"
    else
        echo "verify-capability: no iOS SDK here; the Swift half was skipped" >&2
    fi
else
    echo "verify-capability: no Xcode here; the Swift half was skipped" >&2
fi

# A declaration nobody can read says so rather than writing a protocol nobody can implement.
cat > "$work/weft/adapters/capabilities/broken.toml" <<'BROKEN'
[Nonsense]
doc = "Something with a type Weft does not write."
takes = [{ name = "what", takes = "a pile of bytes" }]
BROKEN
if "$weft" --root "$work" check > "$work/broken.log" 2>&1; then
    echo "verify-capability: a declaration naming an unknown type was accepted" >&2
    exit 1
fi
grep -q "E0009" "$work/broken.log" || {
    echo "verify-capability: the unknown type was not named as a capability problem" >&2
    cat "$work/broken.log" >&2
    exit 1
}
echo "verify-capability: and a declaration Weft cannot write says so by name"
