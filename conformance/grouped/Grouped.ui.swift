import SwiftUI

/// Two words that come and go together. A condition holding two things groups them; it does not
/// arrange them, so the row around them stays one row.
struct Grouped: WeftComponent {
  let title: String
  let note: String
  var shown: Bool = false

  var body: some View {
    HStack(spacing: WeftSpace.sm) {
      if shown {
        Text(title)
          .weftType(WeftType.headline)
          .foregroundStyle(WeftColor.ink)
        Text(note)
          .weftType(WeftType.footnote)
          .foregroundStyle(WeftColor.ink)
      }
    }
  }
}
