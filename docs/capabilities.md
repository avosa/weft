# Capabilities

An adapter is a view the platform draws. A capability is something the application *does*: take a
photo, take a payment, make the phone tap back. Weft owns neither — but a capability is still
declared once, and the call is typed and checked at compile time on every target.

No bridge. No string-keyed lookup. No JSON for a call that never leaves the device.

## Declaring one

Capabilities live beside the adapters, under `<adapters>/capabilities/`:

```toml
[TakePhoto]
doc = "Open the camera and come back with what was taken, or nothing if it was closed."
gives = "Photo?"
fails = ["noCamera", "refused"]
cancellable = true

[Haptic]
doc = "Make the device tap back, which is how a control says it did something."
takes = [{ name = "kind", takes = "text" }]
```

| Key | What it says |
| --- | --- |
| `doc` | What it is for. Required: the application reads it where it implements this. |
| `takes` | What goes in, by name, in the order written. |
| `gives` | What comes back, where anything does. |
| `fails` | What can go wrong, as the names an application answers with. |
| `cancellable` | Whether it takes long enough to be given up on. |

Types are the ones everything else in Weft is typed in: `text`, `whole`, `number`, `bool`, a model
the application owns named as itself, and any of those with `[]` around it or `?` after it.

## What Weft writes

One protocol per target, imported into the application and implemented once:

```swift
public protocol WeftCapabilities: Sendable {
    /// Make the device tap back, which is how a control says it did something.
    func haptic(kind: String)

    /// Open the camera and come back with what was taken, or nothing if it was closed.
    func takePhoto() async throws -> Photo?
}
```

```kotlin
interface WeftCapabilities {
    fun haptic(kind: String)
    suspend fun takePhoto(): Photo?
}
```

```ts
export interface WeftCapabilities {
  haptic(kind: string): void
  takePhoto(signal?: AbortSignal): Promise<Photo | undefined | TakePhotoProblem>
}
```

Three things to notice, because each is a decision rather than a translation:

- **Cancellation goes where the platform puts it.** Swift suspends and the task is cancelled;
  Kotlin suspends and the coroutine is cancelled; the browser takes an `AbortSignal`, because that
  is where every web API puts it. A capability that cannot be given up on does not suspend at all —
  a promise with nothing to wait for is a promise that teaches a caller the wrong thing.
- **A failure is a type, not a string.** Each `fails` name becomes a case on the platform's own
  error type, so a caller handles what can actually happen rather than catching anything at all.
  TypeScript cannot type a thrown value, so a call that can fail answers with the failure instead.
- **The application's models are imported.** What a camera gives back is the application's `Photo`,
  not a shape Weft invented, and the generated file names the module the project named.

## The gate

`tools/verify-capability.sh`: a capability is declared, the protocol is written for all three
targets, an application satisfies the Swift one by hand and `swiftc` type-checks the pair, and a
declaration naming a type Weft cannot write is refused by name rather than producing a protocol
nobody could implement.
