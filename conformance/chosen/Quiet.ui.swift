import SwiftUI

struct Quiet: WeftComponent {
  let word: String
  var quiet: Bool = false

  var body: some View {
    VStack {
      Text(word)
        .weftType(WeftType.body)
        .fontWeight(quiet ? .regular : .semibold)
        .foregroundStyle(WeftColor.ink)
    }
  }
}
