// The one file this package holds. The plugin runs before it compiles.
public enum WeftHost {
    public static let name = "host"
}

import SwiftUI

/// How a picture is loaded is the app's: its cache, its decode size, its placeholder. The generated
/// support file calls this and decides nothing itself.
@MainActor
@ViewBuilder
func weftImageLoader(_ url: URL, _ mode: ContentMode) -> some View {
    AsyncImage(url: url) { image in
        image.resizable().aspectRatio(contentMode: mode)
    } placeholder: {
        Color.clear
    }
}
