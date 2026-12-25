import SwiftUI

/// A component the host supplies, nudged from where the layout put it. Where a thing is drawn is
/// Weft's word about the box around it, never a parameter the host's own component declares.
struct Placed: WeftComponent {
  let said: String

  /// One tile, the same at every width.
  static let weftFixedLayout = true

  var body: some View {
    ZStack {
      Welcome(name: said)
        .weftNudge(x: -6, y: 2)
        .opacity(0.8)
    }
      .frame(width: 88, height: 88)
  }
}
