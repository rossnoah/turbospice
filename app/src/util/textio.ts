/**
 * Text encodings used by LTspice files (re/docs/formats/asc.md §1):
 * ANSI (Windows-1252) or UTF-16LE without BOM. LTspice writes ANSI when every
 * character is representable, otherwise UTF-16LE.
 */

export type TextEncoding = "utf-16le" | "windows-1252" | "utf-8";

export interface DecodedText {
  text: string;
  encoding: TextEncoding;
  /** Line ending found in the file. */
  eol: "\n" | "\r\n";
}

export function detectEncoding(bytes: Uint8Array): TextEncoding {
  if (bytes.length >= 2 && bytes[0] === 0xff && bytes[1] === 0xfe) return "utf-16le";
  if (bytes.length >= 2 && bytes[1] === 0x00) return "utf-16le";
  let ascii = true;
  for (let i = 0; i < bytes.length; i++) {
    if (bytes[i] >= 0x80) {
      ascii = false;
      break;
    }
  }
  if (ascii) return "windows-1252";
  try {
    new TextDecoder("utf-8", { fatal: true }).decode(bytes);
    return "utf-8";
  } catch {
    return "windows-1252";
  }
}

export function decodeText(bytes: Uint8Array): DecodedText {
  const encoding = detectEncoding(bytes);
  let start = 0;
  if (encoding === "utf-16le" && bytes[0] === 0xff && bytes[1] === 0xfe) start = 2;
  if (encoding === "utf-8" && bytes[0] === 0xef && bytes[1] === 0xbb && bytes[2] === 0xbf) start = 3;
  const text = new TextDecoder(encoding).decode(bytes.subarray(start));
  const eol = text.includes("\r\n") ? "\r\n" : "\n";
  return { text, encoding, eol };
}

// Windows-1252 code points 0x80..0x9F that differ from Latin-1.
const CP1252_HIGH: Record<number, number> = {
  0x20ac: 0x80, 0x201a: 0x82, 0x0192: 0x83, 0x201e: 0x84, 0x2026: 0x85, 0x2020: 0x86, 0x2021: 0x87,
  0x02c6: 0x88, 0x2030: 0x89, 0x0160: 0x8a, 0x2039: 0x8b, 0x0152: 0x8c, 0x017d: 0x8e, 0x2018: 0x91,
  0x2019: 0x92, 0x201c: 0x93, 0x201d: 0x94, 0x2022: 0x95, 0x2013: 0x96, 0x2014: 0x97, 0x02dc: 0x98,
  0x2122: 0x99, 0x0161: 0x9a, 0x203a: 0x9b, 0x0153: 0x9c, 0x017e: 0x9e, 0x0178: 0x9f,
};

/** Encode as Windows-1252, or return null if some character isn't representable. */
export function encodeCp1252(text: string): Uint8Array | null {
  const out = new Uint8Array(text.length);
  for (let i = 0; i < text.length; i++) {
    const c = text.charCodeAt(i);
    if (c < 0x80 || (c >= 0xa0 && c <= 0xff)) out[i] = c;
    else if (CP1252_HIGH[c] !== undefined) out[i] = CP1252_HIGH[c];
    else return null;
  }
  return out;
}

export function encodeUtf16le(text: string): Uint8Array {
  const out = new Uint8Array(text.length * 2);
  for (let i = 0; i < text.length; i++) {
    const c = text.charCodeAt(i);
    out[2 * i] = c & 0xff;
    out[2 * i + 1] = c >> 8;
  }
  return out;
}

/** LTspice's policy: ANSI if possible, otherwise UTF-16LE. */
export function encodeLtspiceText(text: string, prefer?: TextEncoding): Uint8Array {
  if (prefer === "utf-16le") return encodeUtf16le(text);
  if (prefer === "utf-8") return new TextEncoder().encode(text);
  return encodeCp1252(text) ?? encodeUtf16le(text);
}
