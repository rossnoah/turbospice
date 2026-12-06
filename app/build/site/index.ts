/**
 * The published site around the app (`vite build --mode web`): static pages
 * a search engine can read (features, download, compatibility, docs, one page
 * per example circuit), with `sitemap.xml`, `robots.txt`, `llms.txt` and a
 * real 404 page. The app itself stays at `/`. Emitted by build/seo.ts.
 */
import { docsPages } from "./docs";
import { EXAMPLE_NOTES } from "./exampleNotes";
import { buildExamples, createEngine, type BuiltExample } from "./examples";
import { buildGuides } from "./guides";
import { loadRaster, ogCardSvg } from "./og";
import { esc, renderPage, SITE_CSS, type Crumb, type Page, type SiteInfo } from "./html";
import { contentPages, FAQ, notFoundPage } from "./pages";

export type { SiteInfo } from "./html";

export interface SiteFile {
  fileName: string;
  /** The file's text; empty for a binary file. */
  source: string;
  /** A binary file's content (a PNG). */
  bytes?: Uint8Array;
}

export const HOME_TITLE = "TurboSpice: Free Online SPICE Circuit Simulator";
export const HOME_DESCRIPTION =
  "TurboSpice is a free SPICE circuit simulator and schematic editor that runs in your browser. It opens LTspice schematics and KiCad netlists, with no install or sign-up.";
const HOME_SOURCES = ["app/index.html", "app/build/site/index.ts", "app/package.json"];

const EXAMPLES: Crumb = { name: "Examples", path: "/examples/" };

const svgSize = (svg: string): [number, number] => {
  const m = /<svg[^>]*\swidth="([\d.]+)"[^>]*\sheight="([\d.]+)"/.exec(svg);
  return m ? [Math.round(Number(m[1])), Math.round(Number(m[2]))] : [760, 340];
};

