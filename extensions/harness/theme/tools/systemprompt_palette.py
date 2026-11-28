#!/usr/bin/env python3
"""Derives src/palettes/systemprompt.rs from the site's design tokens.

    python3 extensions/harness/theme/tools/systemprompt_palette.py          # print the Rust source
    python3 extensions/harness/theme/tools/systemprompt_palette.py --write  # rewrite the palette file

The tokens are read from storage/files/css/admin/01-tokens-primitives.css and
01-tokens-semantic.css; nothing is typed in by hand. Each OKLCH value is
converted to sRGB with the OKLab matrices, reducing chroma until the colour is
inside the sRGB gamut. color-mix(in oklch, ...) is evaluated in OKLCH, and a
mix with "transparent" is composited over its ground in gamma-encoded sRGB, as
a browser paints it.

The site declares a light scheme only. The dark palette is built from the same
ramp and the same hues: the dark end of the brand ramp for surfaces, the light
end for text.

The shell asks more of some tokens than the site does (every text level at
4.5:1 on every surface, control borders at 3:1). Where a token falls short,
its OKLCH lightness is stepped away from the ground, hue and chroma kept, until
it clears; "fit" below is that step. The script fails if any requirement the
theme tests assert is not met.
"""

import math
import re
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[3]
TOKENS = ROOT / "storage/files/css/admin"
TARGET = HERE.parent / "src/palettes/systemprompt.rs"
AA_TEXT = 4.5
AA_LARGE = 3.0
STEP = 0.004


def read_tokens():
    found = {}
    pattern = re.compile(r"--sp-([a-z0-9-]+):\s*oklch\(([\d.]+)\s+([\d.]+)\s+([\d.]+)\)\s*;")
    for name in ("01-tokens-primitives.css", "01-tokens-semantic.css"):
        for match in pattern.finditer((TOKENS / name).read_text(encoding="utf-8")):
            found[match.group(1)] = tuple(float(match.group(i)) for i in (2, 3, 4))
    return found


TOKEN = read_tokens()


def token(name):
    return TOKEN[name]


def linear_srgb(lch):
    lightness, chroma, hue = lch
    a = chroma * math.cos(math.radians(hue))
    b = chroma * math.sin(math.radians(hue))
    l_ = (lightness + 0.3963377774 * a + 0.2158037573 * b) ** 3
    m_ = (lightness - 0.1055613458 * a - 0.0638541728 * b) ** 3
    s_ = (lightness - 0.0894841775 * a - 1.2914855480 * b) ** 3
    return (
        4.0767416621 * l_ - 3.3077115913 * m_ + 0.2309699292 * s_,
        -1.2684380046 * l_ + 2.6097574011 * m_ - 0.3413193965 * s_,
        -0.0041960863 * l_ - 0.7034186147 * m_ + 1.7076147010 * s_,
    )


def in_gamut(lch):
    return all(-0.0005 <= channel <= 1.0005 for channel in linear_srgb(lch))


def encode(channel):
    channel = min(1.0, max(0.0, channel))
    if channel <= 0.0031308:
        return 12.92 * channel
    return 1.055 * channel ** (1 / 2.4) - 0.055


def rgb(lch):
    """OKLCH to 8-bit sRGB, chroma reduced until the colour is in gamut."""
    lightness, chroma, hue = lch
    if not in_gamut(lch):
        low, high = 0.0, chroma
        for _ in range(40):
            middle = (low + high) / 2
            if in_gamut((lightness, middle, hue)):
                low = middle
            else:
                high = middle
        chroma = low
    return tuple(round(encode(c) * 255) for c in linear_srgb((lightness, chroma, hue)))


def mix(first, share, second):
    """color-mix(in oklch, first share, second), share in 0..1."""
    hue_a, hue_b = first[2], second[2]
    if first[1] == 0:
        hue_a = hue_b
    if second[1] == 0:
        hue_b = hue_a
    delta = (hue_b - hue_a + 180) % 360 - 180
    rest = 1 - share
    return (
        first[0] * share + second[0] * rest,
        first[1] * share + second[1] * rest,
        (hue_a + delta * rest) % 360,
    )


def over(top, alpha, ground):
    return tuple(round(t * alpha + g * (1 - alpha)) for t, g in zip(top, ground))


def tint(lch, alpha, ground):
    """color-mix(in oklch, colour alpha, transparent) painted on a ground."""
    return over(rgb(lch), alpha, ground)


