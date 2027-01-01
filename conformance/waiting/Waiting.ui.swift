import SwiftUI

/// A row that says something is on its way: the waiting mark in the accent beside the word for
/// it, a second mark at its own size and in the ink it falls back to, a rule under the row in the
/// separator it falls back to, and another in the colour it is given.
struct Waiting: WeftComponent {
  let word: String

  var body: some View {
    VStack(spacing: WeftSpace.sm, alignment: .leading) {
      HStack(spacing: WeftSpace.sm) {
        ProgressView()
          .foregroundStyle(WeftColor.accent)
        Text(word)
          .weftType(WeftType.body)
          .foregroundStyle(WeftColor.ink)
      }
      ProgressView()
        .frame(width: 16, height: 16)
      Divider()
      Divider()
        .overlay(WeftColor.accent)
    }
  }
}
