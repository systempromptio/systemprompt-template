#!/usr/bin/env python3
"""The parity gate of the phone apps: the Android app against
extensions/mobile/shared/screens.yaml, the list of every screen and state both
apps draw.

  parity.py [source]                 the navigation table and the declared states
  parity.py manifest DIR [--only F,...]  a tour's DIR/manifest.json
  parity.py --self-test              the gate over fixture trees

Every finding is reported, never only the first; the exit status is 1 on any.

Where "drawn" is read from, and why
-----------------------------------
The screens' test tags cannot be the source: they mix state tags with control
tags (refresh, send, retry), they do not use the state names screens.yaml uses
(sign_in.instance has no tag per state, chat.conversation's streaming is
chat.conversation.stream.streaming), and a tag constant proves nothing is
drawn. What names states in screens.yaml's own vocabulary is the screenshot
tour: every "capture SCREEN STATE" in scripts/mobile/tour/*.sh, every
capture("SCREEN", "STATE", ...) of the instrumented tests the tour pulls
(app/src/androidTest), and every state a tour part declares unreached with a
reason. The source mode reads those declarations; the manifest mode then
checks what a tour run actually wrote, a non-blank PNG per state and theme on
the device, which the app cannot produce without drawing the screen. A tour
line that captures the wrong window is not caught here; a person looks at the
captures (testing/03-evidence.md).

A state is captured in light and dark, except a presentation variant
("variant: presentation" in screens.yaml: the largest text size, a display
cutout, the keyboard open), which is captured in the themes it lists, light
alone allowed. A capture or declaration named STATE_scripted is STATE reached
against the scripted instance where a gallery test also draws it from a
snapshot (both are kept; each counts as STATE).

The navigation table is feature/api's Screens.kt: each route pattern of
Routes.kt with the screens.yaml screens it draws, and the sign-in screens,
which the sign-in flow draws before the shell has routes. The source mode
also checks that every route of Routes.kt is in that table and that every
route in the table is registered (a FeatureDestination, or home and the
disabled screen in the shell); ScreensTest (JVM) proves the first half again
from the compiled constants.

Exemptions (scripts/mobile/parity-exemptions.txt), one per line,
"KIND SCREEN [STATE]: reason":
  unbuilt SCREEN            its feature module is still a placeholder (its
                            "<feature>.placeholder" tag); stale once it is not
  unnamed-screen SCREEN     in the navigation table, not in screens.yaml
  unnamed SCREEN STATE      declared by the tour, not in screens.yaml (also
                            for each state of an unnamed screen); the
                            manifest mode then expects it captured
  not-drawn SCREEN STATE    in screens.yaml, declared by no tour part
  unreached SCREEN STATE    manifest mode: no capture in some theme
An entry that matches nothing is stale and fails the gate (source mode checks
every kind but unreached; manifest mode checks unreached for the features in
scope), so the list only shrinks. A line without a reason fails too.

Runs on macOS and Linux with python3 alone (no PyYAML: screens.yaml is read by
the small reader below, which refuses a line it does not understand).
"""
import json
import os
import re
import shutil
import sys
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.normpath(os.path.join(HERE, "..", ".."))
THEMES = ("light", "dark")
MOBILE = "extensions/mobile"
ANDROID = MOBILE + "/android"
SCREENS_YAML = MOBILE + "/shared/screens.yaml"
API = ANDROID + "/feature/api/src/main/kotlin/io/systemprompt/mobile/feature/api"
ROUTES_KT = API + "/Routes.kt"
SCREENS_KT = API + "/Screens.kt"
SHELL_KT = ANDROID + "/app/src/main/kotlin/io/systemprompt/mobile/Shell.kt"
FEATURES_DIR = ANDROID + "/feature"
ANDROID_TEST = ANDROID + "/app/src/androidTest"
TOUR_DIR = "scripts/mobile/tour"
EXEMPTIONS = "scripts/mobile/parity-exemptions.txt"
KINDS = {"unbuilt": 1, "unnamed-screen": 1, "unnamed": 2, "not-drawn": 2, "unreached": 2}
VARIANTS = ("presentation",)
SCRIPTED = "_scripted"


