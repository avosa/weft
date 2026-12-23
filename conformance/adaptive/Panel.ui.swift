import SwiftUI

struct Panel: WeftComponent {
  let title: String
  let detail: String

  var body: some View {
    VStack(spacing: weftWidth.pick(compact: WeftSpace.sm, expanded: WeftSpace.lg)) {
      Text(title)
        .weftType(WeftType.headline)
        .foregroundStyle(WeftColor.ink)
      switch weftWidth {
      case .compact:
        Text(detail)
          .weftType(WeftType.body)
          .foregroundStyle(WeftColor.inkMuted)
          .lineLimit(2)
      case .expanded:
        Text(detail)
          .weftType(WeftType.body)
          .foregroundStyle(WeftColor.ink)
      }
    }
    .background(WeftColor.surface)
  }
}
