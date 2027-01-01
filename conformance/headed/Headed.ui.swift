import SwiftUI

/// A title a reader lists and jumps between, and the line under it that it heads.
struct Headed: WeftComponent {
  let title: String
  let line: String

  var body: some View {
    VStack(alignment: .leading, spacing: WeftSpace.xs) {
      Text(title)
        .weftType(WeftType.headline)
        .foregroundStyle(WeftColor.ink)
        .accessibilityAddTraits(.isHeader)
      Text(line)
        .weftType(WeftType.body)
        .foregroundStyle(WeftColor.ink)
    }
  }
}
