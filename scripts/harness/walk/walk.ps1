# walk.ps1: one segment of the scripted walk on Windows. Starts a copy of the
# harness on its own data root (--data-root: no single instance, no tray, its
# own log) with --drive, runs the segment's steps against the real window and
# captures it.
#
# It reads only that process's own window (PrintWindow on the window of the
# process it started, by process id): never the screen, never another
# program, never the installed app. Pointer presses are posted to that one
# window as the system delivers them (WM_MOUSEMOVE, WM_LBUTTONDOWN,
# WM_LBUTTONUP), at the centre of the part the app itself reports in
# <Out>\drive\state.json; typed keys go through <Out>\drive\commands.jsonl
# (extensions/ui/hosts/desktop/src/live/drive.rs). Nothing is sent to any
# other window, and the system's pointer and keyboard are not touched.
#
# A segment is a JSON array of steps, run in order; each has one verb:
#   {"shot": "NAME"}                         one frame, NAME.png
#   {"burst": "NAME", "count": 20, "ms": 300} frames NAME-00.png ...
#   {"tap": "KEY"}                           press the part with that key (KEY* is
#                                            the first part whose key starts so); the
#                                            frame before and after are compared
#                                            and a press that changed nothing is
#                                            recorded as "effect=NONE" (NF-36)
#   {"wait": "KEY", "timeout": 15}           until the part is drawn
#   {"gone": "KEY", "timeout": 15}           until it is not
#   {"until": "busy", "is": false, "timeout": 120}  until a state field has a value
#   {"text": "..."}  {"key": "Enter"}        typed into the focused field
#   {"chord": "Mod+K"}                       a key with its modifiers (Mod is Ctrl
#                                            here, Command on macOS), to the window
#   {"if": "KEY", "timeout": 5, "then": [...], "else": [...]}
#                                            runs one list by whether the part is
#                                            drawn (within timeout, default now);
#                                            a destination the instance does not
#                                            admit is drawn as unavailable-ID
#   {"size": "800x700"}                      resize the window, in points
#   {"sleep": 1.5}
#   {"reveal": "KEY", "within": "KEY2"}     scrolls with the wheel over the part (or
#                                            over KEY2, the list it lies in) until the
#                                            part lies wholly inside the window (and
#                                            inside KEY2); fails when it never does
#   {"scroll": "KEY", "notches": 3}          wheel notches over the part (down when
#                                            positive)
#   {"drag": "KEY", "dx": -160, "dy": 0}     presses the part, moves by dx,dy points
#                                            and lets go (a divider)
#   {"open": "WHY", "steps": [...]}          a beat that waits on a decision not
#                                            yet made: its steps run, and when one
#                                            cannot be done the beat is noted open
#                                            ("open WHY: ...", no error.png) and
#                                            the segment goes on instead of failing
#   {"outside": "NAME"}                     a capture the segment's setup took
#                                            outside the app (a browser page)
#   {"not_offered": "FLOW"}                  a flow the app does not offer
#   {"beyond": "WHAT"}                       a beat out of the walk's reach (a
#                                            page outside the window); noted only
# Every tap reveals its part first and refuses to press a part whose
# rectangle is not wholly inside the window. KEY* picks, of the parts whose
# key starts so, the topmost one inside the window (else the topmost).
# A shot may carry "group" and "description": the proof's WALKTHROUGH.md
# reads them; the walk ignores them.
# A step that cannot be done (a part never drawn) fails the segment after a
# frame named error.png.
#
#   walk.ps1 -Exe harness.exe -DataRoot DIR -Out DIR -Script steps\10-home.json
#            [-Workspace DIR] [-Size 1200x800] [-Theme dark|light]
#            [-Renderer cpu|gpu|auto] [-Material mica|micaalt|acrylic|none] [-OnScreen]
#            [-ReduceTransparency] [-ReduceMotion] [-Display left]
# -Display left moves the copy, without activating it, to the top left of
# the leftmost monitor's work area once its window opens (before -OnScreen
# raises it), sized at that display's scale, so it runs uncovered there while
# the owner works on other displays.
# -ReduceTransparency starts the copy with RUNE_REDUCE_TRANSPARENCY=1, which
# Rune reads as the system's Reduce Transparency for that process alone.
# -UpdateFeed URL starts the copy with its updates on and pointed at that
# release feed (walk/fake-feed.py), for the update segment.
# -ReduceMotion starts the copy with HARNESS_REDUCE_MOTION=1, which the
# window reads once at start and holds over the system's Reduce Motion.
# -OnScreen raises the copy to the front and reads its frames from the
# screen region it covers: DWM materials (Mica, Acrylic) are drawn only for
# the foreground window and are not in what PrintWindow returns. Before
# every capture and press it checks that the copy is the foreground window,
# wholly on the desktop, the owner of the pixels in its rectangle, and that
# its element tree (drive\state.json) answers; it raises the copy once when
# not, and then refuses the capture: no PNG, the step fails "window not in
# front", and events.txt names the foreground window ("refused ...").
#   walk.ps1 -Exe harness.exe -DataRoot DIR -Login http://localhost:8080
#            signs in from DIR\pat.txt (removed afterwards), no window
param(
    [Parameter(Mandatory = $true)][string]$Exe,
    [Parameter(Mandatory = $true)][string]$DataRoot,
    [string]$Out = "",
    [string]$Script = "",
    [string]$Workspace = "",
    [string]$Size = "1200x800",
    [string]$Theme = "",
    [string]$Renderer = "",
    [string]$Material = "",
    [string]$Login = "",
    [switch]$OnScreen,
    [switch]$ReduceTransparency,
    [switch]$ReduceMotion,
    [string]$UpdateFeed = "",
    [string]$Display = ""
)
$ErrorActionPreference = "Stop"

