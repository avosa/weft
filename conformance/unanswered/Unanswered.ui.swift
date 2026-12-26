import SwiftUI

/// A question with two answers, which starts with neither of them given.
struct Unanswered: WeftComponent {
  let question: String
  @State private var said: Bool? = nil

  var body: some View {
    VStack(spacing: WeftSpace.sm) {
      Text(question)
        .weftType(WeftType.body)
        .foregroundStyle(WeftColor.ink)
      Button(action: { said = true }, label: {
        Text("Yes")
          .weftType(WeftType.body)
          .foregroundStyle(said == true ? WeftColor.accent : WeftColor.inkMuted)
      })
        .accessibilityLabel("Yes")
      Button(action: { said = false }, label: {
        Text("No")
          .weftType(WeftType.body)
          .foregroundStyle(said == false ? WeftColor.accent : WeftColor.inkMuted)
      })
        .accessibilityLabel("No")
    }
  }
}
