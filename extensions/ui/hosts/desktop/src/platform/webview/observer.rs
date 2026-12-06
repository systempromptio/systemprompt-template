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

use serde::Serialize;

use super::policy::{FARTHEST, MAX_BLOCKS, MAX_MARKS, MAX_QUOTE};

pub const BLOCK_ATTRIBUTE: &str = "data-dynwork-block";

pub const MARK_ATTRIBUTE: &str = "data-dynwork-comment";

// Why: what a click on a page does on its own, so it picks nothing.
pub const CONTROLS: &str = "a, area, button, input, select, textarea, label, summary, option, \
     video, audio, [contenteditable=''], [contenteditable='true'], [onclick], [role=button], \
     [role=link], [role=checkbox], [role=switch], [role=tab], [role=menuitem], [role=option], \
     [role=slider]";

// Why: the blocks a comment anchors to, and those of them that hold text.
const BLOCKS: &str = "h1, h2, h3, h4, h5, h6, p, li, table, tr, td, th";
const TEXTS: &str = "h1, h2, h3, h4, h5, h6, p, li";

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

/// One open thread to mark: the numbered block it sits in and its quote.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct MarkThread {
    pub id: String,
    pub block: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quote: Option<String>,
}

// Why: the blocks are numbered in reading order, a block that only wraps a
// text block of the same text giving way to it (a table cell its paragraph),
// so a pick names an opaque number the viewer maps back to its node.
#[must_use]
pub fn marker(threads: &[MarkThread]) -> String {
    let threads = serde_json::to_string(threads).unwrap_or_else(|_| "[]".to_owned());
    format!(
        r#"(() => {{
  const threads = {threads};
  const own = (el) => [...el.childNodes].filter((c) => !/^(UL|OL)$/.test(c.nodeName));
  const text = (el) => own(el).map((c) => c.textContent || "").join("");
  const same = (a, b) => a.replace(/\s+/g, " ").trim() === b.replace(/\s+/g, " ").trim();
  const blocks = [...document.body.querySelectorAll("{blocks}")].filter(
    (el) => ![...el.querySelectorAll("{texts}")].some((inner) => same(text(inner), text(el))),
  );
  blocks.forEach((el, index) => el.setAttribute("{block}", String(index)));
  const texts = (node) => node.nodeType === 3 ? [node]
    : /^(SCRIPT|STYLE|TEMPLATE|NOSCRIPT|TEXTAREA)$/.test(node.nodeName) ? []
    : [...node.childNodes].flatMap(texts);
  const wrap = (node, from, to, id) => {{
    const middle = from > 0 ? node.splitText(from) : node;
    if (to - from < middle.data.length) middle.splitText(to - from);
    const mark = document.createElement("mark");
    mark.setAttribute("{mark}", id);
    middle.parentNode.insertBefore(mark, middle);
    mark.append(middle);
    return mark;
  }};
  threads.forEach((thread) => {{
    const el = blocks[thread.block];
    if (!el) return;
    const nodes = own(el).flatMap(texts).filter((n) => /S/.test(n.data));
    let marks = [];
    if (thread.quote === undefined) {{
      marks = nodes.map((n) => wrap(n, 0, n.data.length, thread.id));
    }} else {{
      const node = nodes.find((n) => n.data.includes(thread.quote));
      if (node) {{
        const at = node.data.indexOf(thread.quote);
        marks = [wrap(node, at, at + thread.quote.length, thread.id)];
      }}
    }}
    if (marks[0]) marks[0].id = "dynwork-comment-" + thread.id;
  }});
  const style = document.createElement("style");
  style.textContent = "mark[{mark}]{{cursor:pointer}}";
  document.head.append(style);
}})()"#,
        blocks = BLOCKS,
        texts = TEXTS,
        block = BLOCK_ATTRIBUTE,
        mark = MARK_ATTRIBUTE,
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
