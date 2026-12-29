import SwiftUI

/// A card with two more fanned behind it, which is how a count of something reads as several
/// rather than as one. Turned and nudged once and left there: arrangement, not animation.
struct Fanned: WeftComponent {
  let count: String

  /// One tile, the same at every width.
  static let weftFixedLayout = true

  var body: some View {
    ZStack {
      ZStack {
        Spacer()
      }
        .frame(width: 88, height: 88)
        .background(WeftColor.surfaceRaised)
        .clipShape(.rect(cornerRadius: WeftRadius.lg))
        .weftTurn(-9)
        .weftNudge(x: -10, y: -6)
      Text(count)
        .weftType(WeftType.headline)
        .foregroundStyle(WeftColor.onAccent)
        .monospacedDigit()
        .frame(width: 88, height: 88)
        .background(WeftColor.accent)
        .clipShape(.rect(cornerRadius: WeftRadius.lg))
        .weftShadow(color: WeftColor.accent, radius: 11)
    }
      .frame(width: 88, height: 88)
  }
}
