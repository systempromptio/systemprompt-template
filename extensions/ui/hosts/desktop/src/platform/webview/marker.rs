//! The script that marks a page's open comment threads and numbers its
//! blocks (dynwork `views/drive/marks.ts`, and the page index of
//! `views/drive/outline.ts`), and the one that goes to a heading.
//!
//! The page's blocks are matched to the document's nodes by their text in
//! reading order, as dynwork's `matchNodes` does; each matched block carries
//! the node's place in the host's list as an opaque number, so a pick names
//! only a node the host gave the page. A thread's quote is found in its
//! block's text across the page's own tags and spaces and wrapped piece by
//! piece; two threads on one text nest. Marks hidden number and mark nothing.
//! Every heading gets an id, unique in the page, so the observer reports the
//! heading being read. Run again, the script first takes its own marks out.

use serde::Serialize;

use super::observer::{BLOCK_ATTRIBUTE, MARK_ATTRIBUTE};

const BLOCKS: &str = "h1, h2, h3, h4, h5, h6, p, li, table, tr, td, th";
const TEXTS: &str = "h1, h2, h3, h4, h5, h6, p, li";
const HEADINGS: &str = "h1, h2, h3, h4, h5, h6";

/// One open thread to mark: the place of its node in the host's list and
/// its quote.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct MarkThread {
    pub id: String,
    pub block: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quote: Option<String>,
}

const SHARED: &str = r#"
  const say = (n) => n.nodeName === "BR" ? " " : n.nodeType === 3 ? n.data
    : n.nodeType === 1 ? [...n.childNodes].map(say).join("") : "";
  const squash = (s) => s.replace(/\s+/g, " ").trim();
"#;

const MARKER: &str = r#"(() => {
  const nodes = __NODES__;
  const threads = __THREADS__;
  const shown = __SHOWN__;
