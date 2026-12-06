/**
 * The published site (build/site): every page is complete, every internal
 * link lands on something, and the sitemap lists what exists. The pages that
 * need a simulation run are skipped until the engine is built (`pnpm build:wasm`).
 */
import { existsSync } from "node:fs";
import { beforeAll, describe, expect, it } from "vitest";
import { EXAMPLE_NOTES } from "../../../build/site/exampleNotes";
import { exampleEntries } from "../../../build/site/examples";
import { buildSite, displayNetlist, exampleDescription, homeJsonLd, homeShell, measureRow, type SiteFile, type SiteInfo } from "../../../build/site";
import { WASM_PATH } from "../../../build/webEngine";

const SITE: SiteInfo = { url: "https://example.test", version: "1.2.3", discord: "https://discord.test/x", github: "https://github.test/x", verification: "" };

describe("site helpers", () => {
  it("has notes for every example, and no notes for a missing one", () => {
    expect(Object.keys(EXAMPLE_NOTES).sort()).toEqual(
      exampleEntries()
        .map((e) => e.file)
        .sort(),
    );
  });

  it("shows a netlist without build paths or back-annotation marks", () => {
    const shown = displayNetlist("X§U1 a b cnt ;§pnba 1 2\n.lib /opt/turbospice/library/cmp/standard.mos\n.backanno\n.end");
    expect(shown).toBe("XU1 a b cnt\n.lib standard.mos\n.end");
  });

  it("reads a .meas result line", () => {
    expect(measureRow("vout: AVG(V(out))=3.2999519883 FROM 0.0009 TO 0.0011")).toEqual(["vout", "AVG(V(out)) FROM 0.0009 TO 0.0011", "3.3"]);
    expect(measureRow("eff=0.94612345")).toEqual(["eff", "", "0.94612"]);
    expect(measureRow("not a result")).toBeNull();
  });

  it("keeps example descriptions to search-result length", () => {
    expect(exampleDescription("A divider.")).toMatch(/^A divider\. Schematic/);
    const long = `${"First sentence that says what the circuit is and does, at some length. ".repeat(2)}And a third one that runs past the limit by a good margin, with details.`;
    expect(exampleDescription(long).length).toBeLessThanOrEqual(165);
    expect(exampleDescription(long)).toMatch(/\.$/);
  });

  it("describes the home page", () => {
    expect(JSON.stringify(homeJsonLd(SITE))).toContain('"softwareVersion":"1.2.3"');
    expect(homeShell().match(/<h1[\s>]/g)).toHaveLength(1);
  });
});

describe.skipIf(!existsSync(WASM_PATH))("site build", () => {
  let files: SiteFile[];
  let pages: SiteFile[];
  const has = (name: string) => files.some((f) => f.fileName === name);

  beforeAll(async () => {
    files = await buildSite(SITE, { lastmod: () => "2026-01-02", indexNowKey: "abcdef0123456789" });
    pages = files.filter((f) => f.fileName.endsWith("index.html"));
  }, 60_000);

  it("gives every page one h1, a canonical address, and its own title and description", () => {
    const titles = new Set<string>();
    const descriptions = new Set<string>();
    for (const p of pages) {
      const title = /<title>([^<]*)<\/title>/.exec(p.source)?.[1] ?? "";
      const description = /<meta name="description" content="([^"]*)"/.exec(p.source)?.[1] ?? "";
      expect(title.length, p.fileName).toBeGreaterThan(10);
      expect(title.length, `${p.fileName}: ${title}`).toBeLessThanOrEqual(70);
      expect(description.length, p.fileName).toBeGreaterThan(50);
      expect(description.length, `${p.fileName}: ${description}`).toBeLessThanOrEqual(170);
      expect(titles.has(title), `title used twice: ${title}`).toBe(false);
      expect(descriptions.has(description), `description used twice: ${description}`).toBe(false);
      titles.add(title);
      descriptions.add(description);
      expect(p.source.match(/<h1[\s>]/g), p.fileName).toHaveLength(1);
      expect(p.source).toContain(`<link rel="canonical" href="${SITE.url}/${p.fileName.replace(/index\.html$/, "")}">`);
    }
  });

  it("links only to pages and files that exist", () => {
    // `/` is the app (Vite's index.html); the icons come from public/.
    const external = (href: string) => href === "/" || href.startsWith("/?") || existsSync(`public${href}`);
    for (const p of [...pages, ...files.filter((f) => f.fileName === "404.html")])
      for (const [, href] of p.source.matchAll(/(?:href|src)="(\/[^"#]*)(?:#[^"]*)?"/g)) {
        if (external(href)) continue;
        const name = href.slice(1) + (href.endsWith("/") ? "index.html" : "");
        expect(has(decodeURIComponent(name)), `${p.fileName} links to ${href}`).toBe(true);
      }
  });

  it("has valid structured data on every page", () => {
    for (const p of pages) for (const [, json] of p.source.matchAll(/<script type="application\/ld\+json">([\s\S]*?)<\/script>/g)) expect(() => JSON.parse(json) as unknown, p.fileName).not.toThrow();
  });

  it("lists every page in the sitemap and llms.txt, and nothing else", () => {
    const sitemap = files.find((f) => f.fileName === "sitemap.xml")?.source ?? "";
    const locs = [...sitemap.matchAll(/<loc>([^<]+)<\/loc>/g)].map((m) => m[1]).filter((l) => !/\.(svg|png)$/.test(l));
    expect(locs.sort()).toEqual([`${SITE.url}/`, ...pages.map((p) => `${SITE.url}/${p.fileName.replace(/index\.html$/, "")}`)].sort());
    const llms = files.find((f) => f.fileName === "llms.txt")?.source ?? "";
    for (const l of locs) expect(llms, l).toContain(`(${l})`);
  });

  it("publishes each example with its schematic, its file and a result", () => {
    for (const e of exampleEntries()) {
      const dir = `examples/${e.file.replace(/\.asc$/, "").replace(/_/g, "-")}/`;
      expect(has(`${dir}index.html`), dir).toBe(true);
      expect(has(`${dir}schematic.svg`), dir).toBe(true);
      expect(has(`${dir}${e.file}`), dir).toBe(true);
      expect(files.find((f) => f.fileName === `${dir}index.html`)?.source, dir).toContain('id="result"');
    }
  });

  it("emits the 404 page unindexed, robots.txt and the IndexNow key", () => {
    expect(files.find((f) => f.fileName === "404.html")?.source).toContain('content="noindex');
    expect(files.find((f) => f.fileName === "robots.txt")?.source).toContain(`Sitemap: ${SITE.url}/sitemap.xml`);
    expect(files.find((f) => f.fileName === "abcdef0123456789.txt")?.source).toBe("abcdef0123456789");
  });
});
