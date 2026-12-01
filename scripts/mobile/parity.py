#!/usr/bin/env python3
"""The parity gate of the phone apps: the Android app against
extensions/mobile/shared/screens.yaml, the list of every screen and state both
apps draw.

  parity.py [source] [--all-features]    the navigation table and the declared states
  parity.py manifest DIR [--only F,...]  a tour's DIR/manifest.json
  parity.py --self-test                  the gate over fixture trees

Every finding is reported, never only the first; the exit status is 1 on any.

The navigation table
--------------------
The Android app is a thin host over the Rune phone shell
(extensions/ui/crates/ui-phone, the one shell both hosts draw), so its
navigation table is the shell's destination registry,
extensions/ui/crates/ui-phone/src/destinations.tsv, which the shell reads with
include_str! in registry.rs (a registry no phone source includes is a finding:
nothing proves the shell draws from it), and whose agreement with the shell's
routes and drawn labels the phone's own tests (tests/registry_tests.rs) hold.
One route per line, three tab-separated fields:

  ROUTE<TAB>LABEL<TAB>SCREEN[,SCREEN...]

ROUTE is the route's id ([a-z_]+), LABEL the accessible label of its entry in
the navigation surface (what the tour taps), or "-" for a route with no entry
there (sign-in, a pushed detail opened from its list), SCREEN a screens.yaml
screen it draws. Two routes are reserved: "drawer", whose LABEL is the
control that opens the navigation surface and which draws no screen, and
"sign_in", the screens the sign-in draws before the shell has destinations.
Blank lines and lines starting with # are comments.

A feature none of whose screens has a destination is absent from the app: an
unfinished feature is absent, never present and broken. The source mode names
absent features and does not ask for their states; with --all-features an
absent feature is a finding (the gate once every feature is ported). A feature
with one destination must have them all.

Where "drawn" is read from
--------------------------
The tour (scripts/mobile/android-screenshots.sh) runs the parts under
scripts/mobile/tour/*.json, each naming the states it captures and the states
it cannot reach, with why. The source mode reads those declarations; the
manifest mode then checks what a tour run actually wrote, a non-blank PNG per
state and theme on the device. A state is captured in light and dark, except
a presentation variant ("variant: presentation" in screens.yaml), which is
captured in the themes it lists. A capture named STATE_scripted counts as
STATE.

Exemptions (scripts/mobile/parity-exemptions.txt), one per line,
"KIND SCREEN [STATE]: reason":
  unnamed-screen SCREEN     in the registry, not in screens.yaml
  unnamed SCREEN STATE      declared by the tour, not in screens.yaml; the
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
SCREENS_YAML = MOBILE + "/shared/screens.yaml"
PHONE_DIR = "extensions/ui/crates/ui-phone/src"
REGISTRY = PHONE_DIR + "/destinations.tsv"
INCLUDE = 'include_str!("destinations.tsv")'
RESERVED = ("drawer", "sign_in")
NO_ENTRY = "-"
TOUR_DIR = "scripts/mobile/tour"
EXEMPTIONS = "scripts/mobile/parity-exemptions.txt"
KINDS = {"unnamed-screen": 1, "unnamed": 2, "not-drawn": 2, "unreached": 2}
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

def load_registry(root, findings):
    """{route: {"label": l, "screens": [...], "where": w}} from the phone shell's registry, or None."""
    if not os.path.exists(os.path.join(root, REGISTRY)):
        findings.append("no phone destination registry at %s: the Rune phone shell names its destinations there" % REGISTRY)
        return None
    routes = {}
    for number, line in enumerate(read(root, REGISTRY).splitlines(), 1):
        where = "%s:%d" % (REGISTRY, number)
        if not line.strip() or line.lstrip().startswith("#"):
            continue
        fields = line.split("\t")
        if len(fields) != 3:
            findings.append(where + ": not ROUTE<TAB>LABEL<TAB>SCREENS: " + line)
            continue
        route, label, drawn = (f.strip() for f in fields)
        screens = [s.strip() for s in drawn.split(",") if s.strip()]
        if not re.match(r"^[a-z_]+$", route):
            findings.append(where + ": route " + route + " is not [a-z_]+")
        elif route in routes:
            findings.append(where + ": route " + route + " is listed twice")
        elif not label:
            findings.append(where + ": route " + route + " has no label")
        elif route == "drawer" and screens:
            findings.append(where + ": the drawer row draws no screen")
        elif route != "drawer" and not screens:
            findings.append(where + ": route " + route + " draws no screen")
        else:
            routes[route] = {"label": label, "screens": screens, "where": where}
    if "drawer" not in routes:
        findings.append(REGISTRY + ": no drawer row names the control that opens the navigation surface")
    return routes


def registry_included(root):
    """True when a phone shell source reads the registry with include_str!."""
    return any(INCLUDE in read(root, path) for path in files_under(root, PHONE_DIR, ".rs"))


