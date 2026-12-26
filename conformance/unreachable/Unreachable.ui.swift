import SwiftUI

/// A seat that is there and cannot be taken: the row still says who is in it, and answers nothing.
struct Unreachable: WeftComponent {
  /// Who is in the seat.
  let name: String
  /// Whether the seat is already taken, which is what makes it unreachable.
  let taken: Bool

  var onTake: () -> Void = {}

  var body: some View {
    Button(action: onTake, label: {
      Text(name)
        .weftType(WeftType.body)
        .foregroundStyle(WeftColor.ink)
    })
      .accessibilityLabel(name)
      .disabled(taken)
      .opacity(taken ? 0.5 : 1.0)
  }
}
