#!/usr/bin/env python3
"""The device half of the phone tour, run by ../android-screenshots.sh.

  drive.py --adb ADB --app-id ID --origin URL --out DIR --commit SHA [--parts NAME,...]

Each part (scripts/mobile/tour/<part>.json) names a phone script under
extensions/mobile/shared/scripts/ that the scripted instance serves, the states
it captures and the states it cannot reach, with why. A captured state is:

  {"screen": S, "state": T, "scenario": N, "replaces": [...],
   "sign_in": "pairing" | "none", "launch": {EXTRA: VALUE},
   "steps": [STEP, ...], "expect": [NODE, ...], "absent": [NODE, ...]}

A NODE is {"label": L} with an optional "class" (an Android widget class name):
a node of the window's accessibility tree whose content description or text is
exactly L. Rune draws the app; its elements reach the platform as accessibility
nodes with a class, a label and bounds, and nothing else, so the tour finds
everything by label, never by a test tag or a resource id.

Steps: {"open": SCREEN} taps the navigation control (the registry's drawer
row) and then the label of the destination that draws SCREEN; {"tap": L};
{"type": TEXT} into the focused field; {"back": true}; {"wait": L};
{"font_scale": "2.0"} (put back after the state); {"sleep": SECONDS};
{"stop_instance": true}.

Signing in ("sign_in": "pairing", the default) is a cold start with the debug
build's launch arguments: debug.instance (the scripted instance),
debug.pairing_code (the next unused code of the part's script) and
debug.trust_first_key=true; the shell is up when the drawer control is on the
screen. "sign_in": "none" starts the app with only the state's "launch"
arguments.

A state whose screen has no destination in the phone shell (its feature is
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
SCRIPTS = os.path.join(REPO, "extensions", "mobile", "shared", "scripts")
INSTANCE = os.path.join(HERE, "..", "scripted-instance.sh")
# Why: the screens and the registry are read the way the parity gate reads
# them, from its own module beside this directory.
sys.path.insert(0, os.path.dirname(HERE))
import parity

WAIT_SECONDS = 60
PARTS = ("shell", "approvals", "chat", "runs", "inbox", "documents", "preferences")


class Failed(Exception):
    pass


class Device:
    def __init__(self, adb, app_id):
        self.adb, self.app_id, self.component = adb, app_id, None
        self.window = ""

    def run(self, *args, check=True):
        done = subprocess.run([self.adb, *args], stdout=subprocess.PIPE, stderr=subprocess.PIPE)
        if check and done.returncode != 0:
            raise Failed("adb %s: %s" % (" ".join(args), done.stderr.decode(errors="replace").strip()))
        return done.stdout

    def shell(self, *args, check=True):
        return self.run("shell", *args, check=check).decode(errors="replace").replace("\r", "")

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
        for found in self.dump().iter("node"):
            label = node["label"]
            if label in (found.get("content-desc"), found.get("text")):
                if "class" not in node or found.get("class") == node["class"]:
                    left, top, right, bottom = parse_bounds(found.get("bounds", ""))
                    return (left + right) // 2, (top + bottom) // 2
        return None

    def wait(self, node, seconds=WAIT_SECONDS):
        deadline = time.time() + seconds
        while time.time() < deadline:
            at = self.find(node)
            if at is not None:
                return at
            time.sleep(1)
        raise Failed("%r did not appear in %d seconds" % (node["label"], seconds))

    def tap(self, label):
        for _ in range(10):
            at = self.find({"label": label})
            if at is not None:
                self.shell("input", "tap", str(at[0]), str(at[1]))
                return
            self.shell("input", "swipe", "540", "1500", "540", "800", "400")
            time.sleep(1)
        raise Failed("no %r to tap, even after scrolling" % label)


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

    def destination(self, screen):
        for route, value in self.registry.items():
            if route != "drawer" and screen in value["screens"]:
                return value["label"]
        return None

    def instance(self, script):
        env = dict(os.environ, MOBILE_PHONE_SCRIPT=os.path.join(SCRIPTS, script), MOBILE_INSTANCE_ORIGIN=self.origin)
        subprocess.run(["bash", INSTANCE, "stop"], env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        subprocess.run(["bash", INSTANCE, "start"], env=env, check=True, stdout=subprocess.DEVNULL)
        port = self.origin.rsplit(":", 1)[-1]
        self.device.run("reverse", "tcp:" + port, "tcp:" + port)
        with open(os.path.join(SCRIPTS, script), encoding="utf-8") as handle:
            self.codes = list(json.load(handle).get("pairing_codes", []))

    def sign_in(self, state):
        launch = dict(state.get("launch", {}))
        if state.get("sign_in", "pairing") == "pairing":
            if not self.codes:
                raise Failed("the part's script has no pairing code left")
            launch.update({"debug.instance": self.origin, "debug.pairing_code": self.codes.pop(0),
                           "debug.trust_first_key": "true"})
            self.device.fresh()
            self.device.launch(launch)
            self.device.wait({"label": self.registry["drawer"]["label"]})
        else:
            self.device.fresh()
            self.device.launch(launch)

    def step(self, step):
        device = self.device
        if "open" in step:
            label = self.destination(step["open"])
            if label is None:
                raise Failed("no destination draws " + step["open"])
            device.tap(self.registry["drawer"]["label"])
            device.tap(label)
        elif "tap" in step:
            device.tap(step["tap"])
        elif "type" in step:
            device.shell("input", "text", step["type"].replace(" ", "%s"))
        elif "back" in step:
            device.shell("input", "keyevent", "KEYCODE_BACK")
        elif "wait" in step:
            device.wait({"label": step["wait"]})
        elif "font_scale" in step:
            device.shell("settings", "put", "system", "font_scale", str(step["font_scale"]))
            time.sleep(2)
        elif "sleep" in step:
            time.sleep(float(step["sleep"]))
        elif "stop_instance" in step:
            subprocess.run(["bash", INSTANCE, "stop"], stdout=subprocess.DEVNULL)
        else:
            raise Failed("not a step: %r" % step)

    def state(self, state, theme):
        name = "%s--%s--%s" % (state["screen"], state["state"], theme)
        font = self.device.shell("settings", "get", "system", "font_scale").strip() or "1.0"
        try:
            self.sign_in(state)
            for step in state.get("steps", []):
                self.step(step)
            for node in state.get("expect", []):
                self.device.wait(node, 20)
            for node in state.get("absent", []):
                if self.device.find(node) is not None:
                    raise Failed("%r is on the screen and should not be" % node["label"])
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

    def part(self, part, theme):
        self.instance(part["script"])
        for state in part.get("states", []):
            screen = self.screens.get(state["screen"])
            if screen is None or self.destination(state["screen"]) is None:
                if theme == "light":
                    self.unreached.append({"screen": state["screen"], "state": state["state"],
                                           "why": "no destination of the phone shell draws " + state["screen"]})
                continue
            if theme in parity.required_themes(screen["states"].get(state["state"], {})):
                self.state(state, theme)
        if theme == "light":
            self.unreached.extend(part.get("unreached", []))


def main(argv):
    args = dict(zip(argv[0::2], argv[1::2]))
    needed = ("--adb", "--app-id", "--origin", "--out", "--commit")
    if len(argv) % 2 or any(key not in args for key in needed):
        print("usage: drive.py --adb ADB --app-id ID --origin URL --out DIR --commit SHA [--parts NAME,...]", file=sys.stderr)
        return 2
    names = [n for n in args.get("--parts", ",".join(PARTS)).split(",") if n]
    try:
        device = Device(args["--adb"], args["--app-id"])
        tour = Tour(device, args["--origin"], args["--out"], args["--commit"])
        parts = []
        for name in names:
            with open(os.path.join(HERE, name + ".json"), encoding="utf-8") as handle:
                parts.append(json.load(handle))
        for theme in ("light", "dark"):
            device.shell("cmd", "uimode", "night", "no" if theme == "light" else "yes")
            time.sleep(1)
            for part in parts:
                tour.part(part, theme)
    except (Failed, OSError, ValueError, subprocess.CalledProcessError, parity.Unreadable) as error:
        print("mobile: the tour stopped: %s" % error, file=sys.stderr)
        return 1
    manifest = {"commit": tour.commit, "captures": tour.captures, "unreached": tour.unreached,
                "failures": tour.failures}
    with open(os.path.join(tour.out, "manifest.json"), "w", encoding="utf-8") as handle:
        json.dump(manifest, handle, indent=2)
    print("mobile: %d captures, %d unreached, %d failures into %s (manifest.json)"
          % (len(tour.captures), len(tour.unreached), len(tour.failures), tour.out))
    return 1 if tour.failures else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