if ($Login) {
    $pat = Join-Path $DataRoot "pat.txt"
    $info = New-Object System.Diagnostics.ProcessStartInfo
    $info.FileName = $Exe
    $info.Arguments = 'login --stdin --instance ' + $Login + ' --data-root "' + $DataRoot + '"'
    $info.UseShellExecute = $false
    $info.RedirectStandardInput = $true
    $info.RedirectStandardOutput = $true
    $info.RedirectStandardError = $true
    $info.CreateNoWindow = $true
    $p = [System.Diagnostics.Process]::Start($info)
    $p.StandardInput.Write((Get-Content -Raw $pat).Trim())
    $p.StandardInput.Close()
    $stdout = $p.StandardOutput.ReadToEnd()
    $stderr = $p.StandardError.ReadToEnd()
    $p.WaitForExit()
    Remove-Item $pat -Force
    $stdout | Out-File -Encoding utf8 (Join-Path $DataRoot "login.jsonl")
    if ($stderr) { $stderr | Out-File -Encoding utf8 (Join-Path $DataRoot "login.err") }
    "login exit $($p.ExitCode)"
    exit $p.ExitCode
}

Add-Type -AssemblyName System.Drawing
Add-Type @"
using System; using System.Runtime.InteropServices;
public class WalkWin {
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out RECT r);
  [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr h, IntPtr dc, uint f);
  [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
  [DllImport("user32.dll")] public static extern bool SetProcessDpiAwarenessContext(IntPtr c);
  [DllImport("user32.dll")] public static extern uint GetDpiForWindow(IntPtr h);
  [DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr h, IntPtr after, int x, int y, int w, int hgt, uint flags);
  [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
  [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr h, uint msg, IntPtr w, IntPtr l);
  public struct RECT { public int L, T, R, B; }
  static System.Threading.Timer beat;
  public static volatile bool Hold;
  // A pointer move at the window's corner every 120 ms: Rune counts a window the pointer
  // reaches as seen, so the parked copy keeps drawing live as a window in view does.
  public static void Beat(IntPtr h) {
    beat = new System.Threading.Timer(delegate { if (!Hold) { PostMessage(h, 0x0200, IntPtr.Zero, (IntPtr)((2 << 16) | 2)); } }, null, 0, 120);
  }
  public static void Rest() { if (beat != null) { beat.Dispose(); beat = null; } }
  [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
  [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr h, IntPtr pid);
  [DllImport("user32.dll")] static extern bool AttachThreadInput(uint a, uint b, bool attach);
  [DllImport("kernel32.dll")] static extern uint GetCurrentThreadId();
  [DllImport("user32.dll")] static extern bool BringWindowToTop(IntPtr h);
  [DllImport("user32.dll")] static extern bool ShowWindow(IntPtr h, int cmd);
  [DllImport("user32.dll")] public static extern bool IsIconic(IntPtr h);
  [DllImport("user32.dll")] static extern IntPtr WindowFromPoint(POINT p);
  [DllImport("user32.dll")] static extern IntPtr GetAncestor(IntPtr h, uint flags);
  [DllImport("user32.dll")] public static extern int GetSystemMetrics(int index);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetWindowText(IntPtr h, System.Text.StringBuilder s, int max);
  public struct POINT { public int X, Y; }
  public static string Title(IntPtr h) {
    if (h == IntPtr.Zero) { return "(none)"; }
    var s = new System.Text.StringBuilder(256);
    GetWindowText(h, s, 256);
    return s.Length > 0 ? s.ToString() : "(untitled " + h + ")";
  }
  // The top-level window that owns the pixel at x,y on the screen.
  public static IntPtr RootAt(int x, int y) {
    POINT p; p.X = x; p.Y = y;
    return GetAncestor(WindowFromPoint(p), 2);
  }
  // Asks for the foreground the way a program the user is in may hand it on:
  // this thread joins the foreground thread's input for the call.
  public static void Raise(IntPtr h) {
    uint mine = GetCurrentThreadId();
    uint front = GetWindowThreadProcessId(GetForegroundWindow(), IntPtr.Zero);
    bool joined = front != 0 && front != mine && AttachThreadInput(mine, front, true);
    if (IsIconic(h)) { ShowWindow(h, 9); }
    BringWindowToTop(h);
    SetForegroundWindow(h);
    if (joined) { AttachThreadInput(mine, front, false); }
  }
}
"@
# Why: a process aware of the system DPI alone is handed scaled rectangles for
# a window on a display of another scale; per-monitor awareness (-4) reads
# the real pixels on every display.
if (-not [WalkWin]::SetProcessDpiAwarenessContext([IntPtr](-4))) { [WalkWin]::SetProcessDPIAware() | Out-Null }
New-Item -ItemType Directory -Force $Out | Out-Null
$stdoutFile = Join-Path $Out "stdout.txt"
$stderrFile = Join-Path $Out "stderr.txt"
$eventsFile = Join-Path $Out "events.txt"
$drive = Join-Path $Out "drive"
Remove-Item $stdoutFile, $stderrFile, $eventsFile -ErrorAction SilentlyContinue
Remove-Item $drive -Recurse -Force -ErrorAction SilentlyContinue
$stateFile = Join-Path $drive "state.json"
$commandsFile = Join-Path $drive "commands.jsonl"

$list = @()
if ($Workspace) { $list += $Workspace }
$list += @("--data-root", $DataRoot, "--drive", $drive, "--size", $Size)
if ($Theme) { $list += @("--theme", $Theme) }
$env:HARNESS_LOG = "debug"
if ($Renderer) { $env:HARNESS_RENDERER = $Renderer } else { Remove-Item Env:HARNESS_RENDERER -ErrorAction SilentlyContinue }
if ($Material) { $env:HARNESS_MATERIAL = $Material } else { Remove-Item Env:HARNESS_MATERIAL -ErrorAction SilentlyContinue }
if ($ReduceTransparency) { $env:RUNE_REDUCE_TRANSPARENCY = "1" } else { Remove-Item Env:RUNE_REDUCE_TRANSPARENCY -ErrorAction SilentlyContinue }
if ($ReduceMotion) { $env:HARNESS_REDUCE_MOTION = "1" } else { Remove-Item Env:HARNESS_REDUCE_MOTION -ErrorAction SilentlyContinue }
if ($UpdateFeed) {
    $env:SYSTEMPROMPT_HARNESS_UPDATE = "1"
    $env:SYSTEMPROMPT_HARNESS_UPDATE_FEED = $UpdateFeed
} else {
    Remove-Item Env:SYSTEMPROMPT_HARNESS_UPDATE -ErrorAction SilentlyContinue
    Remove-Item Env:SYSTEMPROMPT_HARNESS_UPDATE_FEED -ErrorAction SilentlyContinue
}
$started = Get-Date
$p = Start-Process -FilePath $Exe -ArgumentList $list -RedirectStandardOutput $stdoutFile -RedirectStandardError $stderrFile -PassThru
function Note([string]$line) {
    $at = ((Get-Date) - $started).TotalSeconds.ToString("0.000")
    "$at $line" | Out-File -Encoding utf8 -Append $eventsFile
}
function Rect() {
    $r = New-Object WalkWin+RECT
    [WalkWin]::GetWindowRect($hwnd, [ref]$r) | Out-Null
    return $r
}
$hwnd = [IntPtr]::Zero
for ($i = 0; $i -lt 300; $i++) {
    Start-Sleep -Milliseconds 100
    if ($p.HasExited) { Note "exited before a window, code $($p.ExitCode)"; "FAIL no window (exit $($p.ExitCode))"; exit 1 }
    $p.Refresh()
    $hwnd = $p.MainWindowHandle
    if ($hwnd -ne [IntPtr]::Zero) { $r = Rect; if (($r.R - $r.L) -gt 300 -and (Test-Path $stateFile)) { break } }
}
if ($hwnd -eq [IntPtr]::Zero -or -not (Test-Path $stateFile)) { if (-not $p.HasExited) { $p.Kill() }; "FAIL no window and state within 30 s"; exit 1 }
$flags = 0x0004 -bor 0x0010   # SWP_NOZORDER, SWP_NOACTIVATE
# Why: the copy opens on the primary display; moved to a display of another
# scale it keeps its old physical size while the app lays out at the new one,
# so presses miss. It is sized again at the new scale once it has moved.
if ($Display -eq "left") {
    Add-Type -AssemblyName System.Windows.Forms
    $wa = ([System.Windows.Forms.Screen]::AllScreens | Sort-Object { $_.Bounds.X } | Select-Object -First 1).WorkingArea
    [WalkWin]::SetWindowPos($hwnd, [IntPtr]::Zero, $wa.X, $wa.Y, 0, 0, ($flags -bor 0x0001)) | Out-Null
    Start-Sleep -Milliseconds 400
    $at = [WalkWin]::GetDpiForWindow($hwnd) / 96.0
    $wh = $Size.Split("x")
    [WalkWin]::SetWindowPos($hwnd, [IntPtr]::Zero, 0, 0, [int]([double]$wh[0] * $at), [int]([double]$wh[1] * $at), ($flags -bor 0x0002)) | Out-Null
    Start-Sleep -Milliseconds 400
    Note "display left at $($wa.X),$($wa.Y) scale $at"
}
# Why: the copy goes to the bottom of the window order, under the owner's
# work (it opens without focus). Rune stops live drawing for a window other
# windows cover, and a window off the desktop is never presented, so it stays
# on the desktop and a pointer move at its corner keeps it counted as seen;
# PrintWindow reads its own surface whatever lies over it.
if (-not $OnScreen) {
    [WalkWin]::SetWindowPos($hwnd, [IntPtr]1, 0, 0, 0, 0, (0x0010 -bor 0x0001 -bor 0x0002)) | Out-Null
    [WalkWin]::Beat($hwnd)
} else {
    [WalkWin]::Raise($hwnd)
    Start-Sleep -Milliseconds 400
    Note "on screen, foreground=$([WalkWin]::GetForegroundWindow() -eq $hwnd) ($([WalkWin]::Title([WalkWin]::GetForegroundWindow())))"
}
$scale = [WalkWin]::GetDpiForWindow($hwnd) / 96.0
Note "window $hwnd pid $($p.Id) scale $scale"

function Frame() {
    $r = Rect
    $w = $r.R - $r.L; $h = $r.B - $r.T
    if ($w -le 0 -or $h -le 0) { return $null }
    $bmp = New-Object System.Drawing.Bitmap $w, $h
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    if ($OnScreen) {
        $g.CopyFromScreen($r.L, $r.T, 0, 0, (New-Object System.Drawing.Size $w, $h))
    } else {
        $dc = $g.GetHdc()
        [WalkWin]::PrintWindow($hwnd, $dc, 2) | Out-Null
        $g.ReleaseHdc($dc)
    }
    $g.Dispose()
    return $bmp
}
function Digest($bmp) {
    $ms = New-Object System.IO.MemoryStream
    $bmp.Save($ms, [System.Drawing.Imaging.ImageFormat]::Bmp)
    $md5 = [System.Security.Cryptography.MD5]::Create()
    $hash = [BitConverter]::ToString($md5.ComputeHash($ms.ToArray()))
    $ms.Dispose(); $md5.Dispose()
    return $hash
}
# Why: a frame read from the screen is whatever lies over the window's
# rectangle. Before each one the window must be the foreground window, wholly
# on the desktop, the owner of every sampled pixel in its rectangle, and its
# element tree must answer; otherwise it is raised once and checked again, and
# a second miss refuses the capture: no PNG is saved and the step fails.
function Covered() {
    $front = [WalkWin]::GetForegroundWindow()
    $script:foreground = [WalkWin]::Title($front)
    if ($p.HasExited) { return "the app exited" }
    if ($front -ne $hwnd) { return "another window is the foreground window" }
    if ([WalkWin]::IsIconic($hwnd)) { return "the window is minimised" }
    $r = Rect
    $vx = [WalkWin]::GetSystemMetrics(76); $vy = [WalkWin]::GetSystemMetrics(77)
    $vw = [WalkWin]::GetSystemMetrics(78); $vh = [WalkWin]::GetSystemMetrics(79)
    $slack = 16
    if ($r.L -lt ($vx - $slack) -or $r.T -lt ($vy - $slack) -or $r.R -gt ($vx + $vw + $slack) -or $r.B -gt ($vy + $vh + $slack)) {
        return "the window's rectangle $($r.L),$($r.T),$($r.R),$($r.B) is not on the desktop"
    }
    foreach ($fx in @(0.25, 0.5, 0.75)) {
        foreach ($fy in @(0.25, 0.5, 0.75)) {
            $x = [int]($r.L + ($r.R - $r.L) * $fx); $y = [int]($r.T + ($r.B - $r.T) * $fy)
            $owner = [WalkWin]::RootAt($x, $y)
            if ($owner -ne $hwnd) { return "the pixel at $x,$y belongs to '$([WalkWin]::Title($owner))'" }
        }
    }
    $p.Refresh()
    if (-not $p.Responding) { return "the window does not answer" }
    $s = State
    if ($null -eq $s -or $null -eq $s.rects -or $null -eq $s.rects.frame) { return "the app's element tree did not answer" }
    return ""
}
function InFront([string]$what) {
    if (-not $OnScreen) { return "" }
    $why = Covered
    if (-not $why) { return "" }
    Note "${what}: $why (foreground: $script:foreground); raising the window once"
    [WalkWin]::Raise($hwnd)
    Start-Sleep -Milliseconds 500
    $why = Covered
    if (-not $why) { return "" }
    Note "refused ${what}: window not in front, $why (foreground: $script:foreground)"
    $script:refused += 1
    return "window not in front for $what ($why; foreground: $script:foreground)"
}
function Shot([string]$name) {
    $refusal = InFront "shot $name"
    if ($refusal) { return $refusal }
    $bmp = Frame
    if ($null -eq $bmp) { Note "shot $name skipped: no size"; return "" }
    $bmp.Save((Join-Path $Out "$name.png"), [System.Drawing.Imaging.ImageFormat]::Png)
    $front = if ($OnScreen) { " foreground=$([WalkWin]::Title([WalkWin]::GetForegroundWindow()))" } else { "" }
    Note ("shot {0} {1}x{2}{3}" -f $name, $bmp.Width, $bmp.Height, $front)
    $bmp.Dispose()
    return ""
}
function State() {
    for ($k = 0; $k -lt 10; $k++) {
        try { return (Get-Content -Raw -Encoding UTF8 $stateFile | ConvertFrom-Json) } catch { Start-Sleep -Milliseconds 30 }
    }
    return $null
}
function Part([string]$key) {
    $s = State
    if ($null -eq $s) { return $null }
    # Why: a key ending in * names the first part whose key starts so (an
    # approval's buttons carry the call's id).
    if ($key.EndsWith("*")) {
        $stem = $key.TrimEnd("*")
        # Why: the state lists parts by key, not by place; a row a step
        # presses by stem is the topmost one in view, as a person would.
        $all = @($s.rects.PSObject.Properties | Where-Object { $_.Name.StartsWith($stem) })
        $seen = @($all | Where-Object { Inside $_.Value $null })
        $pool = if ($seen.Count -gt 0) { $seen } else { $all }
        $found = $pool | Sort-Object { [double]$_.Value[1] } | Select-Object -First 1
    } else {
        $found = $s.rects.PSObject.Properties | Where-Object { $_.Name -eq $key } | Select-Object -First 1
    }
    if ($found) { return $found.Value } else { return $null }
}
function Await([scriptblock]$test, [double]$timeout) {
    $deadline = (Get-Date).AddSeconds($timeout)
    while ((Get-Date) -lt $deadline) {
        if ($p.HasExited) { return $false }
        if (& $test) { return $true }
        Start-Sleep -Milliseconds 80
    }
    return $false
}
function Post([uint32]$msg, [int]$wparam, [int]$x, [int]$y) {
    $l = ($y -shl 16) -bor ($x -band 0xFFFF)
    [WalkWin]::PostMessage($hwnd, $msg, [IntPtr]$wparam, [IntPtr]$l) | Out-Null
}
# The window's size in points.
function Points() {
    $r = Rect
    return @((($r.R - $r.L) / $scale), (($r.B - $r.T) / $scale))
}
# Whether a part's rectangle (points) lies wholly inside the window and, when
# given, inside the rectangle of the list it lies in.
function Inside($rect, $within) {
    if ($null -eq $rect) { return $false }
    $wh = Points
    $top = 0.0; $bottom = [double]$wh[1]
    if ($null -ne $within) { $top = [Math]::Max($top, [double]$within[1]); $bottom = [Math]::Min($bottom, [double]$within[1] + [double]$within[3]) }
    $slack = 1.0
    # Why: a part taller than the view (a whole list) is in view when its
    # top is; a press goes to the middle of what shows.
    if ([double]$rect[3] -gt ($bottom - $top)) {
        return ([double]$rect[0] -ge -$slack) -and ([double]$rect[1] -ge $top - $slack) -and ([double]$rect[1] -le $bottom - 24)
    }
    return ([double]$rect[0] -ge -$slack) -and ([double]$rect[0] + [double]$rect[2] -le [double]$wh[0] + $slack) -and ([double]$rect[1] -ge $top - $slack) -and ([double]$rect[1] + [double]$rect[3] -le $bottom + $slack)
}
function Wheel([double]$px, [double]$py, [int]$notches) {
    $r = Rect
    $x = [int]($px * $scale); $y = [int]($py * $scale)
    [WalkWin]::Hold = $true
    Start-Sleep -Milliseconds 130
    Post 0x0200 0 $x $y
    Start-Sleep -Milliseconds 60
    $delta = if ($notches -gt 0) { -120 } else { 120 }
    for ($k = 0; $k -lt [Math]::Abs($notches); $k++) {
        # Why: WM_MOUSEWHEEL carries the delta in the high word of wParam and
        # the pointer in screen coordinates.
        Post 0x020A ($delta * 65536) ($r.L + $x) ($r.T + $y)
        Start-Sleep -Milliseconds 60
    }
    [WalkWin]::Hold = $false
}
# Scrolls the list a part lies in until the part is wholly in view.
function Reveal([string]$key, [string]$withinKey) {
    if (-not (Await { $null -ne (Part $key) } 10)) { return "no part $key is drawn" }
    $within = $null
    if ($withinKey) {
        $within = Part $withinKey
        if ($null -eq $within) { return "no part $withinKey is drawn to scroll in" }
    }
    $last = $null
    for ($k = 0; $k -lt 60; $k++) {
        $rect = Part $key
        if ($null -eq $rect) { return "part $key went away while it was scrolled to" }
        if ($withinKey) { $within = Part $withinKey }
        if (Inside $rect $within) {
            if ($k -gt 0) { Note ("reveal {0} after {1} notch(es), at {2},{3}" -f $key, $k, $rect[0], $rect[1]) }
            return ""
        }
        $wh = Points
        $bottom = if ($null -ne $within) { [double]$within[1] + [double]$within[3] } else { [double]$wh[1] }
        $top = if ($null -ne $within) { [double]$within[1] } else { 0.0 }
        $down = ([double]$rect[1] + [double]$rect[3]) -gt $bottom
        $px = if ($null -ne $within) { [double]$within[0] + [double]$within[2] / 2 } else { [Math]::Min([Math]::Max([double]$rect[0] + [double]$rect[2] / 2, 4.0), [double]$wh[0] - 4.0) }
        $py = ($top + $bottom) / 2
        # Why: a list under focus scrolls with the focus as surely as with the
        # wheel; once a notch leaves the part where it was, the step walks the
        # focus a row at a time instead (the Drive's tree takes Down and Up).
        if ($k -ge 2 -and $null -ne $last -and [double]$last[1] -eq [double]$rect[1]) {
            Command @{ key = $(if ($down) { "Down" } else { "Up" }) }
        } else {
            Wheel $px $py $(if ($down) { 1 } else { -1 })
        }
        $last = $rect
        Start-Sleep -Milliseconds 150
    }
    $rect = Part $key
    return ("part {0} is still outside the window at {1},{2} {3}x{4} after 60 wheel notches or focus steps" -f $key, $rect[0], $rect[1], $rect[2], $rect[3])
}
function Drag([string]$key, [double]$dx, [double]$dy) {
    if (-not (Await { $null -ne (Part $key) } 10)) { return "no part $key is drawn" }
    $refusal = InFront "drag $key"
    if ($refusal) { return $refusal }
    $rect = Part $key
    if (-not (Inside $rect $null)) { return "part $key is outside the window" }
    $x = [int](($rect[0] + $rect[2] / 2) * $scale); $y = [int](($rect[1] + $rect[3] / 2) * $scale)
    [WalkWin]::Hold = $true
    Start-Sleep -Milliseconds 130
    Post 0x0200 0 $x $y
    Start-Sleep -Milliseconds 60
    Post 0x0201 1 $x $y
    Start-Sleep -Milliseconds 80
    $steps = 12
    for ($k = 1; $k -le $steps; $k++) {
        $mx = [int]($x + $dx * $scale * $k / $steps); $my = [int]($y + $dy * $scale * $k / $steps)
        Post 0x0200 1 $mx $my
        Start-Sleep -Milliseconds 40
    }
    Post 0x0202 0 ([int]($x + $dx * $scale)) ([int]($y + $dy * $scale))
    Start-Sleep -Milliseconds 60
    [WalkWin]::Hold = $false
    $after = Part $key
    Note ("drag {0} by {1},{2}: from {3},{4} to {5},{6}" -f $key, $dx, $dy, $rect[0], $rect[1], $after[0], $after[1])
    return ""
}
function Tap([string]$key) {
    if (-not (Await { $null -ne (Part $key) } 10)) { return "no part $key is drawn" }
    $hidden = Reveal $key ""
    if ($hidden) { return $hidden }
    Start-Sleep -Milliseconds 150
    $refusal = InFront "tap $key"
    if ($refusal) { return $refusal }
    $rect = Part $key
    # Why: a press outside the window lands on nothing, or on whatever the
    # system clips it to; the step fails instead of pressing blind.
    if (-not (Inside $rect $null)) { return ("part {0} is outside the window at {1},{2} {3}x{4}" -f $key, $rect[0], $rect[1], $rect[2], $rect[3]) }
    $wh = Points
    $low = [Math]::Min([double]$rect[1] + [double]$rect[3], [double]$wh[1])
    $x = [int](($rect[0] + $rect[2] / 2) * $scale); $y = [int]((([double]$rect[1] + $low) / 2) * $scale)
    $before = Frame; $was = Digest $before; $before.Dispose()
    # Why: the corner move rests while a press is down, so the pointer does
    # not leave the part between its down and its up.
    [WalkWin]::Hold = $true
    Start-Sleep -Milliseconds 130
    Post 0x0200 0 $x $y
    Start-Sleep -Milliseconds 60
    Post 0x0201 1 $x $y
    Start-Sleep -Milliseconds 80
    Post 0x0202 0 $x $y
    Start-Sleep -Milliseconds 60
    [WalkWin]::Hold = $false
    # Why: a press that works changes the window within a second; one that
    # leaves it as it was is the stall the walk looks for (NF-36).
    $effect = "NONE"
    for ($k = 0; $k -lt 10 -and $effect -eq "NONE"; $k++) {
        Start-Sleep -Milliseconds 100
        $after = Frame; if ((Digest $after) -ne $was) { $effect = "after $((($k + 1) * 100)) ms" }; $after.Dispose()
    }
    Note ("tap {0} at {1},{2} effect={3}" -f $key, $x, $y, $effect)
    # Why: a press inside an open beat that changes nothing is the decision
    # it waits on, not a stall.
    if ($effect -eq "NONE" -and $script:soft -eq 0) { $script:stalls += 1 }
    return ""
}
function Command($object) {
    $line = ($object | ConvertTo-Json -Compress)
    [System.IO.File]::AppendAllText($commandsFile, $line + [string][char]10, (New-Object System.Text.UTF8Encoding $false))
}
function Limit($step, [double]$default) { if ($step.PSObject.Properties.Name -contains "timeout") { return [double]$step.timeout } else { return $default } }

function Drawn([string]$key, [double]$timeout) {
    if ($timeout -le 0) { return ($null -ne (Part $key)) }
    return (Await { $null -ne (Part $key) } $timeout)
}
# Why: a step list runs in order and stops at the first step that cannot be
# done; "if" runs one of two lists by whether a part is drawn, so a segment
# passes over a destination the instance does not admit instead of failing.
function Run($list) {
    foreach ($step in $list) {
        $script:n += 1
        $n = $script:n
        if ($p.HasExited) { return "FAIL the app exited at step $n, code $($p.ExitCode)" }
        $verbs = $step.PSObject.Properties.Name
        $problem = ""
        if ($verbs -contains "shot") { Start-Sleep -Milliseconds 350; $problem = Shot $step.shot }
        elseif ($verbs -contains "burst") {
            for ($k = 0; $k -lt [int]$step.count -and -not $problem; $k++) { $problem = Shot ("{0}-{1:00}" -f $step.burst, $k); Start-Sleep -Milliseconds ([int]$step.ms) }
        }
        elseif ($verbs -contains "open") {
            # Why: a beat that waits on an owner's decision runs, and a step
            # in it that cannot be done leaves it open, not the segment failed.
            $script:soft += 1
            $inner = Run $step.steps
            $script:soft -= 1
            if ($inner) {
                if ($p.HasExited) { return $inner }
                $script:openBeats += 1
                Note "open $($step.open): $inner"
            } else {
                Note "open $($step.open): done"
            }
        }
        elseif ($verbs -contains "beyond") { Note "beyond $($step.beyond): out of the walk's reach" }
        elseif ($verbs -contains "outside") { Note "outside $($step.outside): captured outside the app by the segment's setup" }
        elseif ($verbs -contains "not_offered") { Note "not offered: $($step.not_offered)" }
        elseif ($verbs -contains "if") {
            $key = $step.if
            $branch = if (Drawn $key (Limit $step 0)) { "then" } else { "else" }
            Note "if ${key}: $branch"
            if ($verbs -contains $branch) {
                $inner = Run $step.$branch
                if ($inner) { return $inner }
            }
        }
        elseif ($verbs -contains "tap") { $problem = Tap $step.tap }
        elseif ($verbs -contains "wait") {
            $key = $step.wait
            if (-not (Drawn $key (Limit $step 15))) { $problem = "part $key was not drawn in time" } else { Note "wait $key" }
        }
        elseif ($verbs -contains "gone") {
            $key = $step.gone
            if (-not (Await { $null -eq (Part $key) } (Limit $step 15))) { $problem = "part $key was still drawn" } else { Note "gone $key" }
        }
        elseif ($verbs -contains "until") {
            $field = $step.until; $want = $step.is
            if (-not (Await { $s = State; ($null -ne $s) -and ($s.$field -eq $want) } (Limit $step 120))) { $problem = "state $field did not become $want" } else { Note "until $field is $want" }
        }
        elseif ($verbs -contains "text") { Command @{ text = $step.text }; Note "text ($($step.text.Length) characters)" }
        elseif ($verbs -contains "key") { Command @{ key = $step.key }; Note "key $($step.key)" }
        elseif ($verbs -contains "chord") { Command @{ chord = $step.chord }; Note "chord $($step.chord)" }
        elseif ($verbs -contains "size") {
            $wh = $step.size.Split("x")
            [WalkWin]::SetWindowPos($hwnd, [IntPtr]::Zero, 0, 0, [int]([double]$wh[0] * $scale), [int]([double]$wh[1] * $scale), ($flags -bor 0x0002)) | Out-Null
            Note "size $($step.size)"
        }
        elseif ($verbs -contains "reveal") {
            $within = if ($verbs -contains "within") { [string]$step.within } else { "" }
            $problem = Reveal $step.reveal $within
            if (-not $problem) { Note "reveal $($step.reveal)" }
        }
        elseif ($verbs -contains "scroll") {
            $rect = Part $step.scroll
            if ($null -eq $rect) { $problem = "no part $($step.scroll) is drawn to scroll" }
            else { Wheel ([double]$rect[0] + [double]$rect[2] / 2) ([double]$rect[1] + [double]$rect[3] / 2) ([int]$step.notches); Note "scroll $($step.scroll) $($step.notches)" }
        }
        elseif ($verbs -contains "drag") {
            $dx = if ($verbs -contains "dx") { [double]$step.dx } else { 0.0 }
            $dy = if ($verbs -contains "dy") { [double]$step.dy } else { 0.0 }
            $problem = Drag $step.drag $dx $dy
        }
        elseif ($verbs -contains "sleep") { Start-Sleep -Milliseconds ([int]([double]$step.sleep * 1000)) }
        else { $problem = "step $n has no known verb" }
        if ($problem) {
            Note "step $n failed: $problem"
            if ($script:soft -eq 0) { Shot "error" | Out-Null }
            return "FAIL step $n, $problem"
        }
    }
    return ""
}

$stalls = 0
$refused = 0
$soft = 0
$openBeats = 0
$foreground = ""
$n = 0
$result = "PASS"
$code = 0
if (-not $Script) {
    Start-Sleep -Seconds 4
    $refusal = Shot "window"
    if ($refusal) { $result = "FAIL $refusal"; $code = 1 }
} else {
    $steps = Get-Content -Raw -Encoding UTF8 $Script | ConvertFrom-Json
    $outcome = Run $steps
    if ($outcome) { $result = $outcome; $code = 1 }
}
[WalkWin]::Rest()
if (-not $p.HasExited) {
    $p.CloseMainWindow() | Out-Null
    if (-not $p.WaitForExit(6000)) { $p.Kill(); Note "killed after close" }
}
if ($stalls -gt 0) { $result = "$result; $stalls press(es) with no effect" }
if ($openBeats -gt 0) { $result = "$result; $openBeats beat(s) open on a decision" }
if ($refused -gt 0) { $result = "$result; $refused capture(s) refused: window not in front" }
Note $result
$result
exit $code
