import SwiftUI

/// A box that either shares its row's width evenly or takes only the width of what is inside it:
/// the same box, filling or hugging, which is one width said with a condition.
struct Evened: WeftComponent {
  /// Whether the row it sits in shares its width evenly.
  var even: Bool = false

  var body: some View {
    VStack {
      Spacer()
    }
      .frame(maxWidth: even ? .infinity : nil)
      .background(WeftColor.surface)
  }
}
