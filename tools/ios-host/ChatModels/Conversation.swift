// The app's own model, in the app's own module, which the project names in weft.config. The
// generated code imports it from there, the way a real application's would, and the check builds
// this as a real module so that import has to resolve.
import Foundation

public struct Conversation: Sendable {
    public let id: String
    public let name: String
    public let time: String
    public let preview: String
    public let avatarUrl: String

    public init(id: String, name: String, time: String, preview: String, avatarUrl: String) {
        self.id = id
        self.name = name
        self.time = time
        self.preview = preview
        self.avatarUrl = avatarUrl
    }

    public static let weftPreview = Conversation(
        id: "1", name: "Ada", time: "09:14", preview: "See you then", avatarUrl: ""
    )
}
