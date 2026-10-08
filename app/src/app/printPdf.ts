/**
 * A minimal PDF writer: one JPEG image per page, scaled to fit inside the
 * page margins and centred. Enough for "Export PDF" of a schematic, plot or
 * netlist page without a PDF library. Pure (no DOM), so it is unit-tested.
 */

export interface PdfPage {
  /** JPEG file bytes. */
  jpeg: Uint8Array;
  /** Image size in pixels. */
  width: number;
  height: number;
}

export interface PdfOptions {
  /** Page size in points (1/72 in). */
  pageWidth: number;
  pageHeight: number;
  /** Margin in points. */
  margin?: number;
  title?: string;
}

export const PAGE_SIZES = {
  letter: { w: 612, h: 792 },
  a4: { w: 595.28, h: 841.89 },
} as const;

const enc = new TextEncoder();

function pdfString(s: string): string {
  return `(${s.replace(/[\\()]/g, (c) => `\\${c}`).replace(/[^\x20-\x7e]/g, "?")})`;
}

const num = (v: number) => (Math.round(v * 100) / 100).toString();

/** Build a PDF document from page images. */
export function buildPdf(pages: PdfPage[], opts: PdfOptions): Uint8Array {
  const chunks: Uint8Array[] = [];
  let length = 0;
  const offsets: number[] = [];
  const push = (b: Uint8Array | string) => {
    const bytes = typeof b === "string" ? enc.encode(b) : b;
    chunks.push(bytes);
    length += bytes.length;
  };
  const obj = (id: number, body: (Uint8Array | string)[]) => {
    offsets[id] = length;
    push(`${id} 0 obj\n`);
    for (const b of body) push(b);
    push("\nendobj\n");
  };

  const margin = opts.margin ?? 28;
  const n = pages.length;
  // Object ids: 1 catalog, 2 pages, 3 info, then per page: page, contents, image.
  const pageId = (i: number) => 4 + i * 3;
  push("%PDF-1.4\n%\xE2\xE3\xCF\xD3\n");
  obj(1, ["<< /Type /Catalog /Pages 2 0 R >>"]);
  obj(2, [`<< /Type /Pages /Count ${n} /Kids [${pages.map((_, i) => `${pageId(i)} 0 R`).join(" ")}] >>`]);
  obj(3, [`<< /Producer (TurboSpice)${opts.title ? ` /Title ${pdfString(opts.title)}` : ""} >>`]);
  pages.forEach((p, i) => {
    const id = pageId(i);
    const availW = opts.pageWidth - 2 * margin;
    const availH = opts.pageHeight - 2 * margin;
    const s = Math.min(availW / p.width, availH / p.height);
    const w = p.width * s;
    const h = p.height * s;
    const x = (opts.pageWidth - w) / 2;
    const y = (opts.pageHeight - h) / 2;
    const content = `q ${num(w)} 0 0 ${num(h)} ${num(x)} ${num(y)} cm /Im0 Do Q`;
    obj(id, [
      `<< /Type /Page /Parent 2 0 R /MediaBox [0 0 ${num(opts.pageWidth)} ${num(opts.pageHeight)}] /Resources << /XObject << /Im0 ${id + 2} 0 R >> >> /Contents ${id + 1} 0 R >>`,
    ]);
    obj(id + 1, [`<< /Length ${content.length} >>\nstream\n${content}\nendstream`]);
    obj(id + 2, [
      `<< /Type /XObject /Subtype /Image /Width ${p.width} /Height ${p.height} /ColorSpace /DeviceRGB /BitsPerComponent 8 /Filter /DCTDecode /Length ${p.jpeg.length} >>\nstream\n`,
      p.jpeg,
      "\nendstream",
    ]);
  });
  const xref = length;
  const count = 4 + n * 3;
  let table = `xref\n0 ${count}\n0000000000 65535 f \n`;
  for (let i = 1; i < count; i++) table += `${String(offsets[i]).padStart(10, "0")} 00000 n \n`;
  push(table);
  push(`trailer\n<< /Size ${count} /Root 1 0 R /Info 3 0 R >>\nstartxref\n${xref}\n%%EOF\n`);

  const out = new Uint8Array(length);
  let at = 0;
  for (const c of chunks) {
    out.set(c, at);
    at += c.length;
  }
  return out;
}

/** Bytes of a `data:image/jpeg;base64,…` URL. */
export function dataUrlBytes(url: string): Uint8Array {
  const b64 = url.slice(url.indexOf(",") + 1);
  const bin = atob(b64);
  const out = new Uint8Array(bin.length);
  for (let i = 0; i < bin.length; i++) out[i] = bin.charCodeAt(i);
  return out;
}
