import SwiftUI

/// The sweep that says a surface is still fetching: a soft band travelling across the block and
/// starting again, so it reads as a gentle pulse rather than a hard line crossing.
///
/// Somebody who asked for less movement is given the block at rest.
struct Turning: WeftComponent {
  var corner: WeftCorner = WeftRadius.sm

  @State private var phase = weftLoop(WeftDuration.settle)

  var body: some View {
    VStack {
      Spacer()
    }
      .frame(maxWidth: .infinity)
      .background(WeftColor.surface)
      .opacity(0.4 + phase * 0.3)
      .clipShape(RoundedRectangle(cornerRadius: corner))
  }
}
