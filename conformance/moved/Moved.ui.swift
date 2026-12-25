import SwiftUI

struct Moved: WeftComponent {
  let said: String
  var chosen: Bool = false

  var body: some View {
    VStack {
      Text(said)
        .weftType(WeftType.body)
        .foregroundStyle(chosen ? WeftColor.accent : WeftColor.ink)
    }
      .weftMotion(WeftDuration.liquid, value: chosen)
  }
}
