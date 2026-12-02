#!/usr/bin/env python3
"""Turn a colour seed into one colour theme in the declaration's scheme format.

  scripts/ui/theme-import.py                 every seed under themes/colour/_seeds
  scripts/ui/theme-import.py SEED.json ...   the named seeds
  scripts/ui/theme-import.py --check         measure the emitted themes only

A seed holds, per scheme, a ground (neutral), a text colour (ink), the
primary and second accent, four status colours, optional diff and weak-text
colours and a few syntax colours (see _seeds/). The importer derives every
role a scheme declares (surfaces, text, borders, accent with its fill and
text split, status, diff, syntax, selection, scrollbar) in OKLCH, moves each
foreground's lightness until it clears the contrast table core's validate
measures (WCAG 2, colours rounded to bytes as core rounds them), and writes
themes/colour/<id>.json. A theme still short after that is not written; the
script names it and exits 1. A seed with one scheme gets the other from the
same hues. It also writes ui-theme's src/colour_set.rs, the embedded list.
Standard library only.
"""

import json
import math
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
COLOUR = ROOT / "extensions/ui/themes/colour"
SEEDS = COLOUR / "_seeds"
SET_RS = ROOT / "extensions/ui/crates/ui-theme/src/colour_set.rs"

AA_TEXT = 4.5
AA_LARGE = 3.0
MARGIN = 0.08
L_STEP = 0.004

# ---- sRGB <-> OKLCH, matching core's color.rs ----------------------------


def srgb_decode(u):
    return u / 12.92 if u <= 0.04045 else ((u + 0.055) / 1.055) ** 2.4


def srgb_encode(v):
    v = min(max(v, 0.0), 1.0)
    return 12.92 * v if v <= 0.0031308 else 1.055 * v ** (1 / 2.4) - 0.055


def hex_to_oklch(text):
    text = text.lstrip("#")
    if len(text) in (3, 4):
        text = "".join(ch * 2 for ch in text)
    r, g, b = (srgb_decode(int(text[i : i + 2], 16) / 255) for i in (0, 2, 4))
    l_ = (0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b) ** (1 / 3)
    m_ = (0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b) ** (1 / 3)
    s_ = (0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b) ** (1 / 3)
    lab_l = 0.2104542553 * l_ + 0.7936177850 * m_ - 0.0040720468 * s_
    lab_a = 1.9779984951 * l_ - 2.4285922050 * m_ + 0.4505937099 * s_
    lab_b = 0.0259040371 * l_ + 0.7827717662 * m_ - 0.8086757660 * s_
    c = math.hypot(lab_a, lab_b)
    h = math.degrees(math.atan2(lab_b, lab_a)) % 360 if c > 1e-4 else 0.0
    return [lab_l, c if c > 1e-4 else 0.0, h]


def linear(o):
    lightness, chroma, hue = o
    a = chroma * math.cos(math.radians(hue))
    b = chroma * math.sin(math.radians(hue))
    lo = (lightness + 0.3963377774 * a + 0.2158037573 * b) ** 3
    me = (lightness - 0.1055613458 * a - 0.0638541728 * b) ** 3
    sh = (lightness - 0.0894841775 * a - 1.2914855480 * b) ** 3
    return [
        4.0767416621 * lo - 3.3077115913 * me + 0.2309699292 * sh,
        -1.2684380046 * lo + 2.6097574011 * me - 0.3413193965 * sh,
        -0.0041960863 * lo - 0.7034186147 * me + 1.7076147010 * sh,
    ]


def in_gamut(o):
    return all(-0.0005 <= ch <= 1.0005 for ch in linear(o))


def fit(o):
    if in_gamut(o):
        return o
    low, high = 0.0, o[1]
    for _ in range(40):
        mid = (low + high) / 2
        if in_gamut([o[0], mid, o[2]]):
            low = mid
        else:
            high = mid
    return [o[0], low, o[2]]


def to_bytes(o):
    return tuple(min(255, max(0, round(srgb_encode(ch) * 255))) for ch in linear(fit(o)))


def over(top, alpha, ground):
    return tuple(min(255, max(0, round(g * (1 - alpha) + t * alpha))) for t, g in zip(top, ground))


