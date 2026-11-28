// window.swift: prints "<window id> <x> <y> <width> <height>" for the largest on-screen, normal-layer window of
// one process, read from CoreGraphics' window list. Unlike System Events it needs no Accessibility grant; the
// capture itself needs Screen Recording. tour.sh compiles it once per run.
//
// Usage: window <pid>    exits 1 when the process has no such window.
import CoreGraphics
import Foundation

guard CommandLine.arguments.count == 2, let pid = Int(CommandLine.arguments[1]) else {
    FileHandle.standardError.write("usage: window <pid>\n".data(using: .utf8)!)
    exit(2)
}
let options: CGWindowListOption = [.optionOnScreenOnly, .excludeDesktopElements]
let windows = (CGWindowListCopyWindowInfo(options, kCGNullWindowID) as? [[String: Any]]) ?? []
var best: (id: Int, x: Int, y: Int, w: Int, h: Int)?
for window in windows {
    guard (window[kCGWindowOwnerPID as String] as? Int) == pid,
          (window[kCGWindowLayer as String] as? Int) == 0,
          let id = window[kCGWindowNumber as String] as? Int,
          let bounds = window[kCGWindowBounds as String] as? [String: Double]
    else { continue }
    let w = Int(bounds["Width"] ?? 0), h = Int(bounds["Height"] ?? 0)
    if w * h > (best.map { $0.w * $0.h } ?? 0) {
        best = (id, Int(bounds["X"] ?? 0), Int(bounds["Y"] ?? 0), w, h)
    }
}
guard let found = best else { exit(1) }
print("\(found.id) \(found.x) \(found.y) \(found.w) \(found.h)")
