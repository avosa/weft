import SwiftUI

struct Padded: WeftComponent {
  let said: String

  var body: some View {
    Text(said)
      .weftType(WeftType.body)
      .foregroundStyle(WeftColor.ink)
      .padding(.horizontal, WeftSpace.md)
      .padding(.top, WeftSpace.xxs)
  }
}
