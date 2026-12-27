import SwiftUI

/// A ring that leaves and fades, starting a third of the way into its own turn so three of them
/// read as sound going out rather than one ring blinking.
struct Shared: WeftComponent {
  @State private var out = weftLoop(WeftDuration.settle, share: 0.33)

  var body: some View {
    VStack {
      Spacer()
    }
      .frame(width: 40)
      .frame(height: 40)
      .background(WeftColor.accent)
      .clipShape(RoundedRectangle(cornerRadius: WeftRadius.pill))
      .opacity(1.0 - out)
      .scaleEffect(1.0 + out * 2.4)
  }
}
