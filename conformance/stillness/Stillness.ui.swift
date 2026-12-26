import SwiftUI

/// A word that changes colour, moving quickly for somebody who asked for less movement and
/// settling for everybody else.
struct Stillness: WeftComponent {
  let said: String
  var chosen: Bool = false

  var body: some View {
    VStack {
      Text(said)
        .weftType(WeftType.body)
        .foregroundStyle(chosen ? WeftColor.accent : WeftColor.ink)
    }
      .weftMotion(weftStillPreferred ? WeftDuration.quick : WeftDuration.settle, value: chosen)
  }
}
