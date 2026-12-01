import Foundation

/// Time from process start to the first frame Rune presents, logged once.
@MainActor
enum LaunchClock {
    private(set) static var firstFrameMilliseconds: Double?

    private static func processStart() -> Date? {
        var info = kinfo_proc()
        var size = MemoryLayout<kinfo_proc>.stride
        var mib: [Int32] = [CTL_KERN, KERN_PROC, KERN_PROC_PID, getpid()]
        guard sysctl(&mib, u_int(mib.count), &info, &size, nil, 0) == 0 else { return nil }
        let start = info.kp_proc.p_un.__p_starttime
        return Date(timeIntervalSince1970: Double(start.tv_sec) + Double(start.tv_usec) / 1_000_000)
    }

    static func firstFrame() {
        guard firstFrameMilliseconds == nil, let start = processStart() else { return }
        let elapsed = Date().timeIntervalSince(start) * 1000
        firstFrameMilliseconds = elapsed
        let line = String(format: "Mobile: first frame presented %.0f ms after process start", elapsed)
        NSLog("%@", line)
        FileHandle.standardError.write(Data((line + "\n").utf8))
    }
}
