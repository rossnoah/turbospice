/**
 * The site's page shell: every static page (features, docs, examples…) is
 * plain HTML with one shared stylesheet and no script, so it reads the same
 * to a crawler as to a visitor. The app itself is `/` (index.html).
 */

export const esc = (t: string): string => t.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");

export interface Crumb {
  name: string;
  /** Site path, e.g. `/docs/`. */
  path: string;
}

export interface Page {
  /** Site path ending in `/` (served from `<path>index.html`), or `/404.html`. */
  path: string;
  /** `<title>`: about 50 to 60 characters, the page's own words first. */
  title: string;
  /** Meta description: one or two sentences, up to about 160 characters. */
  description: string;
  h1: string;
  /** Lead paragraph under the heading (plain text). */
  lead?: string;
  /** The article's HTML. */
  body: string;
  /** Trail from the home page to this page's parent. */
  crumbs?: Crumb[];
  /** Extra schema.org objects (the breadcrumb list is added). */
  jsonLd?: object[];
  /** Repo paths this page is made from: the newest commit among them dates the page. */
  sources: string[];
  /** Sitemap priority (0 to 1). */
  priority?: number;
  noindex?: boolean;
  /** Open Graph type. */
  ogType?: "website" | "article";
  /** Link-preview image (1200 x 630 PNG) as a site path, with its alt text; the site's own image when absent. */
  ogImage?: { path: string; alt: string };
}

export interface SiteInfo {
  /** `https://turbospice.net`, no trailing slash. */
  url: string;
  version: string;
  discord: string;
  github: string;
  /** `<meta>` tags proving ownership to search consoles. */
  verification: string;
}

const NAV: [string, string][] = [
  ["Features", "/features/"],
  ["Examples", "/examples/"],
  ["Docs", "/docs/"],
  ["AI", "/ai/"],
  ["Download", "/download/"],
  ["FAQ", "/faq/"],
];

const FOOT: [string, [string, string][]][] = [
  [
    "Product",
    [
      ["Open TurboSpice", "/"],
      ["Features", "/features/"],
      ["Download for desktop", "/download/"],
      ["For Mac", "/spice-simulator-for-mac/"],
      ["For Linux", "/spice-simulator-for-linux/"],
      ["AI assistants (MCP)", "/ai/"],
      ["FAQ", "/faq/"],
    ],
  ],
  [
    "Compatibility",
    [
      ["LTspice alternative", "/ltspice-alternative/"],
      ["Open .asc files online", "/open-asc-file-online/"],
      ["KiCad simulation", "/kicad/"],
      ["Online circuit simulator", "/online-circuit-simulator/"],
    ],
  ],
  [
    "Learn",
    [
      ["Example circuits", "/examples/"],
      ["User guide", "/docs/user-guide/"],
      ["SPICE directives", "/docs/spice-directives/"],
      ["SPICE functions", "/docs/spice-functions/"],
      ["Circuit elements", "/docs/spice-elements/"],
      ["Simulator options", "/docs/spice-options/"],
    ],
  ],
];

export const TRADEMARKS =
  "LTspice is a registered trademark of Analog Devices, Inc. KiCad is a trademark of the KiCad project. TurboSpice is an independent product, not affiliated with or endorsed by either.";

/** A `<script type="application/ld+json">` for `data` (safe inside HTML). */
export const jsonLdTag = (data: object): string => `<script type="application/ld+json">${JSON.stringify(data).replace(/</g, "\\u003c")}</script>`;

export function breadcrumbLd(site: SiteInfo, crumbs: Crumb[]): object {
  return {
    "@context": "https://schema.org",
    "@type": "BreadcrumbList",
    itemListElement: crumbs.map((c, i) => ({ "@type": "ListItem", position: i + 1, name: c.name, item: site.url + c.path })),
  };
}

