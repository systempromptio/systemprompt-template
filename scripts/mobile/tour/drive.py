#!/usr/bin/env python3
"""The device half of the phone tour, run by ../android-screenshots.sh.

  drive.py --adb ADB --app-id ID --origin URL --out DIR --commit SHA [--parts NAME,...]

Each part (scripts/mobile/tour/<part>.json) names a phone script under
extensions/mobile/shared/scripts/ (or extensions/mobile/shared/phone-script.json)
that the scripted instance serves, the states it captures and the states it
cannot reach, with why. A state with its own "script" is run against that
script instead (an empty instance, a delayed sync). A captured state is:

  {"screen": S, "state": T, "scenario": N, "replaces": [...], "script": F,
   "sign_in": "pairing" | "none", "launch": {EXTRA: VALUE},
   "steps": [STEP, ...], "expect": [NODE, ...], "absent": [NODE, ...]}

A NODE is {"label": L} with an optional "match" and "last": a node of the
window's accessibility tree whose content description or text is L ("match":
"exact", the default), is L or L followed by ", " and more ("counted": the
drawer's toggle and its entries add a count that way), or holds L anywhere
("contains": a row's label joins its title with its facts and times). "last"
takes the last such node in the dump rather than the first (sign-in's page
and its button are both "Sign in"). Rune draws the app; its elements reach
the platform as accessibility nodes with a class, a label and bounds, and
nothing else, so the tour finds everything by label, never by a test tag or a
resource id. The labels are the ones extensions/ui/crates/ui-phone draws.

Steps: {"open": SCREEN} taps the navigation control (the registry's drawer
row) and then the drawer entry of the route that draws SCREEN; {"drawer":
true} only opens the drawer; {"tap": L or NODE}; {"type": TEXT} into the
focused field, where {origin} is the scripted instance and {code} the next
unused pairing code of the part's script; {"back": true}; {"wait": L or
NODE}; {"font_scale": "2.0"} and {"cutout": true} (the tall display cutout
overlay), both put back after the state; {"stop_instance": true}.

The emulator draws in software, so a frame takes 1.5 to 3 seconds: the
driver switches the system animations off for the run (animator, transition
and window scales 0, put back afterwards) and refuses to run when they do
not read back as 0, and it waits SETTLE_SECONDS after every action (a launch,
a tap, typing, back, a theme, a font scale or a cutout change) before it
reads the window again or captures it.

Signing in ("sign_in": "pairing", the default) is a cold start with the debug
build's launch arguments: debug.instance (the scripted instance),
debug.pairing_code (the next unused code of the part's script) and
debug.trust_first_key=true; the shell is up when the drawer control is on the
screen. "sign_in": "none" starts the app signed out with only the state's
"launch" arguments, for the sign-in states.

A state whose screen no route of the phone shell draws (its feature is
absent; see parity.py) is listed unreached with that reason. Every capture is
OUT/<screen>--<state>--<theme>.png; OUT/manifest.json lists the captures, the
unreached states and the failures. A failed expectation keeps the window's
dump beside the capture and fails the run after every part has run.

python3 alone, on macOS and Linux.
"""
import json
import os
import struct
import subprocess
import sys
import time
import xml.etree.ElementTree as ET
import zlib

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.normpath(os.path.join(HERE, "..", "..", ".."))
SHARED = os.path.join(REPO, "extensions", "mobile", "shared")
SCRIPTS = os.path.join(SHARED, "scripts")
INSTANCE = os.path.join(HERE, "..", "scripted-instance.sh")
# Why: the screens and the registry are read the way the parity gate reads
# them, from its own module beside this directory.
sys.path.insert(0, os.path.dirname(HERE))
import parity

WAIT_SECONDS = 60
# Why: the software-rendered emulator takes 1.5 to 3 seconds a frame, and a
# change of screen takes a few frames; 6 seconds is the least that has held.
SETTLE_SECONDS = 6
ANIMATION_SCALES = ("animator_duration_scale", "transition_animation_scale", "window_animation_scale")
CUTOUT = "com.android.internal.display.cutout.emulation.tall"
PARTS = ("signin", "shell", "approvals", "chat", "runs", "schedules", "inbox", "documents", "preferences")


