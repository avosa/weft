import SwiftUI

/// A gauge that pops the moment a count runs past what there is room for, and then holds still.
///
/// Not when it arrives, and not while it stays past: the one moment it crosses. A component that
/// could only say "when I arrive" had to say nothing at all here, because arriving is not what
/// happened — a reader typed one letter too many, and the thing that says so has to say it then.
///
/// Somebody who asked for less movement is given it already in place.
struct Becoming: WeftComponent {
  /// What it says.
  let said: String
  /// Whether there is more written than there is room for.
  var over: Bool = false

  @State private var popped = weftOnce(WeftDuration.quick, on: over)

  var body: some View {
    Text(said)
      .weftType(WeftType.body)
      .foregroundStyle(over ? WeftColor.accent : WeftColor.inkMuted)
      .scaleEffect(1 + popped * 0.14)
  }
}
