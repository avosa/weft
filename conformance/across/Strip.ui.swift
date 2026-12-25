import SwiftUI

struct Strip: WeftComponent {
  let words: [String]

  var body: some View {
    ScrollView(.horizontal) {
      HStack(spacing: WeftSpace.sm) {
        for word in words {
          Text(word)
            .weftType(WeftType.body)
            .foregroundStyle(WeftColor.ink)
        }
      }
    }
  }
}