class Failed(Exception):
    pass


def matches(node, found):
    label, how = node["label"], node.get("match", "exact")
    for said in (found.get("content-desc"), found.get("text")):
        if not said:
            continue
        if said == label:
            return True
        if how == "counted" and said.startswith(label + ", "):
            return True
        if how == "contains" and label in said:
            return True
    return False


def as_node(value):
    return value if isinstance(value, dict) else {"label": value}


class Device:
    def __init__(self, adb, app_id):
        self.adb, self.app_id, self.component = adb, app_id, None
        self.window = ""
        self.scales = {}

    def run(self, *args, check=True):
        done = subprocess.run([self.adb, *args], stdout=subprocess.PIPE, stderr=subprocess.PIPE)
        if check and done.returncode != 0:
            raise Failed("adb %s: %s" % (" ".join(args), done.stderr.decode(errors="replace").strip()))
        return done.stdout

    def shell(self, *args, check=True):
        return self.run("shell", *args, check=check).decode(errors="replace").replace("\r", "")

    def settle(self):
        time.sleep(SETTLE_SECONDS)

    def still(self):
        """Switches the system animations off, or fails: a capture mid-animation is no state."""
        for name in ANIMATION_SCALES:
            self.scales[name] = self.shell("settings", "get", "global", name).strip()
            self.shell("settings", "put", "global", name, "0")
            now = self.shell("settings", "get", "global", name).strip()
            if now not in ("0", "0.0"):
                raise Failed("%s reads %r after it was set to 0" % (name, now))

    def unstill(self):
        for name, value in self.scales.items():
            if value in ("", "null"):
                self.shell("settings", "delete", "global", name, check=False)
            else:
                self.shell("settings", "put", "global", name, value, check=False)

    def launcher(self):
        if self.component is None:
            out = self.shell("cmd", "package", "resolve-activity", "--brief",
                             "-c", "android.intent.category.LAUNCHER", self.app_id).strip().splitlines()
            if not out or "/" not in out[-1]:
                raise Failed("%s has no launcher activity: is it installed?" % self.app_id)
            self.component = out[-1].strip()
        return self.component

    def launch(self, extras):
        self.shell("am", "force-stop", self.app_id)
        args = ["am", "start", "-W", "-n", self.launcher()]
        for key, value in extras.items():
            args += ["--es", key, str(value)]
        self.shell(*args)
        self.settle()

    def fresh(self):
        self.shell("am", "force-stop", self.app_id)
        self.shell("pm", "clear", self.app_id)

    def dump(self):
        # Why: under load a dump can come back without a hierarchy (the window
        # was not idle in time); such a dump says nothing, so it is taken again.
        for _ in range(3):
            raw = self.run("exec-out", "uiautomator", "dump", "/dev/tty", check=False).decode("utf-8", "replace")
            start, end = raw.find("<hierarchy"), raw.rfind("</hierarchy>")
            if start >= 0 and end >= 0:
                self.window = raw[start:end + len("</hierarchy>")]
                return ET.fromstring(self.window)
            time.sleep(1)
        raise Failed("uiautomator returned no window")

    def find(self, node):
        hits = [found for found in self.dump().iter("node")
                if matches(node, found) and ("class" not in node or found.get("class") == node["class"])]
        if not hits:
            return None
        left, top, right, bottom = parse_bounds(hits[-1 if node.get("last") else 0].get("bounds", ""))
        return (left + right) // 2, (top + bottom) // 2

    def wait(self, node, seconds=WAIT_SECONDS):
        deadline = time.time() + seconds
        while time.time() < deadline:
            at = self.find(node)
            if at is not None:
                return at
            time.sleep(1)
        raise Failed("%r did not appear in %d seconds" % (node["label"], seconds))

    def tap(self, node):
        for _ in range(10):
            at = self.find(node)
            if at is not None:
                self.shell("input", "tap", str(at[0]), str(at[1]))
                self.settle()
                return
            self.shell("input", "swipe", "540", "1500", "540", "800", "400")
            self.settle()
        raise Failed("no %r to tap, even after scrolling" % node["label"])

    def act(self, *args):
        self.shell(*args)
        self.settle()