def base_state(state):
    """STATE for STATE_scripted (the same state reached against the scripted instance), else the state."""
    return state[:-len(SCRIPTED)] if state.endswith(SCRIPTED) else state


def required_themes(state):
    """The themes a state must be captured in: its own for a presentation variant, light and dark otherwise."""
    if state.get("variant") in VARIANTS and state.get("themes"):
        return tuple(t for t in THEMES if t in state["themes"])
    return THEMES


class Unreadable(Exception):
    pass


def read(root, path):
    with open(os.path.join(root, path), encoding="utf-8") as handle:
        return handle.read()


def files_under(root, path, suffix):
    found = []
    base = os.path.join(root, path)
    for directory, dirs, names in os.walk(base):
        dirs[:] = sorted(d for d in dirs if d not in ("build", ".gradle"))
        for name in sorted(names):
            if name.endswith(suffix):
                found.append(os.path.relpath(os.path.join(directory, name), root))
    return found


# screens.yaml ---------------------------------------------------------------

def scalar(text):
    text = text.strip()
    if len(text) >= 2 and text[0] == text[-1] and text[0] in "\"'":
        return text[1:-1]
    return text


def flow_map(text, where):
    """{ k: v, k: [a, b] } with plain or quoted scalars."""
    body = text.strip()
    if not (body.startswith("{") and body.endswith("}")):
        raise Unreadable(where + ": expected a { ... } state")
    body, result, part, depth, quote = body[1:-1], {}, "", 0, ""
    parts = []
    for char in body:
        if quote:
            part += char
            if char == quote:
                quote = ""
        elif char in "\"'":
            quote = char
            part += char
        elif char == "[":
            depth += 1
            part += char
        elif char == "]":
            depth -= 1
            part += char
        elif char == "," and depth == 0:
            parts.append(part)
            part = ""
        else:
            part += char
    if part.strip():
        parts.append(part)
    for item in parts:
        if ":" not in item:
            raise Unreadable(where + ": " + item.strip() + " is not key: value")
        key, value = item.split(":", 1)
        value = value.strip()
        if value.startswith("["):
            result[key.strip()] = [scalar(v) for v in value.strip("[]").split(",") if v.strip()]
        else:
            result[key.strip()] = scalar(value)
    return result


def load_screens(root):
    """{screen id: {"feature": f, "states": {state: {...}}}} and the feature ids."""
    screens, features, section, current = {}, [], None, None
    for number, line in enumerate(read(root, SCREENS_YAML).splitlines(), 1):
        where = "%s:%d" % (SCREENS_YAML, number)
        stripped = line.split(" #")[0].rstrip() if not line.lstrip().startswith("#") else ""
        if not stripped.strip():
            continue
        if not line.startswith(" "):
            key = stripped.split(":", 1)[0]
            section = key
            continue
        text = stripped.strip()
        if section == "features":
            match = re.match(r"^- id: ([a-z_]+)$", text)
            if match:
                features.append(match.group(1))
        elif section == "screens":
            match = re.match(r"^- id: ([a-z_]+\.[a-z_]+)$", text)
            if match:
                current = match.group(1)
                if current in screens:
                    raise Unreadable(where + ": screen " + current + " is listed twice")
                screens[current] = {"feature": None, "states": {}}
                continue
            if current is None:
                raise Unreadable(where + ": a line before the first screen")
            match = re.match(r"^feature: ([a-z_]+)$", text)
            if match:
                screens[current]["feature"] = match.group(1)
                continue
            if text in ("states:",) or re.match(r"^title: ", text):
                continue
            if text.startswith("- {"):
                state = flow_map(text[2:], where)
                if "id" not in state:
                    raise Unreadable(where + ": a state without an id")
                if "variant" in state and state["variant"] not in VARIANTS:
                    raise Unreadable(where + ": variant " + state["variant"] + " is not one of " + ", ".join(VARIANTS))
                if any(t not in THEMES for t in state.get("themes", [])):
                    raise Unreadable(where + ": themes may name only " + ", ".join(THEMES))
                if state.get("variant") in VARIANTS and not state.get("themes"):
                    raise Unreadable(where + ": a presentation variant names the themes it is captured in")
                if state["id"] in screens[current]["states"]:
                    raise Unreadable(where + ": state " + state["id"] + " is listed twice in " + current)
                screens[current]["states"][state["id"]] = state
                continue
            raise Unreadable(where + ": not understood: " + text)
    if not screens:
        raise Unreadable(SCREENS_YAML + ": no screens")
    return screens, features