def luminance(color):
    def channel(byte):
        value = byte / 255
        return value / 12.92 if value <= 0.04045 else ((value + 0.055) / 1.055) ** 2.4

    red, green, blue = (channel(byte) for byte in color)
    return 0.2126 * red + 0.7152 * green + 0.0722 * blue


def contrast(first, second):
    a, b = luminance(first), luminance(second)
    light, dark = max(a, b), min(a, b)
    return (light + 0.05) / (dark + 0.05)


def fit(lch, grounds, minimum, direction):
    """Step lightness (direction -1 darker, +1 lighter) until every ground clears."""
    lightness, chroma, hue = lch
    while min(contrast(rgb((lightness, chroma, hue)), ground) for ground in grounds) < minimum:
        lightness += direction * STEP
        if not 0.0 <= lightness <= 1.0:
            raise SystemExit(f"no lightness of {lch} reaches {minimum}:1")
    return rgb((lightness, chroma, hue))


BLACK = token("primitive-black")
WHITE = rgb(token("primitive-white"))
ACCENT = token("primitive-accent-red")
ACCENT_TEXT = token("accent-text")
ACCENT_FILL = token("accent-fill")
TONES = {
    "success": ("primitive-green-500", "success-strong", "primitive-green-400", 0.14),
    "warning": ("primitive-amber-500", "warning-strong", "primitive-amber-400", 0.14),
    "danger": ("primitive-red-500", "danger-strong", "primitive-red-400", 0.12),
    "info": ("primitive-blue-500", "info-strong", "primitive-blue-400", 0.12),
}
# Syntax hues come from the site's accent primitives; lightness is fitted.
SYNTAX_HUES = {
    "keyword": "primitive-accent-purple",
    "string": "primitive-green-500",
    "function": "primitive-blue-500",
    "type_name": "primitive-accent-cyan",
    "number": "primitive-amber-400",
    "constant": "primitive-amber-400",
    "property": "primitive-accent-pink",
    "tag": "primitive-blue-500",
    "attribute": "primitive-accent-pink",
}
SYNTAX_ORDER = (
    "keyword", "string", "comment", "function", "type_name", "number", "constant",
    "operator", "punctuation", "variable", "property", "tag", "attribute",
)


