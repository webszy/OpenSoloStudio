import AppKit
import ApplicationServices

func visibleWindow(_ pid: Int32) -> [String: Any]? {
    let windows = CGWindowListCopyWindowInfo(.optionAll, kCGNullWindowID) as? [[String: Any]] ?? []
    return windows.first {
        ($0[kCGWindowOwnerPID as String] as? Int32) == pid &&
        ($0[kCGWindowLayer as String] as? Int) == 0 &&
        ($0[kCGWindowIsOnscreen as String] as? Bool) == true &&
        (($0[kCGWindowBounds as String] as? [String: Double])?["Width"] ?? 0) >= 840
    }
}

func wait(_ seconds: Double, _ condition: () -> Bool) -> Bool {
    let deadline = ProcessInfo.processInfo.systemUptime + seconds
    while !condition() && ProcessInfo.processInfo.systemUptime < deadline {
        Thread.sleep(forTimeInterval: 0.02)
    }
    return condition()
}

let args = Array(CommandLine.arguments.dropFirst())
if args.first == "capture", args.count == 3, let pid = Int32(args[1]),
   let id = visibleWindow(pid)?[kCGWindowNumber as String] {
    guard CGPreflightScreenCaptureAccess() else {
        print("Screen capture permission unavailable"); exit(2)
    }
    let capture = Process()
    capture.executableURL = URL(fileURLWithPath: "/usr/sbin/screencapture")
    capture.arguments = ["-x", "-o", "-l", "\(id)", args[2]]
    try capture.run()
    capture.waitUntilExit()
    exit(capture.terminationStatus)
}
guard args.count == 1 else { exit(64) }
let application = Process()
application.executableURL = URL(fileURLWithPath: args[0])
try application.run()
let pid = application.processIdentifier
guard wait(10, { visibleWindow(pid) != nil }), let window = visibleWindow(pid) else {
    if application.isRunning { application.terminate() }
    exit(1)
}
let bounds = window[kCGWindowBounds as String] as! [String: Double]
print("window \(Int(bounds["Width"]!))x\(Int(bounds["Height"]!)) pt; AX trusted=\(AXIsProcessTrusted())")
_ = NSRunningApplication(processIdentifier: pid)?.terminate()
guard wait(5, { !application.isRunning }) else { application.terminate(); exit(1) }
exit(application.terminationStatus)