__SHARED__
  document.querySelectorAll("mark[__MARK__]").forEach((m) => m.replaceWith(...m.childNodes));
  document.querySelectorAll("[__BLOCK__]").forEach((el) => el.removeAttribute("__BLOCK__"));
  document.body.normalize();
  const used = new Set([...document.querySelectorAll("[id]")].map((el) => el.id));
  document.querySelectorAll("__HEADINGS__").forEach((h) => {
    if (h.id) return;
    const words = squash(say(h));
    if (!words) return;
    const base = words.normalize("NFD").replace(/[\u0300-\u036f]/g, "").toLowerCase()
      .replace(/[^\p{L}\p{N}]+/gu, "-").replace(/^-+|-+$/g, "") || "heading";
    let id = base, n = 1;
    while (used.has(id)) { n += 1; id = base + "-" + n; }
    used.add(id);
    h.id = id;
  });
  const done = () => dispatchEvent(new Event("resize"));
  if (!shown) return done();
  const own = (el) => [...el.childNodes].filter((c) => !/^(UL|OL)$/.test(c.nodeName));
  const text = (el) => own(el).map((c) => c.textContent || "").join("");
  const same = (a, b) => squash(a) === squash(b);
  const plain = (s) => s.replace(/^\s*(?:#{1,6}\s+|[-*+]\s+|\d+[.)]\s+|>\s*|\|\s*)/, "")
    .replace(/!?\[([^\]]*)\]\([^)]*\)/g, "$1").replace(/[*_`~|\\]/g, " ");
  const keyOf = (s) => s.normalize("NFC").toLowerCase().replace(/[^\p{L}\p{N}]/gu, "");
  const keys = nodes.map((n) => {
    const cut = n.endsWith("\u2026");
    const body = cut ? n.slice(0, -1) : n;
    return { keys: [keyOf(plain(body)), keyOf(body)], cut };
  });
  const fits = (k, key) => k.keys.includes(key) || (k.cut && k.keys.some((p) => p && key.startsWith(p)));
  const elements = [...document.body.querySelectorAll("__BLOCKS__")].filter(
    (el) => ![...el.querySelectorAll("__TEXTS__")].some((inner) => same(text(inner), text(el))),
  );
  let from = 0;
  const matched = elements.map((el) => {
    const key = keyOf(text(el));
    if (!key) return -1;
    const at = keys.findIndex((k, i) => i >= from && fits(k, key));
    if (at < 0) return -1;
    from = at + 1;
    return at;
  });
  elements.forEach((el, i) => { if (matched[i] >= 0) el.setAttribute("__BLOCK__", String(matched[i])); });
  const hidden = /^(SCRIPT|STYLE|TEMPLATE|NOSCRIPT|TEXTAREA)$/;
  const tabular = /^(TABLE|THEAD|TBODY|TFOOT|TR|COLGROUP)$/;
  const texts = (node) => node.nodeType === 3 ? (tabular.test(node.parentNode ? node.parentNode.nodeName : "") ? [] : [node])
    : hidden.test(node.nodeName) ? [] : [...node.childNodes].flatMap(texts);
  const whole = (el) => own(el).flatMap(texts).filter((t) => /\S/.test(t.data))
    .map((t) => ({ text: t, from: 0, to: t.data.length }));
  const quoted = (el, quote) => {
    const wanted = squash(quote);
    if (!wanted) return [];
    const read = own(el).flatMap(texts)
      .flatMap((t) => [...t.data].map((c, offset) => ({ c: /\s/.test(c) ? " " : c, t, offset })));
    const chars = read.filter((item, i) => item.c !== " " || !read[i - 1] || read[i - 1].c !== " ");
    const at = chars.map((item) => item.c).join("").indexOf(wanted);
    if (at < 0) return [];
    const span = chars.slice(at, at + [...wanted].length);
    return [...new Set(span.map((item) => item.t))].flatMap((t) => {
      const offsets = span.filter((item) => item.t === t).map((item) => item.offset);
      const piece = { text: t, from: Math.min(...offsets), to: Math.max(...offsets) + 1 };
      return /\S/.test(t.data.slice(piece.from, piece.to)) ? [piece] : [];
    });
  };
  const wrap = (piece, id) => {
    const middle = piece.from > 0 ? piece.text.splitText(piece.from) : piece.text;
    if (piece.to - piece.from < middle.data.length) middle.splitText(piece.to - piece.from);
    const mark = document.createElement("mark");
    mark.setAttribute("__MARK__", id);
    middle.parentNode.insertBefore(mark, middle);
    mark.append(middle);
    return mark;
  };
  let any = false;
  threads.forEach((thread) => {
    const el = elements[matched.indexOf(thread.block)];
    if (!el) return;
    const pieces = thread.quote === undefined ? whole(el) : quoted(el, thread.quote);
    const marks = pieces.map((piece) => wrap(piece, thread.id));
    if (!marks[0]) return;
    marks[0].id = "dynwork-comment-" + thread.id;
    any = true;
  });
  if (any && !document.getElementById("dynwork-marks-look")) {
    const style = document.createElement("style");
    style.id = "dynwork-marks-look";
    style.textContent = "mark[__MARK__]{cursor:pointer}";
    document.head.append(style);
  }
  done();
})()"#;

const JUMP: &str = r#"(() => {
__SHARED__
  const wanted = __TEXT__;
  const nth = __NTH__;
  const at = __AT__;
  const all = [...document.querySelectorAll("__HEADINGS__")].filter((h) => squash(say(h)));
  let seen = -1;
  const found = all.find((h) => squash(say(h)) === wanted && (seen += 1) === nth) || all[at];
  if (found) found.scrollIntoView({ block: "start" });
})()"#;

fn json<T: Serialize + ?Sized>(value: &T) -> String {
    serde_json::to_string(value).unwrap_or_else(|_| "null".to_owned())
}

/// The marking script for a page: the document's nodes' texts in reading
/// order, the open threads by their node's place, and whether marks show.
#[must_use]
pub fn marker(nodes: &[String], threads: &[MarkThread], shown: bool) -> String {
    MARKER
        .replace("__SHARED__", SHARED)
        .replace("__NODES__", &json(nodes))
        .replace("__THREADS__", &json(threads))
        .replace("__SHOWN__", if shown { "true" } else { "false" })
        .replace("__BLOCKS__", BLOCKS)
        .replace("__TEXTS__", TEXTS)
        .replace("__HEADINGS__", HEADINGS)
        .replace("__BLOCK__", BLOCK_ATTRIBUTE)
        .replace("__MARK__", MARK_ATTRIBUTE)
}

/// The script that scrolls the page to a heading of its index: the same
/// occurrence of its text, else the heading at its place.
#[must_use]
pub fn jump(text: &str, nth: usize, at: usize) -> String {
    JUMP.replace("__SHARED__", SHARED)
        .replace(
            "__TEXT__",
            &json(
                text.split_whitespace()
                    .collect::<Vec<_>>()
                    .join(" ")
                    .as_str(),
            ),
        )
        .replace("__NTH__", &nth.to_string())
        .replace("__AT__", &at.to_string())
        .replace("__HEADINGS__", HEADINGS)
}
