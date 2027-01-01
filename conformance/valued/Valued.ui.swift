import SwiftUI

/// A dial's own figure, said apart from its name: a reader announcing it says the name once and
/// the value every time it moves, which is why the two are told apart.
struct Valued: WeftComponent {
  let title: String
  let reading: String

  var body: some View {
    VStack(spacing: WeftSpace.xs, alignment: .leading) {
      Text(title)
        .weftType(WeftType.body)
        .foregroundStyle(WeftColor.ink)
      Text(reading)
        .weftType(WeftType.footnote)
        .foregroundStyle(WeftColor.ink)
        .accessibilityLabel(title)
        .accessibilityValue(reading)
    }
  }
}
