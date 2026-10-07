/**
 * Fuzzy matching for the part browser (and anything else that filters a
 * long list as you type). A query character sequence matches a target when
 * it is a subsequence of it; the score rewards matches at the start, after
 * word boundaries and in consecutive runs, and penalises gaps.
 *
 * Pure module.
 */

export interface FuzzyMatch {
  score: number;
  /** Indices of the matched characters in the target. */
  positions: number[];
}

const SEP = new Set([" ", "_", "-", ".", "\\", "/", "(", ")", ","]);

function isBoundary(t: string, i: number): boolean {
  if (i === 0) return true;
  const p = t.charAt(i - 1);
  const c = t.charAt(i);
  if (SEP.has(p)) return true;
  // camelCase and letter→digit transitions
  if (p >= "a" && p <= "z" && c >= "A" && c <= "Z") return true;
  const pd = p >= "0" && p <= "9";
  const cd = c >= "0" && c <= "9";
  return pd !== cd;
}

/**
 * Match `query` (already lower case, no spaces) against `target`. `lower` is
 * `target.toLowerCase()` (pass it when matching the same target repeatedly).
 */
export function fuzzyMatch(query: string, target: string, lower = target.toLowerCase()): FuzzyMatch | null {
  const n = query.length;
  if (n === 0) return { score: 0, positions: [] };
  if (n > lower.length) return null;
  // Forward pass: leftmost subsequence end.
  let qi = 0;
  let end = -1;
  for (let i = 0; i < lower.length; i++) {
    if (lower.charCodeAt(i) === query.charCodeAt(qi)) {
      qi++;
      if (qi === n) {
        end = i;
        break;
      }
    }
  }
  if (end < 0) return null;
  // Backward pass from the end: the tightest window ending there.
  qi = n - 1;
  let start = end;
  for (let i = end; i >= 0; i--) {
    if (lower.charCodeAt(i) === query.charCodeAt(qi)) {
      qi--;
      if (qi < 0) {
        start = i;
        break;
      }
    }
  }
  // Prefer a contiguous occurrence (or one starting at a word boundary) when there is one.
  const sub = lower.indexOf(query);
  let positions: number[];
  if (sub >= 0) {
    let at = sub;
    for (let k = sub; k >= 0; k = lower.indexOf(query, k + 1)) {
      if (isBoundary(target, k)) {
        at = k;
        break;
      }
    }
    positions = Array.from({ length: n }, (_, k) => at + k);
  } else {
    positions = [];
    qi = 0;
    for (let i = start; i <= end && qi < n; i++) {
      if (lower.charCodeAt(i) === query.charCodeAt(qi)) {
        positions.push(i);
        qi++;
      }
    }
  }
  return { score: scorePositions(target, positions), positions };
}

function scorePositions(target: string, pos: number[]): number {
  let score = 0;
  let run = 0;
  for (let k = 0; k < pos.length; k++) {
    const i = pos[k];
    let s = 16;
    if (isBoundary(target, i)) s += k === 0 ? 24 : 12;
    if (k > 0 && pos[k - 1] === i - 1) {
      run++;
      s += 8 + Math.min(run, 6) * 2;
    } else {
      run = 0;
      if (k > 0) s -= Math.min(12, (i - pos[k - 1] - 1) * 2);
    }
    score += s;
  }
  if (pos.length && pos[0] === 0) score += 20;
  // Shorter targets win ties: a full-length match is better than a fragment.
  score += Math.round((pos.length / Math.max(1, target.length)) * 30);
  return score;
}

/** Split `text` into runs of matched / unmatched characters for highlighting. */
export function highlightRuns(text: string, positions: readonly number[]): { text: string; hit: boolean }[] {
  if (!positions.length) return [{ text, hit: false }];
  const set = new Set(positions);
  const out: { text: string; hit: boolean }[] = [];
  let cur = "";
  let hit = set.has(0);
  for (let i = 0; i < text.length; i++) {
    const h = set.has(i);
    if (h !== hit && cur) {
      out.push({ text: cur, hit });
      cur = "";
    }
    hit = h;
    cur += text.charAt(i);
  }
  if (cur) out.push({ text: cur, hit });
  return out;
}
