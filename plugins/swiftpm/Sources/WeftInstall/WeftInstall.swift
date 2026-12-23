import Foundation
import PackagePlugin

/// Installs the Weft binary the package pins, into a project-local prefix.
///
/// A prebuild plugin runs in a sandbox with no network, which is correct: a build should not
/// reach the internet on its own. So installing is a command a person runs, once, and Xcode asks
/// before it happens. The version and any digest come from weft.lock and nowhere else.
@main
struct WeftInstall: CommandPlugin {
    func performCommand(context: PluginContext, arguments: [String]) async throws {
        let root = try Self.findRoot(from: context.package.directoryURL)
        let installer = root.appending(path: "tools/weft-sync")
        let script: URL
        if FileManager.default.isReadableFile(atPath: installer.path()) {
            script = installer
        } else {
            // A package that consumes Weft has no checkout of it, so the installer the release
            // publishes is fetched into the plugin's own work directory first.
            script = try Self.fetchInstaller(context: context, root: root)
        }

        let process = Process()
        process.executableURL = URL(filePath: "/bin/sh")
        process.arguments = [script.path()] + arguments
        process.currentDirectoryURL = root
        try process.run()
        process.waitUntilExit()
        if process.terminationStatus != 0 {
            throw WeftInstallError.failed(Int(process.terminationStatus))
        }
    }

    /// The directory holding weft.config, searching `start` and every parent.
    static func findRoot(from start: URL) throws -> URL {
        var directory = start
        while true {
            if FileManager.default.fileExists(atPath: directory.appending(path: "weft.config").path()) {
                return directory
            }
            let parent = directory.deletingLastPathComponent()
            if parent.path() == directory.path() {
                throw WeftInstallError.noConfig(start.path())
            }
            directory = parent
        }
    }

    /// The installer published beside the binaries, saved where the plugin may write.
    static func fetchInstaller(context: PluginContext, root: URL) throws -> URL {
        let lock = try String(contentsOf: root.appending(path: "weft.lock"), encoding: .utf8)
        guard let version = Self.version(in: lock) else {
            throw WeftInstallError.noVersion
        }
        let base = ProcessInfo.processInfo.environment["WEFT_RELEASE_BASE"]
            ?? "https://github.com/avosa/weft/releases/download/v\(version)"
        let destination = context.pluginWorkDirectoryURL.appending(path: "weft-sync")

        if base.hasPrefix("file://") || base.hasPrefix("/") {
            let from = URL(filePath: base.replacingOccurrences(of: "file://", with: ""))
                .appending(path: "weft-sync")
            try? FileManager.default.removeItem(at: destination)
            try FileManager.default.copyItem(at: from, to: destination)
            return destination
        }

        let curl = Process()
        curl.executableURL = URL(filePath: "/usr/bin/curl")
        curl.arguments = ["--proto", "=https", "--tlsv1.2", "-fsSL", "\(base)/weft-sync", "-o", destination.path()]
        try curl.run()
        curl.waitUntilExit()
        guard curl.terminationStatus == 0 else {
            throw WeftInstallError.noInstaller(base)
        }
        return destination
    }

    /// The version weft.lock pins.
    static func version(in lock: String) -> String? {
        for line in lock.split(separator: "\n") {
            let trimmed = line.trimmingCharacters(in: .whitespaces)
            guard trimmed.hasPrefix("weft") else { continue }
            let parts = trimmed.split(separator: "\"")
            if parts.count >= 2 { return String(parts[1]) }
        }
        return nil
    }
}

enum WeftInstallError: Error, CustomStringConvertible {
    case noConfig(String)
    case noVersion
    case noInstaller(String)
    case failed(Int)

    var description: String {
        switch self {
        case .noConfig(let start):
            return """
                Weft: no weft.config in \(start) or any parent directory. \
                Run `weft init` at the root of your repository.
                """
        case .noVersion:
            return "Weft: weft.lock names no version. Run `weft upgrade --write`."
        case .noInstaller(let base):
            return "Weft: no installer published at \(base)."
        case .failed(let status):
            return "Weft: the installer exited with \(status)."
        }
    }
}
