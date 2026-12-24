import SwiftUI

/// A card with a hairline in the same shape its corners have.
struct Bordered: WeftComponent {
  let title: String

  var body: some View {
    VStack(spacing: WeftSpace.sm) {
      Text(title)
        .weftType(WeftType.headline)
        .foregroundStyle(WeftColor.ink)
    }
      .padding(WeftSpace.md)
      .background(WeftColor.surface)
      .clipShape(.rect(cornerRadius: WeftRadius.lg))
      .weftBorder(WeftColor.border, width: 1)
  }
}
