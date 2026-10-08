import { describe, expect, it } from "vitest";
import { Scale, formatEngLabel, formatLinearTicks, linearMinors, linearTicks, logTicks, niceRange, parseEng, zoomRange } from "./axes";

describe("log ticks", () => {
  it("puts majors on decades with 2..9 minors", () => {
    const t = logTicks(10, 1e6, 10);
    expect(t.major).toEqual([10, 100, 1000, 1e4, 1e5, 1e6]);
    expect(t.minor).toContain(20);
    expect(t.minor).toContain(900_000);
    expect(t.minor.length).toBe(8 * 5);
  });
  it("thins decades when there are many", () => {
    const t = logTicks(1e-3, 1e9, 4);
    expect(t.major.length).toBeLessThanOrEqual(5);
    for (const v of t.major) expect(Math.log10(v) % t.step).toBeCloseTo(0);
  });
  it("labels 1-2-5 inside a single decade", () => {
    const t = logTicks(120, 900, 6);
    expect(t.major).toEqual([200, 500]);
    expect(t.minor).toContain(300);
  });
  it("labels with SI prefixes", () => {
    expect(logTicks(10, 1e4, 8).major.map((v) => formatEngLabel(v, "Hz"))).toEqual(["10Hz", "100Hz", "1kHz", "10kHz"]);
  });
});

describe("linear ticks and labels", () => {
  it("shares a prefix", () => {
    const t = linearTicks(0, 5e-3, 5);
    expect(formatLinearTicks(t.major, t.step, "s")).toEqual(["0s", "1ms", "2ms", "3ms", "4ms", "5ms"]);
    const t2 = linearTicks(0, 1.2, 6);
    expect(formatLinearTicks(t2.major, t2.step, "V")).toEqual(["0V", "0.2V", "0.4V", "0.6V", "0.8V", "1V", "1.2V"]);
  });
  it("plain units use decimals and a real minus", () => {
    expect(formatLinearTicks([-40, -20, 0], 20, "dB")).toEqual(["−40dB", "−20dB", "0dB"]);
    expect(formatLinearTicks([-90, -45, 0], 45, "°")).toEqual(["−90°", "−45°", "0°"]);
  });
  it("niceRange expands to tick boundaries", () => {
    expect(niceRange(0.03, 0.97)).toEqual({ min: 0, max: 1 });
    // Data on a tick boundary gets a tick of headroom, so it never lies on the frame.
    expect(niceRange(0, 1)).toEqual({ min: -0.2, max: 1.2 });
    const r = niceRange(5, 5);
    expect(r.min).toBeLessThan(5);
    expect(r.max).toBeGreaterThan(5);
  });
});

describe("engineering labels", () => {
  it("never shows 1000m", () => {
    expect(formatEngLabel(0.99998, "V", 4)).toBe("1V");
    expect(formatEngLabel(0.99998, "V", 5)).toBe("999.98mV");
    expect(formatEngLabel(-0.99999, "A", 3)).toBe("−1A");
    expect(formatEngLabel(999.999e-9, "s", 4)).toBe("1µs");
  });
});

describe("linear minor ticks", () => {
  it("subdivides 1/5 steps by five and 2 steps by four", () => {
    expect(linearMinors(0, 1, 1)).toEqual([0.2, 0.4, 0.6, 0.8]);
    expect(linearMinors(0, 2, 2)).toEqual([0.5, 1, 1.5]);
    expect(linearMinors(0, 5e-3, 5e-3)).toEqual([1e-3, 2e-3, 3e-3, 4e-3]);
    expect(linearTicks(0, 5e-3, 5).minor.length).toBe(20);
  });
});

describe("scales and zoom", () => {
  it("log scale round trips", () => {
    const s = new Scale(10, 1e6, true, 0, 500);
    expect(s.toPx(1000)).toBeCloseTo(200);
    expect(s.fromPx(300)).toBeCloseTo(1e4);
  });
  it("zooms about an anchor in log space", () => {
    const z = zoomRange({ min: 10, max: 1e6 }, 0.5, 1000, true);
    expect(z.min).toBeCloseTo(100);
    expect(z.max).toBeCloseTo(31622.776, 2);
  });
});

describe("parseEng", () => {
  it("parses prefixes and units", () => {
    expect(parseEng("1.5ms")).toBeCloseTo(1.5e-3);
    expect(parseEng("10k")).toBe(10_000);
    expect(parseEng("2Meg")).toBe(2e6);
    expect(parseEng("1MHz")).toBe(1e6);
    expect(parseEng("−20dB")).toBe(-20);
    expect(parseEng("3V")).toBe(3);
    expect(parseEng("abc")).toBeNull();
  });
});
