import SwiftUI

/// A bar two sides share by their points: each side's stretch is its share of the row, and the
/// two together are the whole of it whatever the share.
struct Banded: WeftComponent {
  var share: Double = 0.5

  var body: some View {
    HStack(spacing: WeftSpace.xs) {
      HStack(spacing: WeftSpace.xs) {
        Spacer()
      }
        .frame(height: 8)
        .containerRelativeFrame(.horizontal) { length, _ in length * share }
        .background(WeftColor.ink)
      HStack(spacing: WeftSpace.xs) {
        Spacer()
      }
        .frame(height: 8)
        .containerRelativeFrame(.horizontal) { length, _ in length * (1.0 - share) }
        .background(WeftColor.border)
    }
      .frame(maxWidth: .infinity)
  }
}
