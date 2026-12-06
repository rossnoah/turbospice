/**
 * Vite plugin for the published web app (`vite build --mode web`): everything
 * a search engine reads. Does nothing in other modes (the desktop app isn't
 * crawled).
 *
 * - `index.html` (the app, at `/`): fills in the title, description and
 *   schema.org data, and puts a static heading, description and site links
 *   in `#root` until the app's script replaces them.
 * - The static pages around it (build/site): features, download,
 *   compatibility, docs, one page per example circuit, a 404 page, and
 *   `sitemap.xml`, `robots.txt` and `llms.txt`.
 *
 * Settings, all optional except the first (`.env`):
 * - `VITE_SITE_URL`: the site's address.
 * - `VITE_GOOGLE_SITE_VERIFICATION`, `VITE_BING_SITE_VERIFICATION`: the
 *   tokens Google Search Console and Bing Webmaster Tools ask for.
 * - `VITE_INDEXNOW_KEY`: an IndexNow key (8 to 128 letters, digits or
 *   dashes); the deploy script then tells search engines what changed.
 */
import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { loadEnv, type Plugin } from "vite";
import { DISCORD_URL, GITHUB_URL } from "../src/app/links";
import { buildSite, HOME_DESCRIPTION, HOME_TITLE, homeJsonLd, homeShell, type SiteInfo } from "./site";
import { esc, jsonLdTag } from "./site/html";

const appDir = join(dirname(new URL(import.meta.url).pathname), "..");
const repoRoot = join(appDir, "..");

/** The day the newest commit touched any of `sources` (repo paths); today outside a git checkout. */
function gitDate(sources: string[]): string {
  try {
    const out = execFileSync("git", ["log", "-1", "--format=%cs", "--", ...sources], { cwd: repoRoot, encoding: "utf8", stdio: ["ignore", "pipe", "ignore"] }).trim();
    if (/^\d{4}-\d{2}-\d{2}$/.test(out)) return out;
  } catch {
    // Not a checkout (a source archive): fall through.
  }
  return new Date().toISOString().slice(0, 10);
}

export function siteSeo(): Plugin {
  let web = false;
  let site: SiteInfo | null = null;
  let indexNowKey: string | undefined;
  return {
    name: "tspice-site-seo",
    config(_, env) {
      web = env.mode === "web";
      const vars = loadEnv(env.mode, process.cwd(), "VITE_");
      const url = (vars.VITE_SITE_URL ?? "").replace(/\/+$/, "");
      if (!url) return;
      const verify: [string, string | undefined][] = [
        ["google-site-verification", vars.VITE_GOOGLE_SITE_VERIFICATION],
        ["msvalidate.01", vars.VITE_BING_SITE_VERIFICATION],
      ];
      const key = vars.VITE_INDEXNOW_KEY;
      indexNowKey = key && /^[A-Za-z0-9-]{8,128}$/.test(key) ? key : undefined;
      site = {
        url,
        version: (JSON.parse(readFileSync(join(appDir, "package.json"), "utf8")) as { version: string }).version,
        discord: DISCORD_URL,
        github: GITHUB_URL,
        verification: verify.map(([name, v]) => (v ? `<meta name="${name}" content="${esc(v)}">\n` : "")).join(""),
      };
    },
    transformIndexHtml(html) {
      if (!web || !site) return html;
      return html
        .replace(/<title>[^<]*<\/title>/, `<title>${esc(HOME_TITLE)}</title>`)
        .replace(/(<meta\s+name="description"\s+content=")[^"]*(")/, `$1${esc(HOME_DESCRIPTION)}$2`)
        .replace(/(<meta (?:property="og:title"|name="twitter:title") content=")[^"]*(")/g, `$1${esc(HOME_TITLE)}$2`)
        .replace("</head>", `${site.verification}${jsonLdTag(homeJsonLd(site))}\n  </head>`)
        .replace('<div id="root"></div>', `<div id="root">${homeShell()}</div>`);
    },
    async generateBundle() {
      if (!web) return;
      if (!site) {
        this.warn("VITE_SITE_URL is not set: no site pages, robots.txt or sitemap.xml");
        return;
      }
      for (const f of await buildSite(site, { lastmod: gitDate, indexNowKey })) this.emitFile({ type: "asset", fileName: f.fileName, source: f.bytes ?? f.source });
    },
  };
}
