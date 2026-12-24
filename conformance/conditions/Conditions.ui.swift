import SwiftUI

/// Two independent conditions, and one condition made of several operators.
struct Conditions: WeftComponent {
  let count: Double
  let note: String?
  let live: Bool

  var body: some View {
    VStack(spacing: WeftSpace.sm) {
      if count == 1 && live || count > 3 {
        Text("busy")
          .weftType(WeftType.headline)
          .foregroundStyle(WeftColor.ink)
      }
      if note != nil {
        Text(note)
          .weftType(WeftType.body)
          .foregroundStyle(WeftColor.inkMuted)
      }
    }
  }
}