def luminance(rgb):
    r, g, b = (srgb_decode(v / 255) for v in rgb)
    return 0.2126 * r + 0.7152 * g + 0.0722 * b


def ratio(fg, bg):
    a, b = luminance(fg), luminance(bg)
    return (max(a, b) + 0.05) / (min(a, b) + 0.05)


def tidy(o):
    lightness, chroma, hue = o
    lightness = round(min(max(lightness, 0.0), 1.0), 4)
    chroma = round(max(chroma, 0.0), 4)
    hue = round(hue % 360, 4) if chroma > 0 else 0.0
    return [lightness, chroma, hue]


def mix(a, b, share):
    """color-mix(in oklch, a share, b), as core mixes."""
    ha, hb = a[2], b[2]
    if a[1] == 0:
        ha = hb
    if b[1] == 0:
        hb = ha
    delta = (hb - ha + 180) % 360 - 180
    rest = 1 - share
    return tidy([a[0] * share + b[0] * rest, a[1] * share + b[1] * rest, (ha + delta * rest) % 360])


def shade(o, dl, cap=None):
    c = o[1] if cap is None else min(o[1], cap)
    return tidy([o[0] + dl, c, o[2]])


# ---- the scheme -----------------------------------------------------------


def reach(o, grounds, need, dark):
    """Move o's lightness away from its grounds until it clears need on all."""
    out = tidy(o)
    step = L_STEP if dark else -L_STEP
    for _ in range(400):
        if min(ratio(to_bytes(out), g) for g in grounds) >= need + MARGIN:
            return out
        if 0.0 < out[0] + step < 1.0:
            out = tidy([out[0] + step, out[1], out[2]])
        else:
            out = tidy([out[0], out[1] * 0.8, out[2]])
            if out[1] < 0.002:
                return out
    return out


def on_fill(fill):
    """The text that reads on a fill, and the fill moved to carry it."""
    white = [1.0, 0.0, 0.0]
    ink = tidy([0.18, min(fill[1], 0.03), fill[2]])
    lifted = reach(fill, [to_bytes(white)], AA_TEXT, False)
    lowered = reach(fill, [to_bytes(ink)], AA_TEXT, True)
    if abs(lifted[0] - fill[0]) <= abs(lowered[0] - fill[0]):
        return white, lifted
    return ink, lowered


def lit(o, alpha=None):
    out = {"oklch": tidy(o)}
    if alpha is not None:
        out["alpha"] = alpha
    return out


def role(name, alpha=None):
    out = {"role": name}
    if alpha is not None:
        out["alpha"] = alpha
    return out


