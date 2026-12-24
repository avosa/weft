/// The app's own translation catalogue, which every client already carries and Weft never writes.
func t(_ key: String) -> String { key }
func t(_ key: String, _ holes: [String: String]) -> String { key }

// The app's own types, which Weft never writes: the two brand components the adapter file names.
// The model lives in its own module, under ChatModels.
import ChatModels
import SwiftUI

struct ChatAvatar: View {
    enum Size { case small, medium, large }
    let url: String
    let size: Size
    var body: some View { Color.gray.frame(width: 44, height: 44) }
}

struct UnreadDot: View {
    var body: some View { Circle().fill(WeftColor.unread).frame(width: 8, height: 8) }
}

/// How a picture is loaded is the app's: its cache, its decode size, its placeholder. The support
/// file calls this and decides nothing itself.
@MainActor
@ViewBuilder
func weftImageLoader(_ url: URL, _ mode: ContentMode) -> some View {
    AsyncImage(url: url) { image in
        image.resizable().aspectRatio(contentMode: mode)
    } placeholder: {
        Color.clear
    }
}
