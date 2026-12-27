import SwiftUI

/// A panel that is as tall as what is on it, up to a share of the screen it rises over: a short one
/// hugs its rows and a long one stops at its cap.
struct Capped: WeftComponent {
  /// How much of the screen it may take, as a share of one.
  let cap: Double
  /// How tall the screen is, which only the platform laying it out knows.
  let screen: Double

  var body: some View {
    VStack {
      Spacer()
    }
      .frame(maxWidth: .infinity)
      .frame(maxHeight: screen * cap)
      .background(WeftColor.ink)
  }
}
