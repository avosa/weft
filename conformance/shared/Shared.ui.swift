import SwiftUI

/// A bar that fills a share of what holds it. The share is a width rather than a drawing, so no
/// platform measures anything: each says a fraction of the parent in its own words.
struct Shared: WeftComponent {
  let share: Double
  let label: String

  var body: some View {
    ZStack {
      Spacer()
    }
      .frame(height: 8)
      .containerRelativeFrame(.horizontal) { length, _ in length * share }
      .background(WeftColor.surface)
      .accessibilityLabel(label)
  }
}
