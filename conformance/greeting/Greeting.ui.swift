import SwiftUI

/// A greeting with a title, a detail and one button.
struct Greeting: WeftComponent {
  let title: String
  let detail: String
  var onOpen: () -> Void = {}

  var body: some View {
    VStack(spacing: WeftSpace.md) {
      Text("Hello \(title), welcome")
        .weftType(WeftType.headline)
        .foregroundStyle(WeftColor.ink)
      Text(detail)
        .weftType(WeftType.body)
        .foregroundStyle(WeftColor.inkMuted)
      Button(action: onOpen, label: {
        Text("Open")
          .weftType(WeftType.headline)
          .foregroundStyle(WeftColor.accent)
      })
        .accessibilityLabel("Open")
    }
    .padding(WeftSpace.lg)
    .background(WeftColor.surface)
    .frame(maxWidth: .infinity)
  }
}