export function renderPage(p: Page, site: SiteInfo): string {
  const url = site.url + (p.path === "/404.html" ? "/" : p.path);
  const trail: Crumb[] = [{ name: "TurboSpice", path: "/" }, ...(p.crumbs ?? []), { name: p.h1, path: p.path }];
  const ld = p.noindex ? [] : [breadcrumbLd(site, trail), ...(p.jsonLd ?? [])];
  const crumbs = trail
    .slice(0, -1)
    .map((c) => `<a href="${c.path}">${esc(c.name)}</a>`)
    .join(" <span aria-hidden=\"true\">›</span> ");
  const img = site.url + (p.ogImage?.path ?? "/og-image.png");
  const imgAlt = p.ogImage?.alt ?? "TurboSpice: a schematic and its simulated waveforms";
  return `<!doctype html>
<html lang="en">
<head>
<meta charset="UTF-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>${esc(p.title)}</title>
<meta name="description" content="${esc(p.description)}">
<meta name="robots" content="${p.noindex ? "noindex" : "index, follow, max-image-preview:large"}">
${p.noindex ? "" : `<link rel="canonical" href="${url}">\n`}<meta name="theme-color" content="#0b1a4a">
<meta name="color-scheme" content="light dark">
<link rel="icon" type="image/svg+xml" href="/favicon.svg">
<link rel="icon" type="image/png" sizes="32x32" href="/favicon-32.png">
<link rel="apple-touch-icon" href="/apple-touch-icon.png">
<link rel="stylesheet" href="/site.css">
<meta property="og:type" content="${p.ogType ?? "website"}">
<meta property="og:site_name" content="TurboSpice">
<meta property="og:url" content="${url}">
<meta property="og:title" content="${esc(p.title)}">
<meta property="og:description" content="${esc(p.description)}">
<meta property="og:image" content="${img}">
<meta property="og:image:width" content="1200">
<meta property="og:image:height" content="630">
<meta property="og:image:alt" content="${esc(imgAlt)}">
<meta name="twitter:card" content="summary_large_image">
<meta name="twitter:title" content="${esc(p.title)}">
<meta name="twitter:description" content="${esc(p.description)}">
<meta name="twitter:image" content="${img}">
${site.verification}${ld.map(jsonLdTag).join("\n")}
</head>
<body>
<a class="skip" href="#main">Skip to content</a>
<header class="top">
<div class="wrap bar">
<a class="brand" href="/" aria-label="TurboSpice home"><img src="/favicon.svg" alt="" width="28" height="28"><span>TurboSpice</span></a>
<nav aria-label="Site">${NAV.map(([t, h]) => `<a href="${h}"${p.path.startsWith(h) ? ' aria-current="true"' : ""}>${t}</a>`).join("")}</nav>
<a class="btn small" href="/">Open the app</a>
</div>
</header>
<main id="main" class="wrap">
${p.path === "/404.html" ? "" : `<nav class="crumbs" aria-label="Breadcrumb">${crumbs}</nav>\n`}<article>
<h1>${esc(p.h1)}</h1>
${p.lead ? `<p class="lead">${esc(p.lead)}</p>\n` : ""}${p.body}
</article>
</main>
<footer class="foot">
<div class="wrap cols">
${FOOT.map(([h, links]) => `<div><h2>${h}</h2><ul>${links.map(([t, href]) => `<li><a href="${href}">${t}</a></li>`).join("")}</ul></div>`).join("\n")}
<div><h2>Community</h2><ul><li><a href="${site.discord}" rel="noopener">Discord</a></li><li><a href="${site.github}" rel="noopener">GitHub</a></li></ul></div>
</div>
<div class="wrap legal"><p>© TurboSpice. Version ${esc(site.version)}.</p><p>${TRADEMARKS}</p></div>
</footer>
</body>
</html>
`;
}

