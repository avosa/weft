import SwiftUI

/// A word that breathes: it shrinks a little and fades a little and comes back, so a glance reads
/// something live rather than something stuck.
///
/// Somebody who asked for less movement is given it at its full size.
struct Scaled: WeftComponent {
  /// What it says.
  let said: String

  @State private var breath = weftSway(WeftDuration.settle)

  var body: some View {
    Text(said)
      .weftType(WeftType.body)
      .foregroundStyle(WeftColor.accent)
      .scaleEffect(1 - breath * 0.2)
      .opacity(1 - breath * 0.45)
  }
}
