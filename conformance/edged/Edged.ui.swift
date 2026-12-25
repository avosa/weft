import SwiftUI

struct Edged: WeftComponent {
  let said: String

  var body: some View {
    VStack {
      Text(said)
        .weftType(WeftType.body)
        .foregroundStyle(WeftColor.ink)
    }
      .padding(.top, weftSafeTop)
      .padding(.bottom, weftSafeBottom)
  }
}