def device_quoted(text):
    """One word for the device's shell, which adb hands the joined arguments to:
    a cron's "*" or a "&" in typed text stays as typed."""
    return "'" + text.replace("'", "'\\''") + "'"


def parse_bounds(text):
    numbers = [int(n) for n in text.replace("][", ",").strip("[]").split(",") if n.strip().lstrip("-").isdigit()]
    return tuple(numbers) if len(numbers) == 4 else (0, 0, 0, 0)


def blank(path):
    data = open(path, "rb").read()
    if data[:8] != b"\x89PNG\r\n\x1a\n":
        return True
    position, width, height, packed = 8, 0, 0, b""
    while position < len(data):
        length, kind = struct.unpack(">I4s", data[position:position + 8])
        body = data[position + 8:position + 8 + length]
        if kind == b"IHDR":
            width, height = struct.unpack(">II", body[:8])
        elif kind == b"IDAT":
            packed += body
        position += 12 + length
    pixels = zlib.decompress(packed) if packed else b""
    stride = len(pixels) // height if height else 0
    # Why: an empty frame still has one odd row (the status bar line), so a
    # drawn screen is one with many distinct rows.
    return not width or len({pixels[r * stride:(r + 1) * stride] for r in range(height)}) <= 8


class Tour:
    def __init__(self, device, origin, out, commit):
        self.device, self.origin, self.out, self.commit = device, origin, out, commit
        self.captures, self.unreached, self.failures = [], [], []
        findings = []
        self.screens, _ = parity.load_screens(parity.REPO)
        self.registry = parity.load_registry(parity.REPO, findings) or {}
        if findings:
            raise Failed("; ".join(findings))
        self.codes = []

    def opener(self):
        return {"label": self.registry["drawer"]["label"], "match": "counted"}

    def route(self, screen):
        for route, value in self.registry.items():
            if route != "drawer" and screen in value["screens"]:
                return value
        return None

    def destination(self, screen):
        value = self.route(screen)
        if value is None or value["label"] == parity.NO_ENTRY:
            return None
        return value["label"]

    def instance(self, script):
        path = os.path.join(SCRIPTS, script) if os.path.exists(os.path.join(SCRIPTS, script)) else os.path.join(SHARED, script)
        env = dict(os.environ, MOBILE_PHONE_SCRIPT=path, MOBILE_INSTANCE_ORIGIN=self.origin)
        subprocess.run(["bash", INSTANCE, "stop"], env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        subprocess.run(["bash", INSTANCE, "start"], env=env, check=True, stdout=subprocess.DEVNULL)
        port = self.origin.rsplit(":", 1)[-1]
        self.device.run("reverse", "tcp:" + port, "tcp:" + port)
        with open(path, encoding="utf-8") as handle:
            self.codes = list(json.load(handle).get("pairing_codes", []))

    def code(self):
        if not self.codes:
            raise Failed("the part's script has no pairing code left")
        return self.codes.pop(0)

    def sign_in(self, state):
        launch = dict(state.get("launch", {}))
        self.device.fresh()
        if state.get("sign_in", "pairing") == "pairing":
            launch.update({"debug.instance": self.origin, "debug.pairing_code": self.code(),
                           "debug.trust_first_key": "true"})
            self.device.launch(launch)
            self.device.wait(self.opener())
            self.device.settle()
        else:
            self.device.launch(launch)

    def step(self, step):
        device = self.device
        if "open" in step:
            label = self.destination(step["open"])
            if label is None:
                raise Failed("no drawer entry opens " + step["open"])
            device.tap(self.opener())
            device.tap({"label": label, "match": "counted"})
        elif "drawer" in step:
            device.tap(self.opener())
        elif "tap" in step:
            device.tap(as_node(step["tap"]))
        elif "type" in step:
            text = step["type"].replace("{origin}", self.origin)
            if "{code}" in text:
                text = text.replace("{code}", self.code())
            device.act("input", "text", device_quoted(text.replace(" ", "%s")))
        elif "back" in step:
            device.act("input", "keyevent", "KEYCODE_BACK")
        elif "wait" in step:
            device.wait(as_node(step["wait"]))
        elif "font_scale" in step:
            device.act("settings", "put", "system", "font_scale", str(step["font_scale"]))
        elif "cutout" in step:
            device.act("cmd", "overlay", "enable", CUTOUT)
        elif "stop_instance" in step:
            subprocess.run(["bash", INSTANCE, "stop"], stdout=subprocess.DEVNULL)
            device.settle()
        else:
            raise Failed("not a step: %r" % step)

    def state(self, state, theme, script):
        name = "%s--%s--%s" % (state["screen"], state["state"], theme)
        font = self.device.shell("settings", "get", "system", "font_scale").strip() or "1.0"
        try:
            if "script" in state:
                self.instance(state["script"])
            self.sign_in(state)
            for step in state.get("steps", []):
                self.step(step)
            for node in state.get("expect", []):
                self.device.wait(as_node(node), 20)
            for node in state.get("absent", []):
                if self.device.find(as_node(node)) is not None:
                    raise Failed("%r is on the screen and should not be" % as_node(node)["label"])
            path = os.path.join(self.out, name + ".png")
            with open(path, "wb") as handle:
                handle.write(self.device.run("exec-out", "screencap", "-p"))
            if blank(path):
                raise Failed("the capture is blank: the device drew nothing")
            self.captures.append({"screen": state["screen"], "state": state["state"], "theme": theme,
                                  "file": name + ".png", "commit": self.commit,
                                  "scenario": state.get("scenario")})
            print("mobile: " + path)
        except Failed as error:
            with open(os.path.join(self.out, name + ".window.xml"), "w", encoding="utf-8") as handle:
                handle.write(self.device.window)
            self.failures.append({"screen": state["screen"], "state": state["state"], "theme": theme, "why": str(error)})
            print("mobile: FAILED %s: %s" % (name, error))
        finally:
            self.device.shell("settings", "put", "system", "font_scale", font, check=False)
            if any("cutout" in step for step in state.get("steps", [])):
                self.device.shell("cmd", "overlay", "disable", CUTOUT, check=False)
            if "script" in state:
                self.instance(script)

    def part(self, part, theme):
        self.instance(part["script"])
        for state in part.get("states", []):
            screen = self.screens.get(state["screen"])
            if screen is None or self.route(state["screen"]) is None:
                if theme == "light":
                    self.unreached.append({"screen": state["screen"], "state": state["state"],
                                           "why": "no route of the phone shell draws " + state["screen"]})
                continue
            if theme in parity.required_themes(screen["states"].get(state["state"], {})):
                self.state(state, theme, part["script"])
        if theme == "light":
            self.unreached.extend(part.get("unreached", []))


def main(argv):
    args = dict(zip(argv[0::2], argv[1::2]))
    needed = ("--adb", "--app-id", "--origin", "--out", "--commit")
    if len(argv) % 2 or any(key not in args for key in needed):
        print("usage: drive.py --adb ADB --app-id ID --origin URL --out DIR --commit SHA [--parts NAME,...]", file=sys.stderr)
        return 2
    names = [n for n in args.get("--parts", ",".join(PARTS)).split(",") if n]
    device = Device(args["--adb"], args["--app-id"])
    try:
        tour = Tour(device, args["--origin"], args["--out"], args["--commit"])
        parts = []
        for name in names:
            with open(os.path.join(HERE, name + ".json"), encoding="utf-8") as handle:
                parts.append(json.load(handle))
        device.still()
        for theme in ("light", "dark"):
            device.act("cmd", "uimode", "night", "no" if theme == "light" else "yes")
            for part in parts:
                tour.part(part, theme)
    except (Failed, OSError, ValueError, subprocess.CalledProcessError, parity.Unreadable) as error:
        print("mobile: the tour stopped: %s" % error, file=sys.stderr)
        return 1
    finally:
        device.unstill()
    manifest = {"commit": tour.commit, "captures": tour.captures, "unreached": tour.unreached,
                "failures": tour.failures}
    with open(os.path.join(tour.out, "manifest.json"), "w", encoding="utf-8") as handle:
        json.dump(manifest, handle, indent=2)
    print("mobile: %d captures, %d unreached, %d failures into %s (manifest.json)"
          % (len(tour.captures), len(tour.unreached), len(tour.failures), tour.out))
    return 1 if tour.failures else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
