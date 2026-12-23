// The app's own types, which Weft never writes: the model, and the two brand components the
// adapter file names.
import SwiftUI

struct Conversation {
    let id: String
    let name: String
    let time: String
    let preview: String
    let avatarUrl: String

    static let weftPreview = Conversation(
        id: "1", name: "Ada", time: "09:14", preview: "See you then", avatarUrl: ""
    )
}

struct ChatAvatar: View {
    enum Size { case small, medium, large }
    let url: String
    let size: Size
    var body: some View { Color.gray.frame(width: 44, height: 44) }
}

struct UnreadDot: View {
    var body: some View { Circle().fill(WeftColor.unread).frame(width: 8, height: 8) }
}
