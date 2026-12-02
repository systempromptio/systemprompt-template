#!/usr/bin/env bash
# 31-signin.handoff.setup.sh: the browser half of the hand-off. The app's
# "Open the browser" sends the person to the instance's sign-in page, which
# the walk (driving the app's window alone) cannot see; this captures that
# page outside the app, in a headless Chromium on this host (Playwright's
# headless shell), at the window size the segment uses.
set -euo pipefail
instance="${HARNESS_WALK_INSTANCE:?the walk names its instance}"
out="${WALK_CAPTURES:?the walk names its captures folder}/31-signin.handoff"
mkdir -p "$out"
shell="$(ls -d "$HOME"/.cache/ms-playwright/chromium_headless_shell-*/*/headless_shell 2>/dev/null | sort -V | tail -n 1)"
[ -n "$shell" ] || { echo "31-signin.handoff.setup.sh: no headless Chromium under ~/.cache/ms-playwright" >&2; exit 1; }
"$shell" --no-sandbox --hide-scrollbars --window-size=1000,750 --virtual-time-budget=4000 \
    --screenshot="$out/05-browser-page.png" "$instance/admin/login" >/dev/null 2>&1
[ -s "$out/05-browser-page.png" ] || { echo "31-signin.handoff.setup.sh: the sign-in page was not captured" >&2; exit 1; }
echo "captured $instance/admin/login outside the app with $shell"
