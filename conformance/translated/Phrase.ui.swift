import SwiftUI

/// A phrase from the app's own catalogue, with and without a hole to fill.
struct Phrase: WeftComponent {
  let name: String

  var body: some View {
    VStack(spacing: WeftSpace.sm) {
      Text(t("feed.quote"))
        .weftType(WeftType.headline)
        .foregroundStyle(WeftColor.ink)
      Text(t("feed.greeting", ["name": name]))
        .weftType(WeftType.body)
        .foregroundStyle(WeftColor.inkMuted)
    }
  }
}
