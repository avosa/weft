import SwiftUI

/// Whether a word has anything in it, and whether a list does. Counting a thing and comparing the
/// count to nothing is asking whether it is empty, which every language spells with a word of its
/// own, so all three read back as the same question rather than as the same arithmetic.
struct Emptiness: WeftComponent {
  let word: String
  let names: [String]

  var body: some View {
    VStack(spacing: WeftSpace.xs) {
      if !word.isEmpty {
        Text(word)
          .weftType(WeftType.body)
          .foregroundStyle(WeftColor.ink)
      }
      if names.isEmpty {
        Text(word)
          .weftType(WeftType.footnote)
          .foregroundStyle(WeftColor.inkMuted)
      }
    }
  }
}
