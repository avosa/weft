import SwiftUI

/// A panel rising from the bottom edge: rounded where it meets the room, square where it meets the
/// screen, because a corner there would show the screen through it.
struct Panelled: WeftComponent {
  var body: some View {
    VStack {
      Spacer()
    }
      .frame(maxWidth: .infinity)
      .frame(height: 200)
      .background(WeftColor.ink)
      .clipShape(.rect(topLeadingRadius: WeftRadius.lg, topTrailingRadius: WeftRadius.lg))
  }
}
