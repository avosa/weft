import SwiftUI

/// A word in one of three colours, chosen between in one expression. The choice inside the
/// choice is bracketed, because Swift reads the operator from the right and nothing else does.
struct Triple: WeftComponent {
  let word: String
  var won: Bool = false
  var chosen: Bool = false

  var body: some View {
    Text(word)
      .weftType(WeftType.body)
      .foregroundStyle(won ? WeftColor.ink : (chosen ? WeftColor.inkMuted : WeftColor.surface))
  }
}
