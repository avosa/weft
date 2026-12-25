import SwiftUI

struct Newest: WeftComponent {
  let lines: [String]

  var body: some View {
    ScrollView {
      VStack(spacing: WeftSpace.xs) {
        for line in lines {
          Text(line)
            .weftType(WeftType.body)
            .foregroundStyle(WeftColor.ink)
        }
      }
    }
      .defaultScrollAnchor(.bottom)
  }
}