export const SITE_CSS = `:root{--bg:#fff;--fg:#16181d;--mut:#5b616e;--line:#e2e5ea;--soft:#f5f7fa;--brand:#1e40af;--brand-fg:#fff;--link:#1d4ed8;--code:#f1f3f7}
@media (prefers-color-scheme:dark){:root{--bg:#0d1117;--fg:#e6e8ec;--mut:#9aa3b2;--line:#273041;--soft:#141b27;--brand:#3b63e0;--link:#8ab0ff;--code:#182031}}
*{box-sizing:border-box}
html{-webkit-text-size-adjust:100%}
body{margin:0;background:var(--bg);color:var(--fg);font:16px/1.6 system-ui,-apple-system,"Segoe UI",Roboto,Helvetica,Arial,sans-serif}
.wrap{max-width:1040px;margin:0 auto;padding:0 20px}
a{color:var(--link)}
.skip{position:absolute;left:-999px}.skip:focus{left:8px;top:8px;background:var(--bg);padding:8px;z-index:9}
.top{border-bottom:1px solid var(--line);background:var(--bg);position:sticky;top:0;z-index:5}
.bar{display:flex;align-items:center;gap:20px;min-height:56px;flex-wrap:wrap}
.brand{display:flex;align-items:center;gap:9px;font-weight:700;font-size:18px;color:var(--fg);text-decoration:none}
.brand img{border-radius:6px}
.top nav{display:flex;gap:4px;flex:1;flex-wrap:wrap}
.top nav a{color:var(--fg);text-decoration:none;padding:6px 10px;border-radius:6px;font-size:15px}
.top nav a:hover,.top nav a[aria-current]{background:var(--soft)}
.btn{display:inline-block;background:var(--brand);color:var(--brand-fg);text-decoration:none;font-weight:600;padding:11px 20px;border-radius:8px}
.btn:hover{filter:brightness(1.1)}
.btn.small{padding:7px 14px;font-size:14px}
.btn.ghost{background:transparent;color:var(--fg);border:1px solid var(--line)}
.cta{display:flex;gap:12px;flex-wrap:wrap;margin:22px 0}
.crumbs{font-size:14px;color:var(--mut);margin:18px 0 0}
.crumbs a{color:var(--mut)}
article{padding:8px 0 56px}
h1{font-size:clamp(28px,4.4vw,40px);line-height:1.15;margin:14px 0 12px;letter-spacing:-.01em}
h2{font-size:24px;line-height:1.25;margin:40px 0 10px}
h3{font-size:18px;margin:26px 0 6px}
h2[id],h3[id]{scroll-margin-top:72px}
.lead{font-size:19px;color:var(--mut);max-width:760px;margin:0 0 8px}
p,ul,ol,dl{max-width:760px}
li{margin:4px 0}
code,pre,kbd{font-family:ui-monospace,SFMono-Regular,Menlo,Consolas,monospace;font-size:14px}
code{background:var(--code);padding:1px 5px;border-radius:4px}
kbd{border:1px solid var(--line);border-bottom-width:2px;border-radius:4px;padding:0 5px;background:var(--soft);white-space:nowrap}
pre{background:var(--code);padding:14px 16px;border-radius:8px;overflow-x:auto;line-height:1.45;max-width:100%}
pre code{background:none;padding:0}
table{border-collapse:collapse;width:100%;margin:14px 0;font-size:15px;display:block;overflow-x:auto}
th,td{text-align:left;padding:8px 12px;border-bottom:1px solid var(--line);vertical-align:top}
th{background:var(--soft);font-weight:600;white-space:nowrap}
td code{white-space:nowrap}
.grid{display:grid;grid-template-columns:repeat(auto-fill,minmax(280px,1fr));gap:16px;margin:18px 0;padding:0;list-style:none;max-width:none}
.card{border:1px solid var(--line);border-radius:10px;padding:16px 18px;background:var(--bg);margin:0}
.card h3{margin:0 0 6px;font-size:17px}
.card p{margin:0;color:var(--mut);font-size:15px}
.card .tag{font-size:12px;text-transform:uppercase;letter-spacing:.05em;color:var(--mut)}
a.card{display:block;color:inherit;text-decoration:none}
a.card:hover{border-color:var(--brand)}
figure{margin:18px 0;max-width:none}
figure img{display:block;max-width:100%;height:auto;border:1px solid var(--line);border-radius:8px;background:#fff}
figcaption{font-size:14px;color:var(--mut);margin-top:6px}
.note{border-left:3px solid var(--brand);background:var(--soft);padding:10px 16px;border-radius:0 8px 8px 0;max-width:760px}
.toc{columns:3 200px;max-width:none;padding-left:18px;font-size:15px}
dt{font-weight:600;margin-top:14px}
dd{margin:2px 0 0}
dt code{font-size:15px}
.foot{border-top:1px solid var(--line);background:var(--soft);padding:32px 0 24px;font-size:14px}
.cols{display:grid;grid-template-columns:repeat(auto-fit,minmax(170px,1fr));gap:24px}
.foot h2{font-size:13px;text-transform:uppercase;letter-spacing:.06em;color:var(--mut);margin:0 0 8px}
.foot ul{list-style:none;padding:0;margin:0}
.foot a{color:var(--fg);text-decoration:none}.foot a:hover{text-decoration:underline}
.legal{color:var(--mut);margin-top:24px}
.legal p{max-width:none;margin:4px 0}
@media (max-width:640px){.top{position:static}.top nav{order:3;flex-basis:100%;padding-bottom:8px}.bar{gap:10px}.btn.small{margin-left:auto}}
`;
