// A SwiftPM build-tool plugin. It runs the weft binary before the Swift compiler, so the
// generated views are always the ones the sources describe. Nothing from Weft is linked into the
// product: the plugin writes Swift, and Swift is all the product sees.
import Foundation
import PackagePlugin

@main
struct WeftPlugin: BuildToolPlugin {
    func createBuildCommands(context: PluginContext, target: Target) async throws -> [Command] {
        let root = try weftRoot(from: context.package.directoryURL)
        let binary = try weftBinary(context: context)
        // SwiftPM sandboxes a prebuild command's writes to the directory it owns, so the build is
        // told to write there and that directory is declared as the output.
        let output = context.pluginWorkDirectoryURL.appending(path: "Weft")
        // Which target writes Swift is the compiler's to say, not this plugin's to assume. A
        // package built where Weft cannot be run at plan time keeps the target Weft has always
        // written Swift for, which is what `weftInstall` then provides.
        let swiftTarget = describedSwiftTarget(binary: binary, root: root) ?? "ios"

        return [
            .prebuildCommand(
                displayName: "Weft: generating SwiftUI for \(target.name)",
                executable: binary,
                arguments: [
                    "--root", root.path(),
                    "build",
                    "--target", swiftTarget,
                    "--out", output.path(),
                ],
                outputFilesDirectory: output
            )
        ]
    }

    /// The target this build writes Swift for, read from the one build description.
    ///
    /// Asked of the compiler rather than guessed: a project that writes Swift for a target of its
    /// own — a package for another Apple platform, say — is described, and this reads it.
    private func describedSwiftTarget(binary: URL, root: URL) -> String? {
        let process = Process()
        process.executableURL = binary
        process.arguments = ["--root", root.path(), "project", "describe", "--json"]
        let pipe = Pipe()
        process.standardOutput = pipe
        process.standardError = FileHandle.nullDevice
        guard (try? process.run()) != nil else { return nil }
        let said = pipe.fileHandleForReading.readDataToEndOfFile()
        process.waitUntilExit()
        guard process.terminationStatus == 0,
              let parsed = try? JSONSerialization.jsonObject(with: said) as? [String: Any],
              let targets = parsed["targets"] as? [[String: Any]]
        else { return nil }
        return targets.first { $0["extension"] as? String == "swift" }?["id"] as? String
    }

    /// The directory holding weft.config, searching the package and every parent.
    private func weftRoot(from start: URL) throws -> URL {
        var directory = start
        while true {
            if FileManager.default.fileExists(atPath: directory.appending(path: "weft.config").path()) {
                return directory
            }
            let parent = directory.deletingLastPathComponent()
            if parent.path() == directory.path() {
                throw WeftError.noConfig(start.path())
            }
            directory = parent
        }
    }

    /// The binary to run: the WEFT variable, the project-local toolchain, then PATH.
    private func weftBinary(context: PluginContext) throws -> URL {
        if let named = ProcessInfo.processInfo.environment["WEFT"] {
            return URL(filePath: named)
        }
        let local = context.package.directoryURL
            .appending(path: ".local/weft/current/bin/weft")
        if FileManager.default.isExecutableFile(atPath: local.path()) {
            return local
        }
        return try context.tool(named: "weft").url
    }
}

enum WeftError: Error, CustomStringConvertible {
    case noConfig(String)

    var description: String {
        switch self {
        case .noConfig(let start):
            return """
                Weft: no weft.config in \(start) or any parent directory. \
                Run `weft init` at the root of your repository.
                """
        }
    }
}