# the app ------------------------------------------------------------------

def route_constants(root):
    text = read(root, ROUTES_KT)
    return {m.group(1): m.group(2) for m in re.finditer(r'const val ([A-Z_]+) = "([^"]*)"', text)
            if m.group(1) != "EXTRA_ROUTE"}


def screen_table(root):
    """({route constant: [screen ids]}, [sign-in screen ids]) from Screens.kt."""
    text = read(root, SCREENS_KT)
    by_route = {}
    for match in re.finditer(r"Routes\.([A-Z_]+) to listOf\(([^)]*)\)", text):
        by_route.setdefault(match.group(1), []).extend(re.findall(r'"([^"]+)"', match.group(2)))
    sign_in = re.search(r"val signIn[^=]*= listOf\(([^)]*)\)", text)
    return by_route, re.findall(r'"([^"]+)"', sign_in.group(1)) if sign_in else []


def registered_routes(root):
    found = set()
    for path in files_under(root, FEATURES_DIR, ".kt"):
        if "/src/main/" in path:
            found.update(re.findall(r"FeatureDestination\(Routes\.([A-Z_]+)\)", read(root, path)))
    if os.path.exists(os.path.join(root, SHELL_KT)):
        shell = read(root, SHELL_KT)
        for name in ("HOME", "DISABLED"):
            if "Routes." + name in shell:
                found.add(name)
    return found


def placeholders(root):
    """Feature ids whose module still draws a placeholder ("<feature>.placeholder")."""
    found = set()
    for path in files_under(root, FEATURES_DIR, ".kt"):
        if "/src/main/" in path:
            found.update(re.findall(r'"([a-z_]+)\.placeholder"', read(root, path)))
    return found


def declared_states(root):
    """{(screen, state): [where]} for every state the tour captures or declares unreached."""
    found = {}

    def add(screen, state, where):
        found.setdefault((screen, base_state(state)), []).append(where)

    for path in files_under(root, TOUR_DIR, ".sh"):
        text = read(root, path)
        for number, line in enumerate(text.splitlines(), 1):
            where = "%s:%d" % (path, number)
            match = re.match(r"^\s*(?:capture|chat_capture_keyboard|[a-z]+_unreached)\s+([a-z_]+\.[a-z_]+)\s+([a-z_]+)\b",
                             line)
            if match and not line.rstrip().endswith("() {"):
                add(match.group(1), match.group(2), where)
            elif "printf" in line:
                for m in re.finditer(r'"screen": "([a-z_]+\.[a-z_]+)", "state": "([a-z_]+)"', line):
                    add(m.group(1), m.group(2), where)
        for m in re.finditer(r'\{"screen": "([a-z_]+\.[a-z_]+)", "state": "([a-z_]+)",\s*"why"', text):
            add(m.group(1), m.group(2), "%s:%d" % (path, text[:m.start()].count("\n") + 1))
    for path in files_under(root, ANDROID_TEST, ".kt"):
        text = read(root, path)
        for m in re.finditer(r'capture\("([a-z_]+\.[a-z_]+)", "([a-z_]+)"', text):
            add(m.group(1), m.group(2), "%s:%d" % (path, text[:m.start()].count("\n") + 1))
        for m in re.finditer(r'capture\("([a-z_]+\.[a-z_]+)--([a-z_]+)"\)', text):
            add(m.group(1), m.group(2), "%s:%d" % (path, text[:m.start()].count("\n") + 1))
    return found


# exemptions ---------------------------------------------------------------

