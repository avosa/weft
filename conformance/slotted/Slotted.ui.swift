import SwiftUI

struct Slotted: WeftComponent {
  let title: String

  var body: some View {
    HStack(spacing: WeftSpace.sm) {
      Text(title)
        .weftType(WeftType.headline)
        .foregroundStyle(WeftColor.ink)
      Spacer()
      Slot()
    }
  }
}
