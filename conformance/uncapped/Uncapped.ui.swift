import SwiftUI

/// A panel as tall as its rows, capped at a share of the screen only when it scrolls: the cap is
/// nothing otherwise, which Compose says as a length not specified and the web as no style.
struct Uncapped: WeftComponent {
  let title: String
  let screen: Double
  var scrolls: Bool = false

  var body: some View {
    VStack(spacing: WeftSpace.sm) {
      Text(title)
        .weftType(WeftType.body)
        .foregroundStyle(WeftColor.surface)
    }
      .frame(maxWidth: .infinity)
      .frame(maxHeight: scrolls ? screen * 0.8 : nil)
      .background(WeftColor.ink)
  }
}
