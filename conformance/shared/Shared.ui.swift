import SwiftUI

/// Two or three places a caller fills: side by side, or one beside two stacked. A place filled
/// under a row here and a column there carries no scope, and each takes the room it asks for.
struct Shared: WeftComponent {
  var count: Int = 2

  var body: some View {
    HStack(spacing: WeftSpace.xxxs) {
      Slot("first")
        .frame(maxWidth: .infinity)
        .frame(maxHeight: .infinity)
      if count == 2 {
        Slot("second")
          .frame(maxWidth: .infinity)
          .frame(maxHeight: .infinity)
      }
      if count == 3 {
        VStack(spacing: WeftSpace.xxxs) {
          Slot("second")
            .frame(maxWidth: .infinity)
            .frame(maxHeight: .infinity)
          Slot("third")
            .frame(maxWidth: .infinity)
            .frame(maxHeight: .infinity)
        }
          .frame(maxWidth: .infinity)
          .frame(maxHeight: .infinity)
      }
    }
      .frame(maxWidth: .infinity)
      .frame(maxHeight: .infinity)
  }
}
