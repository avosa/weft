import SwiftUI

/// How many characters a word has, and how many names a list holds. Each language spells a count
/// its own way — `.count` in Swift, `.count()` in Kotlin, `.length` in TypeScript — and every
/// reader reads back what its own emitter writes.
struct Counting: WeftComponent {
  let word: String
  let names: [String]

  var body: some View {
    VStack(spacing: WeftSpace.xs) {
      if word.count != 0 {
        Text(word)
          .weftType(WeftType.body)
          .foregroundStyle(WeftColor.ink)
      }
      if names.count != 0 {
        Text(word)
          .weftType(WeftType.footnote)
          .foregroundStyle(WeftColor.inkMuted)
      }
    }
  }
}