def scheme(seed, dark):
    get = lambda k, d=None: hex_to_oklch(seed[k]) if k in seed else d
    syn = {k: hex_to_oklch(v) for k, v in seed.get("syntax", {}).items()}
    ground = get("neutral")
    ink = get("ink")
    primary = get("primary")
    second = get("accent", primary)
    tone = {"success": get("success"), "warning": get("warning"), "danger": get("error"), "info": get("info")}
    cap = 0.045
    lift = 1 if dark else -1
    app = tidy([ground[0], min(ground[1], cap), ground[2]])
    if not dark:
        app = tidy([max(app[0], 0.9), app[1], app[2]])
    else:
        app = tidy([min(app[0], 0.32), app[1], app[2]])
    surface = {
        "app": app,
        "panel": shade(app, -0.012 if dark else -0.018, cap),
        "raised": shade(app, 0.035 if dark else min(0.025, 1 - app[0]), cap),
        "sunken": shade(app, -0.028, cap),
        "hover": shade(app, 0.065 * lift, cap),
        "active": shade(app, 0.1 * lift, cap),
        "selected": mix(primary, shade(app, 0.05 * lift, cap), 0.16 if dark else 0.12),
    }
    surface["raised"] = tidy(surface["raised"])
    sb = {k: to_bytes(v) for k, v in surface.items()}
    text_grounds = [sb[k] for k in ("app", "panel", "raised", "sunken", "hover", "selected")]
    frame_grounds = [sb[k] for k in ("app", "panel", "raised", "sunken")]

    diff_add = get("diff_add", tone["success"])
    diff_del = get("diff_delete", tone["danger"])
    bg_share = 0.16 if dark else 0.14
    diff = {
        "added_bg": mix(diff_add, app, bg_share),
        "removed_bg": mix(diff_del, app, bg_share),
        "hunk_bg": mix(tone["info"], app, 0.09),
    }
    db = {k: to_bytes(v) for k, v in diff.items()}
    subtle = mix(primary, app, 0.18 if dark else 0.12)
    selection_alpha = 0.22
    sel = over(to_bytes(primary), selection_alpha, sb["app"])
    body_grounds = text_grounds + list(db.values()) + [sel]

    primary_text = reach(ink, body_grounds + [to_bytes(surface["active"])], AA_TEXT, dark)
    weak = get("text_weak", mix(ink, app, 0.62))
    text = {
        "primary": primary_text,
        "secondary": reach(mix(ink, app, 0.8), body_grounds, AA_TEXT, dark),
        "muted": reach(weak, body_grounds, AA_TEXT, dark),
        "disabled": mix(ink, app, 0.42),
        "accent": reach(primary, text_grounds + [to_bytes(subtle), to_bytes(surface["active"])], AA_TEXT, dark),
    }
    on_accent, fill = on_fill(primary)
    ob = to_bytes(on_accent)
    toward = 1 if on_accent[0] < 0.5 else -1
    hover = reach(shade(fill, 0.035 * toward), [ob], AA_TEXT, toward > 0)
    active = reach(shade(fill, 0.07 * toward), [ob], AA_TEXT, toward > 0)
    base = reach(primary, frame_grounds, AA_LARGE, dark)
    focus = base
    text["on_accent"] = on_accent
    border = {
        "subtle": mix(ink, app, 0.13),
        "strong": reach(mix(ink, app, 0.42), frame_grounds, AA_LARGE, dark),
        "divider": mix(ink, app, 0.09),
        "focus": focus,
    }
    status = {}
    for name, colour in tone.items():
        bg = mix(colour, app, 0.14 if dark else 0.12)
        fg = reach(colour, text_grounds + [to_bytes(bg)], AA_TEXT, dark)
        on, solid = on_fill(colour)
        status[name] = {
            "fg": lit(fg),
            "bg": lit(bg),
            "border": lit(mix(colour, app, 0.4)),
            "solid": lit(solid),
            "on_solid": lit(on),
        }
    diff["added_fg"] = reach(tone["success"], [db["added_bg"]], AA_TEXT, dark)
    diff["removed_fg"] = reach(tone["danger"], [db["removed_bg"]], AA_TEXT, dark)
    code_grounds = [sb["sunken"], sb["raised"], db["added_bg"], db["removed_bg"]]
    pick = lambda *keys: next((syn[k] for k in keys if k in syn), None)
    fn = pick("primitive", "property") or primary
    syntax_seed = {
        "keyword": pick("keyword") or second,
        "string": pick("string") or tone["success"],
        "comment": pick("comment") or weak,
        "function": fn,
        "type_name": pick("type", "object", "primitive") or tone["warning"],
        "number": pick("constant") or tone["warning"],
        "constant": pick("constant") or tone["warning"],
        "operator": pick("operator", "keyword") or second,
        "punctuation": pick("punctuation") or mix(ink, app, 0.8),
        "variable": pick("variable") or ink,
        "property": pick("property", "primitive") or tone["info"],
        "tag": pick("keyword") or second,
        "attribute": pick("property", "constant") or tone["info"],
    }
    syntax = {k: lit(reach(v, code_grounds, AA_TEXT, dark)) for k, v in syntax_seed.items()}
    return {
        "surface": {**{k: lit(v) for k, v in surface.items()}, "overlay": lit([0, 0, 0], 0.55 if dark else 0.32)},
        "text": {k: lit(text[k]) for k in ("primary", "secondary", "muted", "disabled", "on_accent", "accent")},
        "icon": {k: role("text." + k) for k in ("primary", "secondary", "muted", "accent", "on_accent")},
        "border": {k: lit(v) for k, v in border.items()},
        "interaction": {
            "hover": role("text.primary", 0.06),
            "press": role("text.primary", 0.1),
            "selected": role("accent.base", 0.12),
            "disabled": role("text.disabled", 0.5),
        },
        "accent": {"base": lit(base), "hover": lit(hover), "active": lit(active), "subtle": lit(subtle), "fill": lit(fill)},
        "control": {
            "background": role("surface.raised"),
            "foreground": role("text.primary"),
            "border": role("border.strong"),
            "placeholder": role("text.muted"),
            "checked": role("border.focus"),
            "on_checked": role("text.on_accent"),
            "thumb": role("surface.raised"),
        },
        "status": status,
        "diff": {k: lit(diff[k]) for k in ("added_bg", "removed_bg", "added_fg", "removed_fg", "hunk_bg")},
        "syntax": syntax,
        "selection": {"background": {"oklch": tidy(primary), "alpha": selection_alpha}},
        "scrollbar": {
            "thumb": {"oklch": tidy(ink), "alpha": 0.28},
            "thumb_hover": {"oklch": tidy(ink), "alpha": 0.43},
            "track": {"oklch": [0, 0, 0], "alpha": 0},
        },
    }