def tour_parts(root):
    """[(path, part)] for every tour part, each a parsed scripts/mobile/tour/*.json."""
    parts = []
    for path in files_under(root, TOUR_DIR, ".json"):
        try:
            parts.append((path, json.loads(read(root, path))))
        except ValueError as error:
            raise Unreadable("%s: %s" % (path, error))
    return parts


def declared_states(root):
    """{(screen, state): [(where, drawn)]}: every state a tour part captures (drawn) or declares unreached."""
    found = {}
    for path, part in tour_parts(root):
        for index, state in enumerate(part.get("states", [])):
            key = (state.get("screen"), base_state(state.get("state") or ""))
            found.setdefault(key, []).append(("%s states[%d]" % (path, index), True))
        for index, state in enumerate(part.get("unreached", [])):
            if not str(state.get("why", "")).strip():
                raise Unreadable("%s unreached[%d]: an unreached state says why" % (path, index))
            key = (state.get("screen"), base_state(state.get("state") or ""))
            found.setdefault(key, []).append(("%s unreached[%d]" % (path, index), False))
    return found


def present_features(screens, routes):
    """The features (shell included) with at least one screen that has a destination."""
    drawn = {s for value in routes.values() for s in value["screens"]}
    return {screens[s]["feature"] for s in drawn if s in screens}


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

def check_source(root, all_features=False):
    findings, notes = [], []
    screens, features = load_screens(root)
    entries = load_exemptions(root, findings)
    for screen, value in sorted(screens.items()):
        if value["feature"] not in features + ["shell"]:
            findings.append("screens.yaml: %s names feature %s, which is not in its features" % (screen, value["feature"]))
        if not screen.startswith(str(value["feature"]) + "."):
            findings.append("screens.yaml: %s is not named <feature>.<screen> for its feature %s" % (screen, value["feature"]))

    # (a) the navigation table: the phone shell's destination registry.
    routes = load_registry(root, findings)
    if routes is None:
        return findings, notes
    if not registry_included(root):
        findings.append("no source under %s reads the registry with %s" % (PHONE_DIR, INCLUDE))
    table = {}
    for route, value in routes.items():
        for screen in value["screens"]:
            table.setdefault(screen, []).append(route)
    for screen, owners in sorted(table.items()):
        if len(owners) > 1:
            findings.append("screen %s has more than one destination: %s" % (screen, ", ".join(sorted(owners))))
        if screen not in screens and not exempt(entries, "unnamed-screen", screen):
            findings.append("the phone shell draws %s (%s), which screens.yaml does not name" % (screen, routes[owners[0]]["where"]))
    for screen in routes.get("sign_in", {"screens": []})["screens"]:
        if screen in screens and screens[screen]["feature"] != "sign_in":
            findings.append("the registry lists %s as a sign-in screen; screens.yaml gives it to %s" % (screen, screens[screen]["feature"]))
    present = present_features(screens, routes)
    for feature in ["sign_in"] + [f for f in features if f != "sign_in"] + ["shell"]:
        if feature in present:
            continue
        if all_features:
            findings.append("feature %s has no destination in the phone shell" % feature)
        else:
            notes.append("feature %s is absent: no destination draws its screens" % feature)
    built = {s for s, v in screens.items() if v["feature"] in present}
    for screen in sorted(built - set(table)):
        findings.append("screen %s has no destination in the phone shell (%s) though its feature has" % (screen, REGISTRY))

    # (b) the states.
    declared = declared_states(root)
    for screen in sorted(built):
        for state in sorted(screens[screen]["states"]):
            if (screen, state) not in declared and not exempt(entries, "not-drawn", screen, state):
                findings.append("state %s.%s is in screens.yaml but no tour part draws or declares it" % (screen, state))
    # Why: a part may already hold the steps of a screen whose feature is
    # absent; the tour skips it until the shell draws the screen.
    for (screen, state), where in sorted(declared.items()):
        if screen not in screens or state not in screens[screen]["states"]:
            if not exempt(entries, "unnamed", screen, state):
                findings.append("state %s.%s is declared (%s) but screens.yaml does not name it" % (screen, state, where[0][0]))
    for entry in entries:
        kind, screen = entry["key"][0], entry["key"][1]
        if kind == "unreached":
            state = entry["key"][2]
            named = screen in screens and state in screens[screen]["states"]
            if not named and not any(e["key"] == ("unnamed", screen, state) for e in entries):
                findings.append("%s: unreached %s %s is neither in screens.yaml nor an unnamed exemption" % (entry["where"], screen, state))
    stale(entries, ("unnamed-screen", "unnamed", "not-drawn"), findings)
    return findings, notes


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
    routes = load_registry(root, findings) or {}
    present = present_features(screens, routes)
    unbuilt = {s for s, v in screens.items() if v["feature"] not in present}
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
    REGISTRY: """# route\tlabel\tscreens
drawer\tNavigation\t
sign_in\t-\tsign_in.instance
home\tHome\tshell.home
runs\tRuns\truns.list
""",
    PHONE_DIR + "/mod.rs": 'const DESTINATIONS: &str = include_str!("destinations.tsv");\n',
    TOUR_DIR + "/shell.json": json.dumps({"part": "shell", "states": [
        {"screen": "sign_in.instance", "state": "empty"},
        {"screen": "shell.home", "state": "populated"},
        {"screen": "sign_in.instance", "state": "cutout"}]}),
    TOUR_DIR + "/runs.json": json.dumps({"part": "runs", "states": [
        {"screen": "runs.list", "state": "filtered"},
        {"screen": "runs.list", "state": "large_text"}],
        "unreached": [{"screen": "runs.list", "state": "second_brand", "why": "no second brand yet"}]}),
    TOUR_DIR + "/inbox.json": json.dumps({"part": "inbox", "states": [],
        "unreached": [{"screen": "inbox.feed", "state": "list", "why": "the feed is not on the phone shell yet"}]}),
    EXEMPTIONS: """# fixture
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

RUNS_PART = json.loads(FIXTURE[TOUR_DIR + "/runs.json"])


def with_runs_states(*extra):
    part = dict(RUNS_PART)
    part["states"] = RUNS_PART["states"] + [{"screen": s, "state": t} for s, t in extra]
    return json.dumps(part)


def self_test():
    inbox_line = "inbox\tInbox\tinbox.feed\n"
    cases = [
        ("a clean tree", {}, False, []),
        ("a missing state", {TOUR_DIR + "/shell.json": json.dumps({"part": "shell", "states": [
            {"screen": "sign_in.instance", "state": "empty"}, {"screen": "sign_in.instance", "state": "cutout"}]})},
         False, ["state shell.home.populated is in screens.yaml but no tour part draws or declares it"]),
        ("an extra state", {TOUR_DIR + "/runs.json": with_runs_states(("runs.list", "empty"))}, False,
         ["state runs.list.empty is declared (scripts/mobile/tour/runs.json states[2]) but screens.yaml does not name it"]),
        ("a screen with no destination though its feature has one",
         {SCREENS_YAML: FIXTURE[SCREENS_YAML] + """  - id: shell.feature_disabled
    feature: shell
    title: A feature the instance has disabled
    states:
      - { id: disabled, title: Disabled }
