import SwiftUI

/// A card on the fill that runs between two colours, or on a flat one where the caller says so.
///
/// The choice is the point: a fill that is a gradient on one branch and a colour on another is two
/// types, and every platform has its own way of answering with one of them. Compose reads the
/// colour as the single-stop brush it already is; SwiftUI erases both branches to one style; the
/// browser has no types to reconcile. Without this trio each platform's own compiler was the only
/// thing that would have said so, and only for whichever project happened to write one.
struct Filled: WeftComponent {
  let title: String
  /// Whether to fill flat rather than with the gradient.
  var flat: Bool = false

  var body: some View {
    VStack(spacing: WeftSpace.sm) {
      Text(title)
        .weftType(WeftType.headline)
        .foregroundStyle(WeftColor.ink)
    }
      .padding(WeftSpace.md)
      .background(flat ? WeftColor.surface : WeftGradient.money)
      .clipShape(.rect(cornerRadius: WeftRadius.lg))
  }
}
