import SwiftUI

struct Lines: WeftComponent {
  let said: String

  var body: some View {
    VStack {
      Text(said)
        .weftType(WeftType.body)
        .lineSpacing(4)
        .tracking(0.4)
        .foregroundStyle(WeftColor.ink)
    }
  }
}
