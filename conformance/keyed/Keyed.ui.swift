import SwiftUI

/// A list drawn one row per thing, each row known by the thing's own name rather than by the
/// whole of it. What a row is known by is said on the row and belongs to the loop around it.
struct Keyed: WeftComponent {
  let names: [String]

  var body: some View {
    List {
      for name in names {
        Text(name)
          .weftType(WeftType.body)
          .foregroundStyle(WeftColor.ink)
          .id(name)
      }
    }
  }
}
