import SwiftUI

/// The dot that says a call is running: it breathes from full to faint and back, which reads as
/// something live rather than something blinking.
///
/// Somebody who asked for less movement is given the dot at full, which still says the call is on
/// without anything moving on their screen.
struct Swaying: WeftComponent {
  @State private var breath = weftSway(WeftDuration.quick)

  var body: some View {
    VStack {
      Spacer()
    }
      .frame(maxWidth: .infinity)
      .background(WeftColor.accent)
      .opacity(1 - breath * 0.6)
      .clipShape(RoundedRectangle(cornerRadius: WeftRadius.pill))
      .accessibilityHidden(true)
  }
}