def load_exemptions(root, findings):
    entries = []
    for number, line in enumerate(read(root, EXEMPTIONS).splitlines(), 1):
        text = line.strip()
        if not text or text.startswith("#"):
            continue
        where = "%s:%d" % (EXEMPTIONS, number)
        head, _, reason = text.partition(":")
        words = head.split()
        if not words or words[0] not in KINDS or len(words) != 1 + KINDS[words[0]]:
            findings.append(where + ": not 'KIND SCREEN [STATE]: reason' with a known kind: " + text)
            continue
        if not reason.strip():
            findings.append(where + ": an exemption needs a reason: " + text)
            continue
        key = tuple(words)
        if any(e["key"] == key for e in entries):
            findings.append(where + ": listed twice: " + head)
            continue
        entries.append({"key": key, "where": where, "used": False, "line": head})
    return entries


def exempt(entries, *key):
    for entry in entries:
        if entry["key"] == key:
            entry["used"] = True
            return True
    return False


def stale(entries, kinds, findings):
    for entry in entries:
        if entry["key"][0] in kinds and not entry["used"]:
            findings.append("stale exemption, matching nothing; delete it: %s (%s)" % (entry["line"], entry["where"]))


# the two modes ------------------------------------------------------------

def built_screens(screens, unbuilt_features):
    return {s for s, v in screens.items() if v["feature"] not in unbuilt_features}


def check_source(root):
    findings = []
    screens, features = load_screens(root)
    entries = load_exemptions(root, findings)
    for screen, value in sorted(screens.items()):
        if value["feature"] not in features + ["shell"]:
            findings.append("screens.yaml: %s names feature %s, which is not in its features" % (screen, value["feature"]))
        if not screen.startswith(str(value["feature"]) + "."):
            findings.append("screens.yaml: %s is not named <feature>.<screen> for its feature %s" % (screen, value["feature"]))

    # (a) the navigation table.
    constants = route_constants(root)
    by_route, sign_in = screen_table(root)
    registered = registered_routes(root)
    for name in sorted(set(constants) - set(by_route)):
        findings.append("route Routes.%s (%s) draws no screen in Screens.kt" % (name, constants[name]))
    for name in sorted(set(by_route) - set(constants)):
        findings.append("Screens.kt names Routes.%s, which Routes.kt does not define" % name)
    for name in sorted(set(by_route) & set(constants) - registered):
        findings.append("route Routes.%s (%s) is in Screens.kt but no destination registers it" % (name, constants[name]))
    table = set(sign_in)
    for drawn in by_route.values():
        table.update(drawn)
    for screen in sorted(set(screens) - table):
        findings.append("screen %s has no route in the Android navigation table (Screens.kt)" % screen)
    for screen in sorted(table - set(screens)):
        if not exempt(entries, "unnamed-screen", screen):
            findings.append("the navigation table draws %s, which screens.yaml does not name" % screen)
    for screen in sign_in:
        if screen in screens and screens[screen]["feature"] != "sign_in":
            findings.append("Screens.kt lists %s as a sign-in screen; screens.yaml gives it to %s" % (screen, screens[screen]["feature"]))

    # (b) the states.
    unbuilt_features = placeholders(root)
    for screen, value in sorted(screens.items()):
        if value["feature"] in unbuilt_features:
            if not exempt(entries, "unbuilt", screen):
                findings.append("screen %s is a placeholder (feature %s) and has no unbuilt exemption" % (screen, value["feature"]))
    built = built_screens(screens, unbuilt_features)
    declared = declared_states(root)
    for screen in sorted(built):
        for state in sorted(screens[screen]["states"]):
            if (screen, state) not in declared and not exempt(entries, "not-drawn", screen, state):
                findings.append("state %s.%s is in screens.yaml but no tour part draws or declares it" % (screen, state))
    for (screen, state), where in sorted(declared.items()):
        if screen in screens and screen not in built:
            findings.append("state %s.%s is drawn (%s) but %s is exempted as unbuilt" % (screen, state, where[0], screen))
        elif screen not in screens or state not in screens[screen]["states"]:
            if not exempt(entries, "unnamed", screen, state):
                findings.append("state %s.%s is drawn (%s) but screens.yaml does not name it" % (screen, state, where[0]))
    for entry in entries:
        kind, screen = entry["key"][0], entry["key"][1]
        if kind == "unreached":
            state = entry["key"][2]
            named = screen in screens and state in screens[screen]["states"]
            if not named and not any(e["key"] == ("unnamed", screen, state) for e in entries):
                findings.append("%s: unreached %s %s is neither in screens.yaml nor an unnamed exemption" % (entry["where"], screen, state))
    stale(entries, ("unbuilt", "unnamed-screen", "unnamed", "not-drawn"), findings)
    return findings


