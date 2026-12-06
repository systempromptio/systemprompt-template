//! The script every viewer pane runs before its page.
//!
//! It ports dynwork's `drive/frames.ts` observer, `views/drive/marks.ts`
//! and `views/drive/spot.ts`: it reports the heading being read, the scroll,
//! where each comment mark sits, a mark clicked, a press, Escape and a pick (a
//! selection or a click in a numbered block), and hands a live page's own
//! messages to the host. The marker numbers a page's blocks and wraps each open
//! thread's quote; the restorer puts a page loaded again where the reader left
//! it.
//!
//! Each report goes through the web view's `ipc` channel and is read by
//! [`super::report::parse`]; a page's scripts can reach that channel too, so
//! nothing reported is trusted past those bounds.

use super::policy::{FARTHEST, MAX_BLOCKS, MAX_MARKS, MAX_QUOTE};

pub use super::marker::{MarkThread, marker};

pub const BLOCK_ATTRIBUTE: &str = "data-dynwork-block";

pub const MARK_ATTRIBUTE: &str = "data-dynwork-comment";

// Why: what a click on a page does on its own, so it picks nothing.
pub const CONTROLS: &str = "a, area, button, input, select, textarea, label, summary, option, \
     video, audio, [contenteditable=''], [contenteditable='true'], [onclick], [role=button], \
     [role=link], [role=checkbox], [role=switch], [role=tab], [role=menuitem], [role=option], \
     [role=slider]";

#[must_use]
pub fn observer() -> String {
    format!(
        r#"(() => {{
  const ipc = window.ipc;
  if (!ipc || typeof ipc.postMessage !== "function") return;
  const send = (text) => ipc.postMessage(text);
  addEventListener("message", (event) => {{
    const data = event.data;
    if (event.source !== window || !data || typeof data !== "object") return;
    if (data.jsonrpc === "2.0" || typeof data.governance === "string") send(JSON.stringify(data));
  }});
  const reading = (tops, height) => {{
    if (tops.length === 0) return -1;
    let at = 0;
    tops.forEach((top, index) => {{ if (top <= height / 3) at = index; }});
    return at;
  }};
  const within = (v) => Math.max(-{far}, Math.min({far}, Math.round(v)));
  const size = (v) => Math.max(0, Math.min({far}, Math.round(v)));
  const state = {{ last: undefined, marks: "[]", scroll: "0,0", frame: 0 }};
  const read = () => {{
    state.frame = 0;
    const page = document.scrollingElement || document.documentElement;
    if (page) {{
      const x = within(page.scrollLeft), y = within(page.scrollTop), at = x + "," + y;
      if (at !== state.scroll) {{ state.scroll = at; send(JSON.stringify({{ kind: "scroll", x, y }})); }}
    }}
    const headings = [...document.querySelectorAll("h1[id], h2[id], h3[id], h4[id], h5[id], h6[id]")];
    const index = reading(headings.map((h) => h.getBoundingClientRect().top), innerHeight);
    const id = index < 0 ? undefined : headings[index].id;
    if (id !== undefined && id !== state.last) {{ state.last = id; send(JSON.stringify({{ kind: "heading", id }})); }}
    const items = [...document.querySelectorAll("mark[{mark}][id]")]
      .map((m) => ({{ id: m.getAttribute("{mark}"), top: within(m.getBoundingClientRect().top) }}))
      .filter((item) => item.id && item.id.length <= 256)
      .slice(0, {marks});
    const marks = JSON.stringify(items);
    if (marks === state.marks) return;
    state.marks = marks;
    send(JSON.stringify({{ kind: "marks", items }}));
  }};
  const later = () => {{ if (!state.frame) state.frame = requestAnimationFrame(read); }};
  addEventListener("scroll", later, {{ capture: true, passive: true }});
  addEventListener("resize", later);
  addEventListener("load", later);
  document.addEventListener("DOMContentLoaded", later);
  addEventListener("pointerdown", (e) => e.isTrusted && send(JSON.stringify({{ kind: "press" }})), true);
  addEventListener("keydown", (e) => e.isTrusted && e.key.toLowerCase() === "escape" && send(JSON.stringify({{ kind: "escape" }})), true);
{picks}  later();
}})()"#,
        far = FARTHEST,
        marks = MAX_MARKS,
        mark = MARK_ATTRIBUTE,
        picks = picks(),
    )
}

// Why: a selection or a click in a numbered block is a pick, a click on a
// mark names its thread; both are read in the page and reported.
fn picks() -> String {
    format!(
        r#"  const pick = (block, quote, at) => {{
    const index = Number(block.getAttribute("{block}"));
    if (!Number.isInteger(index) || index < 0 || index > {blocks}) return;
    const rect = {{ left: within(at.left), top: within(at.top), width: size(at.width), height: size(at.height) }};
    send(JSON.stringify(quote ? {{ kind: "pick", block: index, quote, rect }} : {{ kind: "pick", block: index, rect }}));
  }};
  const blockOf = (node) => (node instanceof Element ? node : node && node.parentElement)?.closest("[{block}]");
  const selected = () => {{
    const selection = document.getSelection();
    if (!selection || selection.isCollapsed || selection.rangeCount === 0) return false;
    const range = selection.getRangeAt(0);
    const block = blockOf(range.startContainer);
    if (!block) return true;
    const part = range.cloneRange();
    if (!block.contains(range.endContainer)) part.setEnd(block, block.childNodes.length);
    const quote = part.toString().replace(/\s+/g, " ").trim().slice(0, {quote}).replace(/[\uD800-\uDBFF]$/, "");
    if (quote) pick(block, quote, part.getBoundingClientRect());
    return true;
  }};
  document.addEventListener("click", (e) => {{
    if (!e.isTrusted || !(e.target instanceof Element)) return;
    if (e.target.closest({controls})) return;
    if (selected()) return;
    const id = e.target.closest("mark[{mark}]")?.getAttribute("{mark}");
    if (id) return send(JSON.stringify({{ kind: "mark", id }}));
    const block = e.target.closest("[{block}]");
    if (block) pick(block, undefined, block.getBoundingClientRect());
  }}, true);
"#,
        blocks = MAX_BLOCKS,
        quote = MAX_QUOTE,
        mark = MARK_ATTRIBUTE,
        block = BLOCK_ATTRIBUTE,
        controls = serde_json::to_string(CONTROLS).unwrap_or_default(),
    )
}

// Why: a page loaded again (a comment added, the marks toggled) is put where
// the reader left it, on parse and once more on load unless they moved;
// anything past the farthest makes no script.
#[must_use]
pub fn restorer(x: i64, y: i64) -> Option<String> {
    if x.abs() > FARTHEST || y.abs() > FARTHEST {
        return None;
    }
    Some(format!(
        r#"(() => {{
  const page = () => document.scrollingElement || document.documentElement;
  const set = {{ x: undefined, y: undefined }};
  const put = () => {{
    const el = page();
    if (!el) return;
    el.scrollTo({x}, {y});
    set.x = el.scrollLeft;
    set.y = el.scrollTop;
  }};
  if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", put, {{ once: true }});
  else put();
  addEventListener("load", () => {{
    const el = page();
    if (el && el.scrollLeft === set.x && el.scrollTop === set.y) put();
  }}, {{ once: true }});
}})()"#
    ))
}