"""}, False,
         ["screen shell.feature_disabled has no destination in the phone shell (%s) though its feature has" % REGISTRY,
          "state shell.feature_disabled.disabled is in screens.yaml but no tour part draws or declares it"]),
        ("an extra destination", {REGISTRY: FIXTURE[REGISTRY] + "feed\tFeed\tinbox.other\n"}, False,
         ["the phone shell draws inbox.other (%s:6), which screens.yaml does not name" % REGISTRY]),
        ("a registry the shell does not read", {PHONE_DIR + "/mod.rs": "const DESTINATIONS: &str = \"\";\n"}, False,
         ["no source under %s reads the registry with %s" % (PHONE_DIR, INCLUDE)]),
        ("steps kept for a feature the shell does not draw yet",
         {TOUR_DIR + "/inbox.json": json.dumps({"part": "inbox", "states": [{"screen": "inbox.feed", "state": "list"}]})},
         False, []),
        ("an absent feature under --all-features", {}, True, ["feature inbox has no destination in the phone shell"]),
        ("a feature ported with no tour", {REGISTRY: FIXTURE[REGISTRY] + inbox_line,
                                            TOUR_DIR + "/inbox.json": json.dumps({"part": "inbox"})}, True,
         ["state inbox.feed.list is in screens.yaml but no tour part draws or declares it"]),
        ("a stale unnamed exemption", {EXEMPTIONS: FIXTURE[EXEMPTIONS] + "unnamed runs.list gone: no longer drawn\n"},
         False, ["stale exemption, matching nothing; delete it: unnamed runs.list gone (scripts/mobile/parity-exemptions.txt:4)"]),
        ("an exemption without a reason", {EXEMPTIONS: FIXTURE[EXEMPTIONS] + "not-drawn runs.list filtered:\n"},
         False, ["scripts/mobile/parity-exemptions.txt:4: an exemption needs a reason: not-drawn runs.list filtered:"]),
    ]
    failures = 0
    for name, changes, all_features, want in cases:
        root = fixture(changes)
        try:
            got, _notes = check_source(root, all_features)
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
          "(scripts/mobile/parity-exemptions.txt:3)"]),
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


def report(findings, what, notes=()):
    for note in notes:
        print("mobile parity (%s): note: %s" % (what, note))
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
        if not argv or argv[0] == "source" or argv == ["--all-features"]:
            flags = [a for a in argv if a != "source"]
            if flags not in ([], ["--all-features"]):
                raise SystemExit(2)
            findings, notes = check_source(REPO, flags == ["--all-features"])
            return report(findings, "source", notes)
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
    print("usage: parity.py [source] [--all-features] | manifest DIR [--only FEATURE,...] | --self-test", file=sys.stderr)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
