import SwiftUI

/// A component whose root asks for nothing of its own: whoever draws it still places it, clips
/// it and grounds it, so the root carries the caller's modifier on every target.
struct Rooted: WeftComponent {
  let name: String

  var body: some View {
    VStack(spacing: WeftSpace.xs) {
      Text(name)
        .weftType(WeftType.body)
        .foregroundStyle(WeftColor.ink)
    }
  }
}
