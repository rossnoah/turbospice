import { describe, expect, it } from "vitest";
import { defaultPrintOptions, finishPage, monochromeColor, monochromeSvg, netlistPages, type PrintOptions } from "./print";

const opts = (patch: Partial<PrintOptions> = {}): PrintOptions => ({ ...defaultPrintOptions(), monochrome: false, titleBlock: true, ...patch });
const page = { svg: `<?xml version="1.0" encoding="UTF-8"?>\n<svg xmlns="http://www.w3.org/2000/svg" width="400" height="300"><path d="M0 0L10 10" stroke="#ff0000"/></svg>`, width: 400, height: 300 };

describe("print pages", () => {
  it("adds a title block strip under the drawing, as SVG", () => {
    const p = finishPage(page, "C:/work/dpt.asc", opts(), 1, 2, new Date(2026, 9, 13));
    expect(p.width).toBe(400);
    expect(p.height).toBe(336);
    expect(p.svg).toMatch(/^<svg xmlns="http:\/\/www.w3.org\/2000\/svg" width="400" height="336"/);
    expect(p.svg).not.toContain("<?xml");
    expect(p.svg).toContain(">C:/work/dpt.asc</text>");
    expect(p.svg).toContain("page 1 of 2");
    expect(p.svg).toContain('stroke="#ff0000"');
  });

  it("leaves the strip out without a title block", () => {
    const p = finishPage(page, "x", opts({ titleBlock: false }), 1, 1);
    expect(p.height).toBe(300);
    expect(p.svg).not.toContain("<text");
  });

  it("escapes the label", () => {
    expect(finishPage(page, "a<b>&c", opts(), 1, 1).svg).toContain(">a&lt;b&gt;&amp;c</text>");
  });

  it("makes colours black and white", () => {
    expect(monochromeColor("#ffffff")).toBe("rgb(255,255,255)");
    expect(monochromeColor("rgb(255,0,0)")).toBe("rgb(23,23,23)");
    expect(monochromeColor("none")).toBe("none");
    const svg = monochromeSvg(`<path fill="#00ff00" stroke="rgb(0,0,255)"/><path fill="none"/>`);
    expect(svg).toBe(`<path fill="rgb(45,45,45)" stroke="rgb(9,9,9)"/><path fill="none"/>`);
    expect(finishPage(page, "x", opts({ monochrome: true }), 1, 1).svg).not.toContain("#ff0000");
  });

  it("splits a netlist into text pages", () => {
    const text = Array.from({ length: 100 }, (_, i) => `R${i} a b 1k\t; <${i}>`).join("\n");
    const pages = netlistPages(text, opts());
    expect(pages.length).toBe(2);
    expect(pages[0].svg).toContain('xml:space="preserve">R0 a b 1k    ; &lt;0&gt;</text>');
    expect(pages[1].svg).toContain("R99 a b 1k");
  });
});