def check_manifest(root, directory, only):
    findings = []
    screens, _ = load_screens(root)
    entries = load_exemptions(root, findings)
    path = os.path.join(directory, "manifest.json")
    try:
        with open(path, encoding="utf-8") as handle:
            manifest = json.load(handle)
    except (OSError, ValueError) as error:
        return ["%s: %s" % (path, error)]
    unbuilt = {e["key"][1] for e in entries if e["key"][0] == "unbuilt"}
    unnamed = {(e["key"][1], e["key"][2]) for e in entries if e["key"][0] == "unnamed"}

    def in_scope(screen):
        return not only or screen.split(".")[0] in only

    expected = {}
    for screen, value in screens.items():
        if screen in unbuilt or not in_scope(screen):
            continue
        for state, fields in value["states"].items():
            expected[(screen, state)] = required_themes(fields)
    for key in unnamed:
        if in_scope(key[0]) and key[0] not in unbuilt:
            expected.setdefault(key, THEMES)
    captured = {}
    for capture in manifest.get("captures", []):
        key = (capture.get("screen"), base_state(capture.get("state") or ""))
        if not in_scope(key[0] or ""):
            continue
        captured.setdefault(key, set()).add(capture.get("theme"))
        if not os.path.exists(os.path.join(directory, capture.get("file", ""))):
            findings.append("manifest lists %s but the file is not in %s" % (capture.get("file"), directory))
    said = {(u.get("screen"), u.get("state")): u.get("why", "") for u in manifest.get("unreached", [])}
    for key in sorted(set(captured) - set(expected)):
        findings.append("captured %s.%s, which neither screens.yaml nor an unnamed exemption names" % key)
    for key in sorted(expected):
        missing = [t for t in expected[key] if t not in captured.get(key, set())]
        if not missing:
            continue
        if exempt(entries, "unreached", *key):
            continue
        why = " (the manifest says: %s)" % said[key] if key in said else ""
        findings.append("%s.%s is not captured in %s%s" % (key[0], key[1], " and ".join(missing), why))
    for entry in entries:
        if entry["key"][0] == "unreached" and not entry["used"] and in_scope(entry["key"][1]):
            findings.append("stale exemption: %s %s is captured in every theme it needs in this tour; delete it (%s)"
                            % (entry["key"][1], entry["key"][2], entry["where"]))
    return findings


# self-test ----------------------------------------------------------------

FIXTURE = {
    SCREENS_YAML: """version: 1
features:
  - id: sign_in
    title: Sign-in
    opt_in: false
  - id: runs
    title: Runs
    opt_in: true
  - id: inbox
    title: Inbox
    opt_in: true
screens:
  - id: sign_in.instance
    feature: sign_in
    title: Enter an instance
    states:
      - { id: empty, title: Enter an instance, tour: 1, themes: [light, dark] }
  - id: shell.home
    feature: shell
    title: Home
    states:
      - { id: populated, title: "Home: populated", tour: 5, themes: [light, dark] }
  - id: runs.list
    feature: runs
    title: Run list
    states:
      - { id: filtered, title: "Run list, filtered", tour: 7, themes: [light] }
      - { id: second_brand, title: A second brand }
      - { id: large_text, title: Large text, variant: presentation, themes: [light] }
  - id: inbox.feed
    feature: inbox
    title: Feed
    states:
      - { id: list, title: Feed, tour: 12, themes: [light] }
""",
    ROUTES_KT: """object Routes {
    const val EXTRA_ROUTE = "x"
    const val HOME = "home"
    const val RUNS = "runs"
    const val INBOX = "inbox"
}
""",
    SCREENS_KT: """object Screens {
    val byRoute: Map<String, List<String>> = mapOf(
        Routes.HOME to listOf("shell.home"),
        Routes.RUNS to listOf("runs.list"),
        Routes.INBOX to listOf("inbox.feed")
    )
    val signIn: List<String> = listOf("sign_in.instance")
}
""",
    SHELL_KT: "val start = Routes.HOME\n",
    FEATURES_DIR + "/runs/src/main/kotlin/RunsFeature.kt": "FeatureDestination(Routes.RUNS) { }\n",
    FEATURES_DIR + "/inbox/src/main/kotlin/InboxFeature.kt":
        'FeatureDestination(Routes.INBOX) { }\nconst val SCREEN_TAG = "inbox.placeholder"\n',
    TOUR_DIR + "/shell.sh": """tour_shell() {
    capture sign_in.instance empty "$t"
    capture shell.home populated "$t"
    capture sign_in.instance cutout "$t"
}
""",
    TOUR_DIR + "/runs.sh": """tour_runs() {
    capture runs.list filtered "$t"
    capture runs.list large_text "$t"
    runs_unreached runs.list second_brand "no second brand yet"
}
""",
    EXEMPTIONS: """# fixture
unbuilt inbox.feed: a placeholder
unnamed sign_in.instance cutout: drawn, not yet in the contract
unreached runs.list second_brand: no second brand yet
""",
}


