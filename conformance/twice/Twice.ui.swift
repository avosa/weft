import SwiftUI

/// A picture that opens on one tap and is loved on two: the single waits out the beat a second
/// tap would land in, so a double never opens.
struct Twice: WeftComponent {
  let name: String
  let label: String

  var onOpen: () -> Void = {}
  var onLove: () -> Void = {}

  var body: some View {
    Button(action: onOpen, label: {
      Text(name)
        .weftType(WeftType.body)
        .foregroundStyle(WeftColor.ink)
    })
      .onTapGesture(count: 2, perform: onLove)
      .accessibilityLabel(label)
  }
}
