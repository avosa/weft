import SwiftUI

/// A card on the fill that runs between two colours.
struct Filled: WeftComponent {
  let title: String

  var body: some View {
    VStack(spacing: WeftSpace.sm) {
      Text(title)
        .weftType(WeftType.headline)
        .foregroundStyle(WeftColor.ink)
    }
      .padding(WeftSpace.md)
      .background(WeftGradient.money)
      .clipShape(.rect(cornerRadius: WeftRadius.lg))
  }
}