def fixture(changes):
    root = tempfile.mkdtemp(prefix="parity-")
    files = dict(FIXTURE)
    files.update(changes)
    for path, text in files.items():
        if text is None:
            continue
        full = os.path.join(root, path)
        os.makedirs(os.path.dirname(full), exist_ok=True)
        with open(full, "w", encoding="utf-8") as handle:
            handle.write(text)
    return root


def tour_manifest(root, captures, unreached=()):
    directory = os.path.join(root, "tour-out")
    os.makedirs(directory, exist_ok=True)
    rows = []
    for screen, state, theme in captures:
        name = "%s--%s--%s.png" % (screen, state, theme)
        open(os.path.join(directory, name), "wb").close()
        rows.append({"screen": screen, "state": state, "theme": theme, "file": name, "commit": "0"})
    with open(os.path.join(directory, "manifest.json"), "w", encoding="utf-8") as handle:
        json.dump({"commit": "0", "captures": rows,
                   "unreached": [{"screen": s, "state": t, "why": "w"} for s, t in unreached]}, handle)
    return directory


def both(*pairs):
    return [(s, t, theme) for s, t in pairs for theme in THEMES]


CLEAN_CAPTURES = both(("sign_in.instance", "empty"), ("shell.home", "populated"),
                      ("sign_in.instance", "cutout"), ("runs.list", "filtered")) + [("runs.list", "large_text", "light")]


