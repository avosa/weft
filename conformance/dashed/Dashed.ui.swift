import SwiftUI

/// The outline of something that is not there yet: a block drawn in dashes, in the shape of what
/// is coming. A solid edge would read as a thing in its own right.
struct Dashed: WeftComponent {
  /// What it says, where it says anything.
  var said: String = ""

  var body: some View {
    VStack {
      Text(said)
        .weftType(WeftType.footnote)
        .foregroundStyle(WeftColor.inkMuted)
    }
      .frame(maxWidth: .infinity)
      .padding(WeftSpace.md)
      .clipShape(RoundedRectangle(cornerRadius: WeftRadius.lg))
      .weftBorder(WeftColor.border, 1, 6)
  }
}
