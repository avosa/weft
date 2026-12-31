import SwiftUI

/// A chip docked above a stage's foot: the height it sits above is a number the caller measured,
/// its edge is a hair or two wide by who it is, its corners round or a pill by its size, and its
/// count fills the chip and centres on both axes.
struct Docked: WeftComponent {
  let count: String
  var above: Double = 8
  var loud: Bool = false
  var small: Bool = false

  var body: some View {
    Text(count)
      .weftType(WeftType.body)
      .foregroundStyle(WeftColor.ink)
      .frame(maxWidth: .infinity)
      .frame(maxHeight: .infinity)
      .clipShape(.rect(cornerRadius: small ? WeftRadius.pill : 11))
      .weftBorder(WeftColor.ink, width: loud ? 2 : 1.5)
      .padding(.bottom, above)
  }
}
