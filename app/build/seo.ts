/**
 * Vite plugin for the published web app (`vite build --mode web`): emits
 * `robots.txt` and `sitemap.xml` for `VITE_SITE_URL` (see `.env`). The meta,
 * Open Graph and JSON-LD tags are in `index.html`, where Vite fills in
 * `%VITE_SITE_URL%`. Does nothing in other modes (the desktop app isn't crawled).
 */
import { loadEnv, type Plugin } from "vite";

export function siteSeo(): Plugin {
  let web = false;
  let site = "";
  return {
    name: "tspice-site-seo",
    config(_, env) {
      web = env.mode === "web";
      site = (loadEnv(env.mode, process.cwd(), "VITE_").VITE_SITE_URL ?? "").replace(/\/+$/, "");
    },
    generateBundle() {
      if (!web) return;
      if (!site) {
        this.warn("VITE_SITE_URL is not set: no robots.txt or sitemap.xml");
        return;
      }
      const robots = ["User-agent: *", "Allow: /", "", `Sitemap: ${site}/sitemap.xml`, ""].join("\n");
      const today = new Date().toISOString().slice(0, 10);
      const sitemap = [
        `<?xml version="1.0" encoding="UTF-8"?>`,
        `<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">`,
        `  <url><loc>${site}/</loc><lastmod>${today}</lastmod><changefreq>weekly</changefreq><priority>1.0</priority></url>`,
        `</urlset>`,
        ``,
      ].join("\n");
      this.emitFile({ type: "asset", fileName: "robots.txt", source: robots });
      this.emitFile({ type: "asset", fileName: "sitemap.xml", source: sitemap });
    },
  };
}
