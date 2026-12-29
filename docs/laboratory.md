# The laboratory

What Weft costs, measured. Nothing here is a claim: each number is what a named tool produced on a
named day, and an axis with no number says so rather than being described as fine.

The brief asks for the same feature handwritten, Weft-generated, and runtime-framework built,
measured on real devices for cold start, frame time, memory, scroll, input latency, binary size and
battery. This file is the record, and it begins honest about how little of that is measured.

## What is measured

### Binary size, iOS

`tools/laboratory/ios-bytes.sh <project>` compiles a project's whole generated module with the same
compiler an application's build uses, at the optimisation a release ships at, and reports the object
it produced.

Per component it reports source bytes only. Per-component *object* size is not reported because it
is not a fact: under whole-module optimisation the compiler moves code between files, so a per-file
object size says where the source happened to sit rather than what the component costs. A component's
true cost is marginal — the module with it against the module without — and a component that other
components call cannot be removed to find out.

Run on `examples/chat`, 2026-12-27, `arm64-apple-ios17-simulator`, release optimisation:

| | bytes |
| --- | --- |
| Generated source, 7 files | 27,830 |
| Compiled module object | 140,304 |

## What is not measured, and what each needs

| Axis | What it needs |
| --- | --- |
| Cold start | A device and two builds of the same client, one handwritten and one generated |
| Frame time | The same, plus a scripted interaction; Android exposes it through `dumpsys gfxinfo` |
| Memory | The same; `dumpsys meminfo` on Android, Instruments on iOS |
| Scroll | A scripted fling over a known list, on a device |
| Input latency | A device, and a harness that stamps the touch and the first drawn frame |
| Binary size, Android | The Android toolchain over the same two builds; the APK is the number |
| Binary size, web | Two builds of the client; the client inlines a shared component into whichever chunk imports it, so a component's own bytes are not a file |
| Battery | A device held at a fixed brightness over a fixed run, which is the longest of these to make honest |
| Against a runtime framework | A third build of the same feature, which does not exist yet |
| A whole application under load | All of the above while the heaviest things an application does are running at once — a camera, a video, a live connection — because a compiler that costs nothing on a quiet screen is not the question |

No device was attached when this was written: `adb devices` found none, and the paired iPhone
installs but is not scriptable from here. Every axis above waits on hardware rather than on code.

## The rule

The gate is the brief's own: the numbers exist and are published here before any claim is made
about them. A number that is not in this file may not be said anywhere else.
