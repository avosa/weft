import SwiftUI

struct Signature: WeftComponent {
  enum Size: String {
    case small
    case large
  }

  let title: String
  let count: Double
  let ratio: Double
  let live: Bool
  let names: [String]
  let note: String?
  let size: Size
  var compact: Bool = false
  var onPick: (String, Double) -> Void = { _, _ in }
  var onClose: () -> Void = {}
  @State private var expanded = false

  var total: some Equatable {
    count + names.count
  }

  var body: some View {
    VStack(spacing: WeftSpace.sm) {
      Text(title)
        .weftType(WeftType.headline)
        .foregroundStyle(WeftColor.ink)
      if live {
        Text(total)
          .weftType(WeftType.body)
          .foregroundStyle(WeftColor.ink)
      } else if ratio > 0.5 {
        Text(ratio)
          .weftType(WeftType.body)
          .foregroundStyle(WeftColor.inkMuted)
      } else {
        Text(note)
          .weftType(WeftType.body)
          .foregroundStyle(WeftColor.inkMuted)
      }
      Button(action: { expanded.toggle() }, label: {
        Text("More")
          .weftType(WeftType.body)
          .foregroundStyle(WeftColor.accent)
      })
        .accessibilityLabel("Toggle")
      Button(action: onClose, label: {
        Text("Close")
          .weftType(WeftType.body)
          .foregroundStyle(WeftColor.accent)
      })
        .accessibilityLabel("Close")
    }
  }
}
