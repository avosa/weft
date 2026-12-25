import SwiftUI

/// A word in the colour a caller asks for, which is the brand colour when nobody asks.
struct Toned: WeftComponent {
  let word: String
  var tone: Color = WeftColor.accent

  var body: some View {
    Text(word)
      .weftType(WeftType.footnote)
      .foregroundStyle(tone)
  }
}
