import SwiftUI

/// Four cells in a grid, one of them only when asked for: a grid holds what is written into it,
/// not only what a loop puts there.
struct Cells: WeftComponent {
  var more: Bool = false

  var body: some View {
    LazyVGrid(columns: Array(repeating: GridItem(.flexible(), spacing: WeftSpace.xs), count: 2), spacing: WeftSpace.xs) {
      Text("One")
        .weftType(WeftType.body)
        .foregroundStyle(WeftColor.ink)
      Text("Two")
        .weftType(WeftType.body)
        .foregroundStyle(WeftColor.ink)
      if more {
        Text("Three")
          .weftType(WeftType.body)
          .foregroundStyle(WeftColor.ink)
      }
    }
  }
}
