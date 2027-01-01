import SwiftUI

/// A line of words that wraps at the edge of what holds it, like a paragraph: every word keeps
/// its own width and the ones that do not fit take the next line.
struct Wrapping: WeftComponent {
  let first: String
  let second: String
  let third: String

  var body: some View {
    WeftFlow(spacing: WeftSpace.xs) {
      Text(first)
        .weftType(WeftType.body)
        .foregroundStyle(WeftColor.ink)
      Text(second)
        .weftType(WeftType.body)
        .foregroundStyle(WeftColor.ink)
      Text(third)
        .weftType(WeftType.body)
        .foregroundStyle(WeftColor.ink)
    }
  }
}
