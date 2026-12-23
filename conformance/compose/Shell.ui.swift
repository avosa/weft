import SwiftUI

/// A shell that draws the greeting beside it.
struct Shell: WeftComponent {
  let title: String
  var onPicked: () -> Void = {}

  var body: some View {
    VStack(spacing: WeftSpace.md) {
      Greeting(name: title, onGreet: { onPicked() })
      Text("below")
        .weftType(WeftType.body)
        .foregroundStyle(WeftColor.inkMuted)
    }
  }
}
