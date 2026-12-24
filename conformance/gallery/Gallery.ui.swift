import SwiftUI

struct Gallery: WeftComponent {
  let title: String
  let note: String
  let url: String
  let shown: Bool
  var onPick: () -> Void = {}

  var body: some View {
    ScrollView(spacing: WeftSpace.md) {
      HStack(spacing: WeftSpace.sm, alignment: .center) {
        WeftImage(url: url, fit: .cover)
          .aspectRatio(1.78, contentMode: .fill)
          .clipShape(.rect(cornerRadius: WeftRadius.md))
          .accessibilityHidden(true)
        VStack(spacing: WeftSpace.xs) {
          Text(title)
            .weftType(WeftType.headline)
            .foregroundStyle(WeftColor.ink)
            .lineLimit(1)
          Text(note)
            .weftType(WeftType.body)
            .foregroundStyle(WeftColor.inkMuted)
            .opacity(0.8)
        }
          .frame(maxWidth: 320)
        WeftImage(name: "star", fit: .fit)
          .accessibilityHidden(true)
        Spacer()
        Button(action: onPick, label: {
          Text("Pick")
            .weftType(WeftType.body)
            .foregroundStyle(WeftColor.accent)
        })
          .accessibilityLabel("Pick")
          .accessibilityHint("Shows the detail")
      }
      Divider()
      ZStack(alignment: .center) {
        if shown {
          Text("shown")
            .weftType(WeftType.body)
            .foregroundStyle(WeftColor.ink)
        } else {
          Text("hidden")
            .weftType(WeftType.body)
            .foregroundStyle(WeftColor.inkMuted)
        }
      }
        .frame(width: 120)
    }
      .padding(WeftSpace.lg)
      .background(WeftColor.surface)
      .frame(maxWidth: .infinity)
  }
}
