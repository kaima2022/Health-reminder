// Run a signed build on a macOS CI desktop using a fresh, isolated profile.
// Observe the real process from outside the app. No test hooks ship in the DMG.
import AppKit
import Foundation

let appURL = URL(fileURLWithPath: CommandLine.arguments[1], isDirectory: true)
let binary = appURL.appendingPathComponent("Contents/MacOS/health-reminder")
let files = FileManager.default
let home = files.temporaryDirectory.appendingPathComponent(UUID().uuidString, isDirectory: true)
let settings = home.appendingPathComponent("Library/Application Support/desk-reminder/settings.json")
try files.createDirectory(at: settings.deletingLastPathComponent(), withIntermediateDirectories: true)
defer { try? files.removeItem(at: home) }

struct Failure: Error, CustomStringConvertible {
    let description: String
    init(_ message: String) { description = message }
}

func windowSizes(_ pid: pid_t) -> [CGSize] {
    let windows = CGWindowListCopyWindowInfo([.optionOnScreenOnly, .excludeDesktopElements],
                                            kCGNullWindowID) as? [[String: Any]] ?? []
    return windows.compactMap { window -> CGSize? in
        guard window[kCGWindowOwnerPID as String] as? Int == Int(pid),
              let bounds = window[kCGWindowBounds as String] as? [String: Any],
              let width = bounds["Width"] as? CGFloat, let height = bounds["Height"] as? CGFloat,
              width >= 300, height >= 300 else { return nil }
        return CGSize(width: width, height: height)
    }
}

func check(hidden: Bool, silent: Bool, exerciseBreak: Bool) throws {
    var config: [String: Any] = [
        "silentAutoStart": true, "soundEnabled": false, "floatingWindowEnabled": false,
        "autoUnlock": true, "lockFadeInMs": 0, "lockFadeOutMs": 0, "idleThreshold": 3600,
        "tasks": [["id": "eye", "title": "Eye break", "desc": "Test", "icon": "eye",
                   "interval": 1, "enabled": true, "lockDuration": 8, "preNotificationSeconds": 0]]
    ]
    // Omit the key entirely to cover upgrades from previous versions.
    if hidden { config["hideDockIcon"] = true }
    try JSONSerialization.data(withJSONObject: config).write(to: settings, options: .atomic)
    let process = Process()
    process.executableURL = binary
    process.environment = ProcessInfo.processInfo.environment.merging(["HOME": home.path]) { _, new in new }
    process.arguments = silent ? ["--silent"] : []
    try process.run()
    defer {
        if process.isRunning { process.terminate() }
        process.waitUntilExit()
    }
    let pid = process.processIdentifier
    let start = Date()
    var last: String?
    let expected: NSApplication.ActivationPolicy = hidden ? .accessory : .regular
    var ready = false
    var sawBreak = false
    while Date().timeIntervalSince(start) < (exerciseBreak ? 100 : 18) {
        RunLoop.current.run(until: Date().addingTimeInterval(0.05))
        guard process.isRunning else { throw Failure("App exited unexpectedly") }
        guard let running = NSRunningApplication(processIdentifier: pid), running.isFinishedLaunching else { continue }
        let policy = running.activationPolicy
        let sizes = windowSizes(pid)
        let full = sizes.contains { $0.width > 700 }
        let elapsed = Date().timeIntervalSince(start)
        let state = "policy=\(policy.rawValue), visible=\(!sizes.isEmpty), fullScreen=\(full)"
        if last != state {
            print("hidden=\(hidden), silent=\(silent), t=\(Int(elapsed))s, \(state)")
            last = state
        }
        if hidden && elapsed < 45 && policy == .regular {
            throw Failure("Unexpected Dock icon before the first break")
        }
        if !ready && elapsed > 3 && policy == expected && sizes.isEmpty == silent {
            print("PASS startup hidden=\(hidden) silent=\(silent)")
            if !exerciseBreak { return }
            ready = true
        }
        if ready && policy == .regular && full && running.isActive { sawBreak = true }
        if sawBreak && policy == expected && sizes.isEmpty == silent && !full {
            print("PASS focused full-screen break and Dock restoration")
            return
        }
    }
    throw Failure("Timed out waiting for Dock state. Last observation \(last ?? "none")")
}

do {
    try check(hidden: false, silent: false, exerciseBreak: false)
    try check(hidden: true, silent: false, exerciseBreak: false)
    try check(hidden: true, silent: true, exerciseBreak: true)
} catch {
    print("Dock check failed: \(error)")
    exit(1)
}
