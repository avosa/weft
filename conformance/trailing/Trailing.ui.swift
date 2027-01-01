import SwiftUI

/// A row with a column of two lines that each push a word to their far edge, and a glyph after
/// the column: the column takes the row's leftover room, and the glyph keeps its own.
struct Trailing: WeftComponent {
  let name: String
  let said: String
  let when: String
  let count: String
  let tail: String

  var body: some View {
    HStack(spacing: WeftSpace.md) {
      VStack(alignment: .leading, spacing: WeftSpace.xxs) {
        HStack(spacing: WeftSpace.xs) {
          Text(name)
            .weftType(WeftType.body)
            .foregroundStyle(WeftColor.ink)
          Spacer()
          Text(when)
            .weftType(WeftType.footnote)
            .foregroundStyle(WeftColor.ink)
        }
        HStack(spacing: WeftSpace.xs) {
          Text(said)
            .weftType(WeftType.footnote)
            .foregroundStyle(WeftColor.ink)
          Spacer()
          Text(count)
            .weftType(WeftType.footnote)
            .foregroundStyle(WeftColor.ink)
        }
      }
      Text(tail)
        .weftType(WeftType.body)
        .foregroundStyle(WeftColor.ink)
    }
      .frame(maxWidth: .infinity)
  }
}
