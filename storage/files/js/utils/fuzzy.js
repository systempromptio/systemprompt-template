// A subsequence match: every query character, in order, somewhere in the
// text. Runs of adjacent characters and characters at a word start score
// higher, so "gp" ranks "Gateway policies" above "Groups and projects".
const WORD_BREAK = /[\s/_&-]/;

export const fuzzyMatch = (query, text) => {
  const needle = query.toLowerCase().replace(/\s+/g, '');
  if (!needle) return { score: 0, indices: [] };
  const haystack = text.toLowerCase();
  const indices = [];
  let score = 0;
  let from = 0;
  let previous = -2;
  for (const ch of needle) {
    const at = haystack.indexOf(ch, from);
    if (at === -1) return null;
    indices.push(at);
    score += at === previous + 1 ? 3 : 1;
    if (at === 0 || WORD_BREAK.test(haystack[at - 1])) score += 2;
    previous = at;
    from = at + 1;
  }
  return { score: score - haystack.length / 100, indices };
};

// Splits text into runs, each flagged as matched or not, for the caller to
// draw; consecutive matched characters form one run.
export const matchRuns = (text, indices) => {
  const hits = new Set(indices);
  const runs = [];
  for (const [i, ch] of [...text].entries()) {
    const isHit = hits.has(i);
    const last = runs.at(-1);
    if (last && last.isHit === isHit) {
      last.text += ch;
    } else {
      runs.push({ text: ch, isHit });
    }
  }
  return runs;
};
