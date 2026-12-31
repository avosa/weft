import SwiftUI

/// A label held to the whole of its row centres its lines, as a label held to a stated width
/// does; a row's share is a width too.
struct Centred: WeftComponent {
  let word: String
  let aside: String

  var body: some View {
    HStack(spacing: WeftSpace.xs) {
      Text(word)
        .weftType(WeftType.body)
        .foregroundStyle(WeftColor.ink)
        .frame(maxWidth: .infinity)
      Text(aside)
        .weftType(WeftType.body)
        .foregroundStyle(WeftColor.ink)
        .frame(width: 64)
    }
  }
}
