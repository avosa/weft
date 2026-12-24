import SwiftUI

struct Catalogue: WeftComponent {
  let names: [String]
  var onPick: (String) -> Void = { _ in }

  var body: some View {
    LazyVGrid(columns: Array(repeating: GridItem(.flexible(), spacing: WeftSpace.xs), count: 4), spacing: WeftSpace.xs) {
      for name in names {
        Button(action: { onPick(name) }, label: {
          Text(name)
            .weftType(WeftType.body)
            .foregroundStyle(WeftColor.ink)
        })
          .accessibilityLabel(name)
      }
    }
      .frame(maxWidth: .infinity)
  }
}
