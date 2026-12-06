/**
 * A small static SVG line chart for the site's example pages: the simulated
 * traces of an example, drawn at build time. Not the app's plot (that one is
 * interactive and draws on a canvas); this is a picture for a web page.
 */

export interface PlotSeries {
  label: string;
  x: ArrayLike<number>;
  y: ArrayLike<number>;
}

export interface PlotOptions {
  logX: boolean;
  xUnit: string;
  yUnit: string;
  title: string;
}

const W = 760;
const H = 340;
const M = { l: 62, r: 16, t: 14, b: 44 };
const COLORS = ["#1f6feb", "#d9480f", "#2b8a3e", "#862e9c", "#0b7285", "#a61e4d"];
const PREFIXES: [number, string][] = [
  [1e12, "T"],
  [1e9, "G"],
  [1e6, "M"],
  [1e3, "k"],
  [1, ""],
  [1e-3, "m"],
  [1e-6, "µ"],
  [1e-9, "n"],
  [1e-12, "p"],
  [1e-15, "f"],
];

const esc = (t: string) => t.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");

/** `1600` → `1.6k`, `4.7e-6` → `4.7µ`. */
export function eng(v: number, digits = 3): string {
  if (v === 0 || !Number.isFinite(v)) return String(v);
  const a = Math.abs(v);
  const [scale, prefix] = PREFIXES.find(([s]) => a >= s * 0.99999) ?? PREFIXES[PREFIXES.length - 1];
  return `${parseFloat((v / scale).toPrecision(digits))}${prefix}`;
}

/** Round tick values covering [lo, hi], about `n` of them. */
export function niceTicks(lo: number, hi: number, n = 6): number[] {
  if (!(hi > lo)) return [lo];
  const raw = (hi - lo) / n;
  const mag = 10 ** Math.floor(Math.log10(raw));
  const step = [1, 2, 2.5, 5, 10].map((m) => m * mag).find((s) => s >= raw) ?? 10 * mag;
  const out: number[] = [];
  for (let v = Math.ceil(lo / step - 1e-9) * step; v <= hi + step * 1e-9; v += step) out.push(Math.abs(v) < step * 1e-9 ? 0 : v);
  return out;
}

/**
 * At most two points per pixel column (the column's lowest and highest), in
 * order: a 50,000-point transient draws the same as its full data.
 */
function decimate(px: number[], py: number[]): [number, number][] {
  const out: [number, number][] = [];
  let i = 0;
  while (i < px.length) {
    const col = Math.floor(px[i]);
    let lo = i;
    let hi = i;
    let j = i;
    for (; j < px.length && Math.floor(px[j]) === col; j++) {
      if (py[j] < py[lo]) lo = j;
      if (py[j] > py[hi]) hi = j;
    }
    const picks = [...new Set([i, Math.min(lo, hi), Math.max(lo, hi), j - 1])].sort((a, b) => a - b);
    for (const k of picks) out.push([px[k], py[k]]);
    i = j;
  }
  return out;
}

export function plotSvg(series: PlotSeries[], o: PlotOptions): string {
  const xs = series.flatMap((s) => [s.x[0], s.x[s.x.length - 1]]);
  let x0 = Math.min(...xs);
  let x1 = Math.max(...xs);
  if (o.logX) {
    x0 = Math.log10(x0);
    x1 = Math.log10(x1);
  }
  let y0 = Infinity;
  let y1 = -Infinity;
  for (const s of series)
    for (let i = 0; i < s.y.length; i++) {
      const v = s.y[i];
      if (!Number.isFinite(v)) continue;
      if (v < y0) y0 = v;
      if (v > y1) y1 = v;
    }
  if (!(y1 > y0)) {
    y0 -= 1;
    y1 += 1;
  }
  const yt = niceTicks(y0, y1, 5);
  const ystep = yt.length > 1 ? yt[1] - yt[0] : 1;
  y0 = Math.min(y0, yt[0]);
  y1 = Math.max(y1, yt[yt.length - 1]);
  if (yt[0] > y0) {
    yt.unshift(yt[0] - ystep);
    y0 = yt[0];
  }
  if (yt[yt.length - 1] < y1) {
    yt.push(yt[yt.length - 1] + ystep);
    y1 = yt[yt.length - 1];
  }

  const pw = W - M.l - M.r;
  const ph = H - M.t - M.b;
  const X = (v: number) => M.l + (((o.logX ? Math.log10(v) : v) - x0) / (x1 - x0)) * pw;
  const Y = (v: number) => M.t + (1 - (v - y0) / (y1 - y0)) * ph;
  const f = (v: number) => v.toFixed(1);

  const p: string[] = [];
  p.push(`<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${W} ${H}" width="${W}" height="${H}" font-family="system-ui, -apple-system, 'Segoe UI', sans-serif" font-size="12">`);
  p.push(`<title>${esc(o.title)}</title>`);
  p.push(`<rect width="${W}" height="${H}" fill="#fff"/>`);
  for (const v of yt) {
    p.push(`<path d="M${M.l} ${f(Y(v))}H${W - M.r}" stroke="#e4e6ea"/>`);
    p.push(`<text x="${M.l - 8}" y="${f(Y(v) + 4)}" text-anchor="end" fill="#444">${esc(eng(v))}${esc(o.yUnit)}</text>`);
  }
  const xt = o.logX ? Array.from({ length: Math.floor(x1) - Math.ceil(x0) + 1 }, (_, i) => 10 ** (Math.ceil(x0) + i)) : niceTicks(x0, x1, 7);
  for (const v of xt) {
    p.push(`<path d="M${f(X(v))} ${M.t}V${H - M.b}" stroke="#e4e6ea"/>`);
    p.push(`<text x="${f(X(v))}" y="${H - M.b + 17}" text-anchor="middle" fill="#444">${esc(eng(v))}${esc(o.xUnit)}</text>`);
  }
  if (o.logX)
    for (let d = Math.floor(x0); d <= Math.ceil(x1); d++)
      for (let m = 2; m <= 9; m++) {
        const lv = d + Math.log10(m);
        if (lv > x0 && lv < x1) p.push(`<path d="M${f(X(m * 10 ** d))} ${M.t}V${H - M.b}" stroke="#f0f1f4"/>`);
      }
  p.push(`<rect x="${M.l}" y="${M.t}" width="${pw}" height="${ph}" fill="none" stroke="#9aa0a8"/>`);
  series.forEach((s, si) => {
    const px: number[] = [];
    const py: number[] = [];
    for (let i = 0; i < s.x.length; i++) {
      if (!Number.isFinite(s.y[i]) || (o.logX && !(s.x[i] > 0))) continue;
      px.push(X(s.x[i]));
      py.push(Y(s.y[i]));
    }
    const d = decimate(px, py)
      .map(([a, b], i) => `${i ? "L" : "M"}${f(a)} ${f(b)}`)
      .join("");
    p.push(`<path d="${d}" fill="none" stroke="${COLORS[si % COLORS.length]}" stroke-width="1.6" stroke-linejoin="round"/>`);
  });
  let lx = M.l;
  series.forEach((s, si) => {
    p.push(`<path d="M${lx} ${H - 10}h18" stroke="${COLORS[si % COLORS.length]}" stroke-width="2.5"/>`);
    p.push(`<text x="${lx + 24}" y="${H - 6}" fill="#222">${esc(s.label)}</text>`);
    lx += 24 + s.label.length * 7 + 22;
  });
  p.push(`</svg>`);
  return p.join("\n");
}
