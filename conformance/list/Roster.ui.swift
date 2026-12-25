import SwiftUI

struct Roster: WeftComponent {
  let names: [String]
  let total: Double
  var onPick: (String) -> Void = { _ in }
  @State private var expanded = false

  var body: some View {
    VStack(spacing: WeftSpace.sm) {
      if total == 0.0 {
        Text("None yet")
          .weftType(WeftType.body)
          .foregroundStyle(WeftColor.inkMuted)
      } else {
        Text(total)
          .weftType(WeftType.headline)
          .foregroundStyle(WeftColor.ink)
      }
      List {
        for name in names {
          Button(action: { onPick(name) }, label: {
            Text(name)
              .weftType(WeftType.body)
              .foregroundStyle(WeftColor.ink)
          })
            .accessibilityLabel(name)
        }
      }
      Button(action: { expanded.toggle() }, label: {
        Text("More")
          .weftType(WeftType.body)
          .foregroundStyle(WeftColor.accent)
      })
        .accessibilityLabel("Toggle")
    }
    .background(WeftColor.surface)
  }
}
