import SwiftUI

/// A way out of an account, which says on the way whether to clear what this device kept.
struct Payload: WeftComponent {
  let title: String
  var onLeave: (_ purgeLocal: Bool) -> Void = { _ in }

  var body: some View {
    VStack(spacing: WeftSpace.md) {
      Text(title)
        .weftType(WeftType.headline)
        .foregroundStyle(WeftColor.ink)
      Button(action: { onLeave(true) }, label: {
        Text("Leave and clear")
          .weftType(WeftType.body)
          .foregroundStyle(WeftColor.accent)
      })
        .accessibilityLabel("Leave and clear")
      Button(action: { onLeave(false) }, label: {
        Text("Leave")
          .weftType(WeftType.body)
          .foregroundStyle(WeftColor.inkMuted)
      })
        .accessibilityLabel("Leave")
    }
    .padding(WeftSpace.lg)
  }
}
