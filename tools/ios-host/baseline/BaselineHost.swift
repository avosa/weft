// Everything the regression baseline's generated SwiftUI expects an application to already have.
//
// The corpus is every component the conformance suite holds, which is the whole of what this
// compiler can write, so this is the smallest application that can host all of it: the translation
// catalogue, the one adapter the baseline declares, and the image loader the support file calls.
import SwiftUI

/// The app's own translation catalogue, which every client already carries and Weft never writes.
func t(_ key: String) -> String { key }
func t(_ key: String, _ holes: [String: String]) -> String { key }

/// The one adapter the baseline declares: a component the host supplies and Weft only calls.
struct Welcome: View {
    let name: String
    var onGreet: () -> Void = {}
    var body: some View { Text(name) }
}

/// How a picture is loaded is the app's: its cache, its decode size, its placeholder.
@MainActor
@ViewBuilder
func weftImageLoader(_ url: URL, _ mode: ContentMode) -> some View {
    AsyncImage(url: url) { image in
        image.resizable().aspectRatio(contentMode: mode)
    } placeholder: {
        Color.clear
    }
}
