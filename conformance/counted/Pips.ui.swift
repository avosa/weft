import SwiftUI

struct Pips: WeftComponent {
  let places: Int
  let label: String

  var body: some View {
    HStack(spacing: WeftSpace.xxs) {
      for at in 0 ..< places {
        ZStack {
          Spacer()
        }
          .id(at)
          .frame(width: 28, height: 5)
          .background(WeftColor.accent)
      }
    }
      .accessibilityLabel(label)
  }
}