def mirror(seed, to_dark):
    """The other scheme from the same hues: ground and ink trade lightness."""
    out = {}
    for key, value in seed.items():
        if key == "syntax":
            out[key] = {k: flip_hex(v, to_dark, 0.72 if to_dark else 0.45) for k, v in value.items()}
        elif key == "neutral":
            out[key] = flip_hex(value, to_dark, 0.2 if to_dark else 0.975, 0.02)
        elif key in ("ink", "text_weak"):
            out[key] = flip_hex(value, to_dark, 0.92 if to_dark else 0.25, 0.02)
        else:
            out[key] = flip_hex(value, to_dark, 0.72 if to_dark else 0.5)
    return out


def flip_hex(text, to_dark, lightness, cap=None):
    o = hex_to_oklch(text)
    c = o[1] if cap is None else min(o[1], cap)
    r, g, b = to_bytes([lightness, c, o[2]])
    return f"#{r:02x}{g:02x}{b:02x}"


# ---- the measurement core's validate makes --------------------------------


def resolve_scheme(s):
    flat = {}
    for group, values in s.items():
        if group == "status":
            for tone, roles in values.items():
                for k, v in roles.items():
                    flat[f"status.{tone}.{k}"] = v
        else:
            for k, v in values.items():
                flat[f"{group}.{k}"] = v

    def colour(name, seen=()):
        v = flat[name]
        if "role" in v:
            rgb, _ = colour(v["role"], seen + (name,))
            return rgb, v.get("alpha", 1.0)
        return to_bytes(v["oklch"]), v.get("alpha", 1.0)

    app = colour("surface.app")[0]

    def paint(name):
        rgb, alpha = colour(name)
        return rgb if alpha >= 1 else over(rgb, alpha, app)

    return paint


def pairs():
    text_grounds = [f"surface.{k}" for k in ("app", "panel", "raised", "sunken", "hover", "selected")]
    frame = [f"surface.{k}" for k in ("app", "panel", "raised", "sunken")]
    out = []
    for g in text_grounds:
        for t in ("primary", "secondary", "muted", "accent"):
            out.append((f"text.{t}", g, AA_TEXT))
    for tone in ("success", "warning", "danger", "info"):
        out.append((f"status.{tone}.fg", f"status.{tone}.bg", AA_TEXT))
        out.append((f"status.{tone}.on_solid", f"status.{tone}.solid", AA_TEXT))
        for g in text_grounds:
            out.append((f"status.{tone}.fg", g, AA_TEXT))
    out.append(("text.accent", "accent.subtle", AA_TEXT))
    for f in ("fill", "hover", "active"):
        out.append(("text.on_accent", f"accent.{f}", AA_TEXT))
    for g in frame:
        for fg in ("border.focus", "border.strong", "control.border", "control.checked", "accent.base"):
            out.append((fg, g, AA_LARGE))
        for i in ("primary", "secondary", "muted", "accent"):
            out.append((f"icon.{i}", g, AA_LARGE))
    out.append(("icon.on_accent", "accent.fill", AA_LARGE))
    out.append(("control.foreground", "control.background", AA_TEXT))
    out.append(("control.placeholder", "control.background", AA_TEXT))
    out.append(("control.on_checked", "control.checked", AA_LARGE))
    syn = ("keyword", "string", "comment", "function", "type_name", "number", "constant", "operator",
           "punctuation", "variable", "property", "tag", "attribute")
    for k in syn:
        for g in ("surface.sunken", "surface.raised", "diff.added_bg", "diff.removed_bg"):
            out.append((f"syntax.{k}", g, AA_TEXT))
    for g in ("diff.added_bg", "diff.removed_bg", "diff.hunk_bg"):
        for t in ("primary", "secondary", "muted"):
            out.append((f"text.{t}", g, AA_TEXT))
    out.append(("diff.added_fg", "diff.added_bg", AA_TEXT))
    out.append(("diff.removed_fg", "diff.removed_bg", AA_TEXT))
    out.append(("text.primary", "selection.background", AA_TEXT))
    for t in ("primary", "accent"):
        out.append((f"text.{t}", "surface.active", AA_LARGE))
    return out