def self_test():
    cases = [
        ("a clean tree", {}, []),
        ("a missing state", {TOUR_DIR + "/shell.sh": FIXTURE[TOUR_DIR + "/shell.sh"].replace(
            '    capture shell.home populated "$t"\n', "")},
         ["state shell.home.populated is in screens.yaml but no tour part draws or declares it"]),
        ("an extra state", {TOUR_DIR + "/runs.sh": FIXTURE[TOUR_DIR + "/runs.sh"].replace(
            "tour_runs() {\n", 'tour_runs() {\n    capture runs.list empty "$t"\n')},
         ["state runs.list.empty is drawn (scripts/mobile/tour/runs.sh:2) but screens.yaml does not name it"]),
        ("a missing route", {SCREENS_KT: FIXTURE[SCREENS_KT].replace(
            ',\n        Routes.INBOX to listOf("inbox.feed")', "")},
         ["route Routes.INBOX (inbox) draws no screen in Screens.kt",
          "screen inbox.feed has no route in the Android navigation table (Screens.kt)"]),
        ("an extra route", {ROUTES_KT: FIXTURE[ROUTES_KT].replace(
            '    const val INBOX = "inbox"\n', '    const val INBOX = "inbox"\n    const val FEED = "feed"\n'),
            SCREENS_KT: FIXTURE[SCREENS_KT].replace(
                '        Routes.INBOX to listOf("inbox.feed")',
                '        Routes.INBOX to listOf("inbox.feed"),\n        Routes.FEED to listOf("inbox.other")')},
         ["route Routes.FEED (feed) is in Screens.kt but no destination registers it",
          "the navigation table draws inbox.other, which screens.yaml does not name"]),
        ("a stale exemption (the screen got built)", {
            FEATURES_DIR + "/inbox/src/main/kotlin/InboxFeature.kt": "FeatureDestination(Routes.INBOX) { }\n"},
         ["state inbox.feed.list is in screens.yaml but no tour part draws or declares it",
          "stale exemption, matching nothing; delete it: unbuilt inbox.feed (scripts/mobile/parity-exemptions.txt:2)"]),
        ("a stale unnamed exemption", {EXEMPTIONS: FIXTURE[EXEMPTIONS] + "unnamed runs.list gone: no longer drawn\n"},
         ["stale exemption, matching nothing; delete it: unnamed runs.list gone (scripts/mobile/parity-exemptions.txt:5)"]),
        ("an exemption without a reason", {EXEMPTIONS: FIXTURE[EXEMPTIONS] + "not-drawn runs.list filtered:\n"},
         ["scripts/mobile/parity-exemptions.txt:5: an exemption needs a reason: not-drawn runs.list filtered:"]),
    ]
    failures = 0
    for name, changes, want in cases:
        root = fixture(changes)
        try:
            got = check_source(root)
        finally:
            shutil.rmtree(root)
        if got != want:
            failures += 1
            print("self-test FAILED, source mode, %s:\n  want %s\n  got  %s" % (name, want, got))
    manifest_cases = [
        ("a clean tour", CLEAN_CAPTURES, []),
        ("a state missing in dark", [c for c in CLEAN_CAPTURES if c != ("shell.home", "populated", "dark")],
         ["shell.home.populated is not captured in dark"]),
        ("an extra capture", CLEAN_CAPTURES + both(("runs.list", "empty")),
         ["captured runs.list.empty, which neither screens.yaml nor an unnamed exemption names"]),
        ("a presentation variant missing its one theme", [c for c in CLEAN_CAPTURES if c[1] != "large_text"],
         ["runs.list.large_text is not captured in light"]),
        ("a state captured against the scripted instance as STATE_scripted",
         [c for c in CLEAN_CAPTURES if c != ("shell.home", "populated", "dark")]
         + [("shell.home", "populated_scripted", "dark")], []),
        ("a stale unreached exemption", CLEAN_CAPTURES + both(("runs.list", "second_brand")),
         ["stale exemption: runs.list second_brand is captured in every theme it needs in this tour; delete it "
          "(scripts/mobile/parity-exemptions.txt:4)"]),
    ]
    for name, captures, want in manifest_cases:
        root = fixture({})
        try:
            got = check_manifest(root, tour_manifest(root, captures), set())
        finally:
            shutil.rmtree(root)
        if got != want:
            failures += 1
            print("self-test FAILED, manifest mode, %s:\n  want %s\n  got  %s" % (name, want, got))
    total = len(cases) + len(manifest_cases)
    print("parity self-test: %d of %d cases pass" % (total - failures, total))
    return 1 if failures else 0


def report(findings, what):
    if findings:
        print("mobile parity (%s): %d finding(s):" % (what, len(findings)))
        for finding in findings:
            print("  " + finding)
        return 1
    print("mobile parity (%s): the Android app matches %s" % (what, SCREENS_YAML))
    return 0


def main(argv):
    if argv == ["--self-test"]:
        return self_test()
    try:
        if not argv or argv == ["source"]:
            return report(check_source(REPO), "source")
        if argv[0] == "manifest" and len(argv) in (2, 4):
            only = set()
            if len(argv) == 4:
                if argv[2] != "--only":
                    raise SystemExit(2)
                only = {f.strip() for f in argv[3].split(",") if f.strip()}
            return report(check_manifest(REPO, argv[1], only), "manifest " + argv[1])
    except Unreadable as error:
        print("mobile parity: " + str(error))
        return 1
    print("usage: parity.py [source] | manifest DIR [--only FEATURE,...] | --self-test", file=sys.stderr)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
