import SwiftUI

/// A bar as tall as it is told: the gauge a level is drawn as, where how tall is the level itself
/// rather than a number known when this was written.
struct Told: WeftComponent {
  /// How tall the bar stands, which the caller works out from whatever it is measuring.
  let tall: Double

  var body: some View {
    VStack {
      Spacer()
    }
      .frame(width: 3)
      .frame(height: tall)
      .background(WeftColor.accent)
      .clipShape(RoundedRectangle(cornerRadius: WeftRadius.pill))
  }
}
