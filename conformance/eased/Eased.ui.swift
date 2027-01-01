import SwiftUI

/// A card that changes on the curve the design names, rather than on whatever each platform eases
/// with: the same four numbers reach all three.
struct Eased: WeftComponent {
  let said: String
  let shown: Bool

  var body: some View {
    VStack(spacing: WeftSpace.sm) {
      Text(said)
        .weftType(WeftType.body)
        .foregroundStyle(WeftColor.ink)
    }
      .padding(WeftSpace.md)
      .background(WeftColor.surface)
      .weftMotion(WeftDuration.quick, value: shown, curve: WeftCurve.brisk)
  }
}
