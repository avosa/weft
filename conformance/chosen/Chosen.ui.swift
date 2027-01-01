import SwiftUI

/// A word that is one of a set, lit when it is the chosen one, and said to be so.
struct Chosen: WeftComponent {
  let word: String
  var on: Bool = false

  var onPick: () -> Void = {}

  var body: some View {
    Button(action: onPick, label: {
      Text(word)
        .weftType(WeftType.body)
        .foregroundStyle(WeftColor.ink)
    })
      .accessibilityLabel(word)
      .accessibilityAddTraits(on ? .isSelected : [])
  }
}
