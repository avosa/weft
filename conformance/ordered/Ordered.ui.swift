import SwiftUI

/// A card whose alert is read before the heading above it, wherever it is written: the order a
/// reader walks a screen is the design's, not the order the markup happens to take.
struct Ordered: WeftComponent {
  let title: String
  let alert: String

  var body: some View {
    VStack(spacing: WeftSpace.sm, alignment: .leading) {
      Text(title)
        .weftType(WeftType.headline)
        .foregroundStyle(WeftColor.ink)
        .accessibilityAddTraits(.isHeader)
      Text(alert)
        .weftType(WeftType.body)
        .foregroundStyle(WeftColor.ink)
        .accessibilitySortPriority(2)
    }
  }
}
