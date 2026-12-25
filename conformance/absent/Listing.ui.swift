import SwiftUI

struct Listing: WeftComponent {
  let label: String
  var names: [String] = []

  var body: some View {
    VStack(spacing: WeftSpace.xs) {
      for name in names {
        Text(name)
          .weftType(WeftType.body)
          .foregroundStyle(WeftColor.ink)
      }
    }
      .accessibilityLabel(label)
  }
}