def build(dark):
    brand = lambda step: token(f"primitive-brand-{step}")
    away = 1 if dark else -1
    if dark:
        surface = {
            "app": rgb(brand(700)),
            "panel": rgb(brand(800)),
            "raised": rgb(brand(600)),
            "sunken": rgb(brand(900)),
            "hover": rgb(mix(brand(600), 0.7, brand(500))),
            "active": rgb(mix(brand(600), 0.4, brand(500))),
        }
        ground = surface["app"]
        subtle = tint(ACCENT, 0.18, ground)
        text_seed = {"primary": brand(50), "secondary": brand(200), "muted": brand(300)}
        disabled = rgb(brand(400))
        accent_text = mix(ACCENT, 0.6, token("primitive-white"))
        border_seed = brand(500)
        hairline = tint(brand(50), 0.10, ground)
    else:
        surface = {
            "app": rgb(brand(100)),
            "panel": rgb(brand(50)),
            "raised": WHITE,
            "sunken": rgb(brand(50)),
            "hover": rgb(brand(200)),
            "active": rgb(mix(brand(200), 0.5, brand(300))),
        }
        ground = WHITE
        subtle = tint(ACCENT, 0.10, ground)
        text_seed = {
            "primary": brand(700),
            "secondary": brand(500),
            "muted": token("text-tertiary"),
        }
        disabled = rgb(brand(300))
        accent_text = ACCENT_TEXT
        border_seed = brand(300)
        hairline = tint(brand(700), 0.08, ground)
    surface["selected"] = subtle
    text_grounds = [surface[k] for k in ("app", "panel", "raised", "sunken", "hover", "selected")]

    status = {}
    for name, (fill, strong, bright, share) in TONES.items():
        background = tint(token(fill), share, ground)
        solid = token(strong)
        while contrast(rgb(solid), WHITE) < AA_TEXT:
            solid = (solid[0] - STEP, solid[1], solid[2])
        status[name] = {
            "seed": token(bright) if dark else token(strong),
            "bg": background,
            "border": tint(token(fill), 0.38, ground),
            "solid": rgb(solid),
            "on_solid": WHITE,
        }
    diff_added = status["success"]["bg"]
    diff_removed = status["danger"]["bg"]
    diff_hunk = surface["hover"] if dark else rgb(brand(50))
    for name, entry in status.items():
        entry["fg"] = fit(entry.pop("seed"), text_grounds + [entry["bg"]], AA_TEXT, away)

    body_grounds = text_grounds + [diff_added, diff_removed, diff_hunk]
    text = {level: fit(seed, body_grounds, AA_TEXT, away) for level, seed in text_seed.items()}
    text["accent"] = fit(accent_text, text_grounds, AA_TEXT, away)

    on_accent = rgb(brand(50))
    fills = [ACCENT_FILL, mix(ACCENT_FILL, 0.88, BLACK), mix(ACCENT_FILL, 0.76, BLACK)]
    accent = [fit(fill, [on_accent], AA_TEXT, -1) for fill in fills]

    frame = [surface[k] for k in ("app", "panel", "raised", "sunken")]
    code_grounds = [surface["sunken"], surface["raised"], diff_added, diff_removed]
    syntax = {
        "comment": text["muted"],
        "operator": text["secondary"],
        "punctuation": text["secondary"],
        "variable": text["primary"],
    }
    for name, source in SYNTAX_HUES.items():
        syntax[name] = fit(token(source), code_grounds, AA_TEXT, away)
    syntax["comment"] = fit(text_seed["muted"], code_grounds, AA_TEXT, away)

    palette = {
        "dark": dark,
        "surface": surface,
        "text": text | {"disabled": disabled, "on_accent": on_accent},
        "border": {
            "subtle": hairline,
            "strong": fit(border_seed, frame, AA_LARGE, away),
            "divider": hairline,
            "focus": fit(ACCENT, frame, AA_LARGE, away),
        },
        "accent": {"base": accent[0], "hover": accent[1], "active": accent[2], "subtle": subtle},
        "status": status,
        "diff": {
            "added_bg": diff_added,
            "removed_bg": diff_removed,
            "added_fg": fit(
                token(TONES["success"][2 if dark else 1]), [diff_added], AA_TEXT, away
            ),
            "removed_fg": fit(
                token(TONES["danger"][2 if dark else 1]), [diff_removed], AA_TEXT, away
            ),
            "hunk_bg": diff_hunk,
        },
        "syntax": syntax,
        "selection": (rgb(ACCENT), 0.35 if dark else 0.22),
        "scrollbar": (text["primary"], 0.25 if dark else 0.28),
        "overlay": ((0, 0, 0), 0.55 if dark else 0.32),
    }
    verify(palette)
    return palette


def verify(p):
    name = "dark" if p["dark"] else "light"
    surface, text = p["surface"], p["text"]
    text_grounds = {k: surface[k] for k in ("app", "panel", "raised", "sunken", "hover", "selected")}
    checks = []

    def need(what, foreground, background, minimum):
        checks.append((contrast(foreground, background), minimum, what))

    for ground, color in text_grounds.items():
        for level in ("primary", "secondary", "muted", "accent"):
            need(f"text.{level} on {ground}", text[level], color, AA_TEXT)
    tones = dict(p["status"])
    tones["neutral"] = {
        "fg": text["secondary"], "bg": surface["hover"],
        "solid": text["secondary"], "on_solid": surface["raised"],
    }
    tones["accent"] = {
        "fg": text["accent"], "bg": p["accent"]["subtle"],
        "solid": p["accent"]["base"], "on_solid": text["on_accent"],
    }
    for tone, colors in tones.items():
        need(f"{tone} fg on its bg", colors["fg"], colors["bg"], AA_TEXT)
        need(f"{tone} on_solid on solid", colors["on_solid"], colors["solid"], AA_TEXT)
        for ground, color in text_grounds.items():
            need(f"{tone} fg on {ground}", colors["fg"], color, AA_TEXT)
    for state in ("base", "hover", "active"):
        need(f"on_accent on accent.{state}", text["on_accent"], p["accent"][state], AA_TEXT)
    for ground in ("app", "panel", "raised", "sunken"):
        need(f"focus ring on {ground}", p["border"]["focus"], surface[ground], AA_LARGE)
        need(f"control border on {ground}", p["border"]["strong"], surface[ground], AA_LARGE)
    diff = p["diff"]
    code = {
        "sunken": surface["sunken"], "raised": surface["raised"],
        "diff added": diff["added_bg"], "diff removed": diff["removed_bg"],
    }
    for syntax_name, color in p["syntax"].items():
        for ground, background in code.items():
            need(f"syntax.{syntax_name} on {ground}", color, background, AA_TEXT)
    for ground in ("added_bg", "removed_bg", "hunk_bg"):
        for level in ("primary", "secondary", "muted"):
            need(f"text.{level} on diff {ground}", text[level], diff[ground], AA_TEXT)
    need("added sign", diff["added_fg"], diff["added_bg"], AA_TEXT)
    need("removed sign", diff["removed_fg"], diff["removed_bg"], AA_TEXT)

    failed = [f"{name}: {what} is {ratio:.2f}:1, needs {minimum}" for ratio, minimum, what in checks if ratio < minimum]
    if failed:
        raise SystemExit("\n".join(failed))
    lowest = min(checks)
    print(f"{name}: {len(checks)} contrast requirements met; lowest {lowest[0]:.2f}:1 ({lowest[2]})", file=sys.stderr)


