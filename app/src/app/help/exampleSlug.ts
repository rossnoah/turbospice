/**
 * Web addresses of the example circuits: each has a page on the site
 * (`/examples/<slug>/`, build/site) whose button opens it in the app with
 * `/?example=<slug>`.
 */

/** `rc_lowpass_ac.asc` → `rc-lowpass-ac`. */
export const exampleSlug = (file: string): string =>
  file
    .replace(/\.asc$/i, "")
    .replace(/[^a-z0-9]+/gi, "-")
    .toLowerCase();

/** The example file a page address asks for (`?example=rc-lowpass-ac`), if it names one of `files`. */
export function exampleFromSearch(search: string, files: readonly string[]): string | undefined {
  const want = new URLSearchParams(search).get("example")?.toLowerCase();
  return want ? files.find((f) => exampleSlug(f) === want || f.toLowerCase() === want) : undefined;
}

/** `search` without the `example` parameter (the address after the example opened). */
export function withoutExample(search: string): string {
  const q = new URLSearchParams(search);
  q.delete("example");
  const s = q.toString();
  return s ? `?${s}` : "";
}
