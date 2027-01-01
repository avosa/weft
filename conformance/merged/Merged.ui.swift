import SwiftUI

/// A count and what it counts, read as one thing rather than as two: a reader meeting "12" and
/// "unread" apart has to put them together itself, which is a guess about word order.
struct Merged: WeftComponent {
  let count: String
  let said: String

  var body: some View {
    HStack(spacing: WeftSpace.xs) {
      Text(count)
        .weftType(WeftType.body)
        .foregroundStyle(WeftColor.ink)
      Text(said)
        .weftType(WeftType.footnote)
        .foregroundStyle(WeftColor.ink)
    }
      .accessibilityElement(children: .combine)
  }
}