/** The generated netlist as a reader would type it: no build paths or back-annotation marks. */
export function displayNetlist(netlist: string): string {
  return netlist
    .split("\n")
    .filter((l) => !/^\.backanno\b/i.test(l))
    .map((l) =>
      l
        .replace(/\s*;§.*$/, "")
        .replace(/§/g, "")
        .replace(/^(\.lib\s+)\S*\/library\/(?:cmp|sub)\//i, "$1"),
    )
    .join("\n");
}

/** `vout: AVG(V(out))=3.2999519883 FROM 0.0009 TO 0.0011` → name, what, value. */
export function measureRow(line: string): [string, string, string] | null {
  const m = /^(\w+)(?::\s*(.+?))?=(-?[\d.]+(?:e[-+]?\d+)?)(?:\s+(.*))?$/i.exec(line.trim());
  if (!m) return null;
  const v = Number(m[3]);
  return [m[1], [m[2], m[4]].filter(Boolean).join(" "), Number.isFinite(v) ? String(Number(v.toPrecision(5))) : m[3]];
}

/** A search-result description: the example's own, kept to about 160 characters. */
export function exampleDescription(d: string): string {
  const more = " Schematic, SPICE netlist and simulated result; runs in your browser.";
  if (d.length + more.length <= 165) return d + more;
  if (d.length <= 165) return d;
  const cut = d.slice(0, 160);
  const stop = Math.max(cut.lastIndexOf(". "), cut.lastIndexOf("; "));
  return stop > 80 ? cut.slice(0, stop + 1).replace(/;$/, ".") : `${cut.slice(0, cut.lastIndexOf(" "))}…`;
}

function examplePage(e: BuiltExample, site: SiteInfo, all: BuiltExample[], toPng: ((svg: string) => Uint8Array) | null): { page: Page; files: SiteFile[] } {
  const note = EXAMPLE_NOTES[e.entry.file];
  const base = `/examples/${e.slug}/`;
  const [sw, sh] = svgSize(e.schematicSvg);
  const files: SiteFile[] = [
    { fileName: `examples/${e.slug}/schematic.svg`, source: e.schematicSvg },
    { fileName: `examples/${e.slug}/${e.entry.file}`, source: e.source },
  ];
  const images = [`${site.url}${base}schematic.svg`];
  // The link-preview card; without raster.wasm (a build that skipped `pnpm build:raster`) the page uses the site's image.
  const card = toPng ? toPng(ogCardSvg({ title: note.heading, category: e.entry.category, schematicSvg: e.schematicSvg, plotSvg: e.plot?.svg ?? null })) : null;
  if (card) {
    files.push({ fileName: `examples/${e.slug}/card.png`, source: "", bytes: card });
    images.unshift(`${site.url}${base}card.png`);
  }
  let plot = "";
  if (e.plot) {
    const [pw, ph] = svgSize(e.plot.svg);
    files.push({ fileName: `examples/${e.slug}/plot.svg`, source: e.plot.svg });
    images.push(`${site.url}${base}plot.svg`);
    const what = e.plot.traces.join(" and ");
    plot = `<h2 id="result">Simulation result</h2>
<figure><img src="${base}plot.svg" width="${pw}" height="${ph}" loading="lazy" alt="${esc(`${e.plot.kind} of the ${e.entry.title} circuit: plot of ${what}`)}"><figcaption>${esc(`${e.plot.kind}: ${what}, simulated by TurboSpice ${site.version}.`)}</figcaption></figure>`;
  }
  const rows = e.measures.map(measureRow).filter((r) => r !== null);
  const measures = rows.length
    ? `<h3 id="measurements">Measurements</h3>
<p>The circuit's <code>.meas</code> directives, as evaluated in this run:</p>
<table><thead><tr><th>Name</th><th>Measured</th><th>Value</th></tr></thead><tbody>
${rows.map(([n, w, v]) => `<tr><td><code>${esc(n)}</code></td><td>${esc(w)}</td><td><code>${esc(v)}</code></td></tr>`).join("\n")}
</tbody></table>`
    : "";
  const op = e.op
    ? `<h2 id="result">Simulation result</h2>
<p>The operating point TurboSpice ${esc(site.version)} computes:</p>
<table><thead><tr><th>Quantity</th><th>Value</th></tr></thead><tbody>
${e.op.map(([n, v]) => `<tr><td><code>${esc(n)}</code></td><td>${esc(v)}</td></tr>`).join("\n")}
</tbody></table>`
    : "";
  const others = all.filter((o) => o !== e && o.entry.category === e.entry.category).concat(all.filter((o) => o !== e && o.entry.category !== e.entry.category)).slice(0, 4);
  const body = `<div class="cta"><a class="btn" href="/?example=${e.slug}">Open in TurboSpice</a><a class="btn ghost" href="${base}${e.entry.file}" download>Download ${esc(e.entry.file)}</a></div>
<figure><img src="${base}schematic.svg" width="${sw}" height="${sh}" alt="${esc(`Schematic of the ${e.entry.title} example circuit`)}"><figcaption>${esc(e.entry.title)}: the schematic as TurboSpice draws it.</figcaption></figure>
<h2 id="how">How it works</h2>
${note.how}
${plot}${op}
${measures}
<h2 id="netlist">SPICE netlist</h2>
<p>The netlist TurboSpice generates from the schematic. The schematic file is in LTspice's <code>.asc</code> format.</p>
<pre><code>${esc(displayNetlist(e.netlist))}</code></pre>
<h2 id="try">Things to try</h2>
<ul>${note.tryIt.map((t) => `<li>${esc(t)}</li>`).join("")}</ul>
<p><a href="/?example=${e.slug}">Open this circuit in TurboSpice</a>: it runs in your browser, with nothing to install. Directives are explained in the <a href="/docs/spice-directives/">SPICE directives reference</a>.</p>
<h2>More examples</h2>
<ul class="grid">${others.map((o) => `<li><a class="card" href="/examples/${o.slug}/"><span class="tag">${esc(o.entry.category)}</span><h3>${esc(o.entry.title)}</h3><p>${esc(o.entry.description)}</p></a></li>`).join("")}</ul>`;
  const title = note.heading;
  const page: Page = {
    path: base,
    title: title.length > 48 ? title : `${title} | TurboSpice`,
    description: exampleDescription(e.entry.description),
    h1: title,
    lead: e.entry.description,
    crumbs: [EXAMPLES],
    sources: [`examples/${e.entry.file}`, "app/build/site/exampleNotes.ts"],
    priority: 0.7,
    ogType: "article",
    ogImage: card ? { path: `${base}card.png`, alt: `${title}: schematic and simulated result in TurboSpice` } : undefined,
    jsonLd: [
      {
        "@context": "https://schema.org",
        "@type": "TechArticle",
        headline: title,
        description: e.entry.description,
        image: images,
        url: site.url + base,
        about: e.entry.category,
        author: { "@id": `${site.url}/#organization` },
        publisher: { "@id": `${site.url}/#organization` },
      },
    ],
    body,
  };
  return { page, files };
}

function examplesIndex(all: BuiltExample[]): Page {
  const cats = [...new Set(all.map((e) => e.entry.category))];
  return {
    path: "/examples/",
    title: "SPICE Example Circuits: Filters, Rectifiers, Amplifiers, Converters",
    description: `${all.length} SPICE example circuits with schematics, netlists and simulated waveforms: filters, rectifiers, a BJT amplifier, a buck converter. Run each in your browser.`,
    h1: "Example circuits",
    lead: "Each example has its schematic, its netlist and a real simulation result, and opens in TurboSpice with one click.",
    sources: ["examples/index.json", "app/build/site/index.ts"],
    priority: 0.9,
    body: cats
      .map(
        (c) => `<h2>${esc(c)}</h2>
<ul class="grid">${all
          .filter((e) => e.entry.category === c)
          .map((e) => `<li><a class="card" href="/examples/${e.slug}/"><h3>${esc(e.entry.title)}</h3><p>${esc(e.entry.description)}</p></a></li>`)
          .join("")}</ul>`,
      )
      .join("\n"),
  };
}

/** schema.org data for the home page: who publishes the site, the site, and the app. */
export function homeJsonLd(site: SiteInfo): object {
  return {
    "@context": "https://schema.org",
    "@graph": [
      { "@type": "Organization", "@id": `${site.url}/#organization`, name: "TurboSpice", url: `${site.url}/`, logo: `${site.url}/icon-512.png`, sameAs: [site.discord, site.github] },
      { "@type": "WebSite", "@id": `${site.url}/#website`, name: "TurboSpice", url: `${site.url}/`, description: HOME_DESCRIPTION, inLanguage: "en", publisher: { "@id": `${site.url}/#organization` } },
      {
        "@type": "WebApplication",
        "@id": `${site.url}/#app`,
        name: "TurboSpice",
        url: `${site.url}/`,
        image: `${site.url}/og-image.png`,
        screenshot: `${site.url}/og-image.png`,
        description: "A SPICE circuit simulator and schematic editor that runs in the browser. Opens LTspice schematics and KiCad netlists.",
        applicationCategory: "DesignApplication",
        applicationSubCategory: "Circuit simulator",
        operatingSystem: "Any (web browser), Windows, macOS, Linux",
        browserRequirements: "Requires JavaScript and WebAssembly",
        softwareVersion: site.version,
        isAccessibleForFree: true,
        offers: { "@type": "Offer", price: "0", priceCurrency: "USD" },
        featureList: ["Schematic editor", "Transient, AC, DC sweep, noise and operating-point analysis", "Waveform viewer with cursors and trace math", "Opens LTspice .asc schematics", "Opens KiCad SPICE netlists", "MCP server for AI assistants"],
        downloadUrl: `${site.url}/download/`,
        softwareHelp: `${site.url}/docs/`,
        publisher: { "@id": `${site.url}/#organization` },
      },
    ],
  };
}

/**
 * What `/` shows inside `#root` until the app's script replaces it: the
 * page's heading, a description and links to the rest of the site, so the
 * address has readable content and links before (or without) JavaScript.
 */
export function homeShell(): string {
  const links: [string, string][] = [
    ["Features", "/features/"],
    ["Example circuits", "/examples/"],
    ["Documentation", "/docs/"],
    ["Download for desktop", "/download/"],
    ["LTspice alternative", "/ltspice-alternative/"],
    ["Open .asc files online", "/open-asc-file-online/"],
    ["KiCad simulation", "/kicad/"],
    ["AI assistants", "/ai/"],
    ["FAQ", "/faq/"],
  ];
  return `<div id="ts-shell" style="min-height:100vh;display:flex;flex-direction:column;align-items:center;justify-content:center;gap:14px;padding:24px;box-sizing:border-box;background:#0b1a4a;color:#e8ecf8;font:16px/1.55 system-ui,-apple-system,'Segoe UI',sans-serif;text-align:center">
<img src="/favicon.svg" alt="" width="72" height="72" style="border-radius:16px">
<h1 style="margin:0;font-size:30px">TurboSpice: SPICE circuit simulator in your browser</h1>
<p style="margin:0;max-width:620px;color:#c3cdea">Draw a schematic, run it and read the waveforms, with nothing to install. TurboSpice opens LTspice schematics and KiCad netlists, and its engine runs on your computer as WebAssembly.</p>
<p role="status" style="margin:0;color:#9fb0e0">Loading the app…</p>
<nav aria-label="Site" style="display:flex;flex-wrap:wrap;gap:6px 18px;justify-content:center;max-width:720px;font-size:14px">${links.map(([t, h]) => `<a href="${h}" style="color:#a9c1ff">${t}</a>`).join("")}</nav>
</div>`;
}

function sitemap(site: SiteInfo, entries: { path: string; lastmod: string; priority: number; images: string[] }[]): string {
  return [
    `<?xml version="1.0" encoding="UTF-8"?>`,
    `<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9" xmlns:image="http://www.google.com/schemas/sitemap-image/1.1">`,
    ...entries.map(
      (e) =>
        `  <url><loc>${site.url}${e.path}</loc><lastmod>${e.lastmod}</lastmod><priority>${e.priority.toFixed(1)}</priority>${e.images.map((i) => `<image:image><image:loc>${i}</image:loc></image:image>`).join("")}</url>`,
    ),
    `</urlset>`,
    ``,
  ].join("\n");
}

function llmsTxt(site: SiteInfo, pages: Page[]): string {
  const line = (p: Page) => `- [${p.h1}](${site.url}${p.path}): ${p.description}`;
  const under = (prefix: string) => pages.filter((p) => p.path.startsWith(prefix)).map(line);
  const rest = pages.filter((p) => !p.path.startsWith("/docs/") && !p.path.startsWith("/examples/")).map(line);
  return [
    `# TurboSpice`,
    ``,
    `> ${HOME_DESCRIPTION}`,
    ``,
    `TurboSpice is a SPICE circuit simulator with a schematic editor and waveform viewer. The engine is written in Rust; it runs natively in the desktop app (Windows, macOS, Linux) and as WebAssembly in the browser at ${site.url}/. It reads LTspice files (.asc, .asy, .plt, .raw) and the LTspice netlist dialect, opens KiCad's SPICE netlists, and includes an MCP server so AI agents can edit schematics, run simulations and read results. It is an independent product, not affiliated with Analog Devices or the KiCad project. Current version: ${site.version}.`,
    ``,
    `## Product`,
    ``,
    `- [TurboSpice web app](${site.url}/): the simulator, running in the browser`,
    ...rest,
    ``,
    `## Docs`,
    ``,
    ...under("/docs/"),
    ``,
    `## Examples`,
    ``,
    ...under("/examples/"),
    ``,
    `## FAQ`,
    ``,
    ...FAQ.map(([q, a]) => `- ${q} ${a}`),
    ``,
  ].join("\n");
}

export interface SiteOptions {
  /** The date (YYYY-MM-DD) these repo paths last changed. */
  lastmod: (sources: string[]) => string;
  /** IndexNow key: published as `/<key>.txt` so search engines accept change pings (scripts/deploy-web.mjs). */
  indexNowKey?: string;
}

/** Every file of the site except `index.html` (Vite builds that; see `homeShell` and `homeJsonLd`). */
export async function buildSite(site: SiteInfo, opts: SiteOptions): Promise<SiteFile[]> {
  const engine = await createEngine();
  const examples = await buildExamples(engine, (file) => {
    const note = EXAMPLE_NOTES[file];
    if (!note) throw new Error(`examples/${file} has no notes in build/site/exampleNotes.ts`);
    return note.traces;
  });
  const files: SiteFile[] = [];
  const images = new Map<string, string[]>();
  const toPng = await loadRaster();
  const examplePages = examples.map((e) => {
    const { page, files: own } = examplePage(e, site, examples, toPng);
    files.push(...own);
    images.set(page.path, own.filter((f) => f.fileName.endsWith(".svg")).map((f) => `${site.url}/${f.fileName}`));
    return page;
  });
  const guides = await buildGuides(engine, site);
  files.push(...guides.files);
  for (const [k, v] of guides.images) images.set(k, v);
  const pages = [...contentPages(site), ...docsPages(), ...guides.pages, examplesIndex(examples), ...examplePages];
  const paths = new Set<string>();
  for (const p of pages) {
    if (paths.has(p.path)) throw new Error(`two pages at ${p.path}`);
    paths.add(p.path);
    files.push({ fileName: `${p.path.slice(1)}index.html`, source: renderPage(p, site) });
  }
  files.push({ fileName: "404.html", source: renderPage(notFoundPage(), site) });
  files.push({ fileName: "site.css", source: SITE_CSS });
  files.push({
    fileName: "sitemap.xml",
    source: sitemap(site, [
      { path: "/", lastmod: opts.lastmod(HOME_SOURCES), priority: 1, images: [`${site.url}/og-image.png`] },
      ...pages.map((p) => ({ path: p.path, lastmod: opts.lastmod(p.sources), priority: p.priority ?? 0.5, images: images.get(p.path) ?? [] })),
    ]),
  });
  files.push({ fileName: "robots.txt", source: ["User-agent: *", "Allow: /", "", `Sitemap: ${site.url}/sitemap.xml`, ""].join("\n") });
  files.push({ fileName: "llms.txt", source: llmsTxt(site, pages) });
  if (opts.indexNowKey) files.push({ fileName: `${opts.indexNowKey}.txt`, source: opts.indexNowKey });
  return files;
}
