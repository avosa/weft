import SwiftUI

struct Named: WeftComponent {
  let title: String

  var body: some View {
    HStack(spacing: WeftSpace.sm) {
      Slot("mark")
      Text(title)
        .weftType(WeftType.headline)
        .foregroundStyle(WeftColor.ink)
      Spacer()
      Slot("trailing")
    }
  }
}