def c(color):
    return "c(0x{:02X}, 0x{:02X}, 0x{:02X})".format(*color)


def block(type_name, field, entries):
    lines = [f"    {field}: {type_name} {{"]
    lines += [f"        {key}: {value}," for key, value in entries]
    lines.append("    },")
    return lines


def render(const, p):
    surface = [(k, c(p["surface"][k])) for k in ("app", "panel", "raised", "sunken", "hover", "active", "selected")]
    surface.append(("overlay", f"{c(p['overlay'][0])}.with_alpha({p['overlay'][1]})"))
    lines = [f"pub(crate) const {const}: Palette = Palette {{", f"    dark: {str(p['dark']).lower()},"]
    lines += block("Surfaces", "surface", surface)
    lines += block("TextColors", "text", [(k, c(p["text"][k])) for k in ("primary", "secondary", "muted", "disabled", "on_accent", "accent")])
    lines += block("Borders", "border", [(k, c(p["border"][k])) for k in ("subtle", "strong", "divider", "focus")])
    lines += block("Accent", "accent", [(k, c(p["accent"][k])) for k in ("base", "hover", "active", "subtle")])
    for tone in ("success", "warning", "danger", "info"):
        lines += block("StatusColors", tone, [(k, c(p["status"][tone][k])) for k in ("fg", "bg", "border", "solid", "on_solid")])
    lines += block("DiffColors", "diff", [(k, c(p["diff"][k])) for k in ("added_bg", "removed_bg", "added_fg", "removed_fg", "hunk_bg")])
    lines += block("SyntaxPalette", "syntax", [(k, c(p["syntax"][k])) for k in SYNTAX_ORDER])
    lines.append(f"    selection: {c(p['selection'][0])}.with_alpha({p['selection'][1]}),")
    lines.append(f"    scrollbar: {c(p['scrollbar'][0])}.with_alpha({p['scrollbar'][1]}),")
    lines.append("};")
    return "\n".join(lines)


HEADER = """//! The systemprompt palettes: the site's warm neutrals with its red accent.
//!
//! Generated by `tools/systemprompt_palette.py` from the site's design tokens
//! (`storage/files/css/admin/01-tokens-primitives.css` and
//! `01-tokens-semantic.css`): OKLCH converted to sRGB, tints composited over
//! their ground, and lightness fitted where the shell asks for more contrast
//! than the site does. The site has a light scheme only; the dark palette is
//! built from the same ramp and hues. Change the tokens or the script and run
//! it again instead of editing a value here.

use crate::tokens::{
    Accent, Borders, DiffColors, Palette, StatusColors, Surfaces, SyntaxPalette, TextColors,
};

use super::c;
"""


def main():
    source = "\n\n".join([HEADER.rstrip("\n"), render("SYSTEMPROMPT_LIGHT", build(False)), render("SYSTEMPROMPT_DARK", build(True))]) + "\n"
    if "--write" in sys.argv[1:]:
        TARGET.write_text(source, encoding="utf-8", newline="\n")
        print(f"wrote {TARGET.relative_to(ROOT)}", file=sys.stderr)
    else:
        sys.stdout.write(source)


if __name__ == "__main__":
    main()