def measure(theme):
    """Shortfalls, and the three summary minimums the report names."""
    short, summary = [], {}
    for name in ("light", "dark"):
        paint = resolve_scheme(theme["schemes"][name])
        lows = {"body": 99.0, "muted": 99.0, "on_accent": 99.0}
        for fg, bg, need in pairs():
            r = ratio(paint(fg), paint(bg))
            if r < need:
                short.append(f"{name}: {fg} on {bg} is {r:.2f}:1, needs {need}")
            if fg == "text.primary" and bg.startswith("surface.") and bg != "surface.active":
                lows["body"] = min(lows["body"], r)
            if fg == "text.muted":
                lows["muted"] = min(lows["muted"], r)
            if fg == "text.on_accent":
                lows["on_accent"] = min(lows["on_accent"], r)
        summary[name] = lows
    return short, summary


# ---- driving --------------------------------------------------------------


def build(seed):
    light, dark = seed.get("light"), seed.get("dark")
    if light is None:
        light = mirror(dark, False)
    if dark is None:
        dark = mirror(light, True)
    return {
        "id": seed["id"],
        "name": seed["name"],
        "schemes": {"light": scheme(light, False), "dark": scheme(dark, True)},
    }


def write_set(ids):
    lines = [
        "//! The colour themes ui-theme embeds. Generated by scripts/ui/theme-import.py",
        "//! from extensions/ui/themes/colour; do not edit.",
        "",
        "pub(crate) const SET: &[(&str, &str, &str)] = &[",
    ]
    for theme_id, name in ids:
        lines.append(f'    ("{theme_id}", "{name}", include_str!("../../../themes/colour/{theme_id}.json")),')
    lines.append("];")
    SET_RS.write_text("\n".join(lines) + "\n")


def main(argv):
    check_only = "--check" in argv
    named = [Path(a) for a in argv if not a.startswith("--")]
    failed = []
    if check_only:
        for path in sorted(p for p in COLOUR.glob("*.json")):
            short, summary = measure(json.loads(path.read_text()))
            print(f"{path.stem}: {fmt(summary)}")
            if short:
                failed.append(path.stem)
                print("\n".join("  " + s for s in short))
        return 1 if failed else 0
    seeds = named or sorted(SEEDS.glob("*.json"))
    for path in seeds:
        seed = json.loads(path.read_text())
        theme = build(seed)
        short, summary = measure(theme)
        target = COLOUR / f"{seed['id']}.json"
        if short:
            failed.append(seed["id"])
            if target.exists():
                target.unlink()
            print(f"{seed['id']}: NOT EMITTED")
            print("\n".join("  " + s for s in short))
            continue
        target.write_text(json.dumps(theme, indent=1) + "\n")
        print(f"{seed['id']}: {fmt(summary)}")
    emitted = []
    for path in sorted(COLOUR.glob("*.json")):
        emitted.append((path.stem, json.loads(path.read_text())["name"]))
    write_set(emitted)
    return 1 if failed else 0


def fmt(summary):
    return "  ".join(
        f"{name} body {s['body']:.2f} muted {s['muted']:.2f} on-accent {s['on_accent']:.2f}"
        for name, s in summary.items()
    )


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
