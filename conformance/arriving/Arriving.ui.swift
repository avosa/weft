import SwiftUI

/// A mark that pops as it arrives: it settles into place once, the way something landing does, and
/// then stays. A card already on the screen does not pop again.
///
/// Somebody who asked for less movement is given it already in place.
struct Arriving: WeftComponent {
  /// What it says.
  let said: String

  @State private var landed = weftOnce(WeftDuration.quick)

  var body: some View {
    Text(said)
      .weftType(WeftType.headline)
      .foregroundStyle(WeftColor.accent)
      .scaleEffect(1 + landed * 0.12)
  }
}
