import SwiftUI

/// A tile with a mark drawn over its corner.
///
/// An overlay is not a stack: a stack takes the size of the largest thing in it, and an overlay
/// takes the size of what it is drawn over. The difference is a hairline that follows a bubble's
/// edge against one that decides how big the bubble is, and every platform spells it differently —
/// a modifier here, a box that does not grow on Android, a positioned layer in a browser.
struct Covered: WeftComponent {
  /// What the tile says.
  let title: String
  /// What a reader is told the mark means.
  let markLabel: String

  var body: some View {
    VStack(spacing: WeftSpace.xs) {
      Text(title)
        .weftType(WeftType.headline)
        .foregroundStyle(WeftColor.ink)
    }
      .padding(WeftSpace.md)
      .background(WeftColor.surface)
      .clipShape(.rect(cornerRadius: WeftRadius.lg))
      .overlay(alignment: .topTrailing) {
        Text(markLabel)
          .weftType(WeftType.footnote)
          .fontWeight(.heavy)
          .foregroundStyle(WeftColor.accent)
      }
  }
}
