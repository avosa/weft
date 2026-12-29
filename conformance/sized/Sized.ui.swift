import SwiftUI

/// Letters that have to be a share of something the caller sized: the initials on a disc as wide
/// as the face it stands in for. The scale cannot answer this one, because the size is the
/// caller's, so the token is taken at a size the component works out — and everything else about
/// the type, the family and the weight and the spacing, stays the scale's.
struct Sized: WeftComponent {
  let letters: String
  var size: WeftLength = WeftSpace.md

  var body: some View {
    ZStack(alignment: .center) {
      Text(letters)
        .weftType(WeftType.body.at(size * 0.4))
        .foregroundStyle(WeftColor.ink)
    }
      .frame(width: size)
      .frame(height: size)
  }
}
