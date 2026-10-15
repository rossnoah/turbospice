/**
 * The desktop installers on the download site, which `pnpm release`
 * (scripts/release.mjs) publishes under fixed names in `latest/`.
 */

/** Where installers and the updater manifest (latest.json) live. */
export const DOWNLOAD_URL = "https://download.turbospice.net";

export type DesktopOs = "mac" | "windows" | "linux";

export interface Installer {
  id: string;
  os: DesktopOs;
  title: string;
  detail: string;
  format: string;
  /** Its fixed name in `latest/`. */
  file: string;
}

export const INSTALLERS: Installer[] = [
  { id: "mac", os: "mac", title: "macOS", detail: "Apple silicon and Intel · macOS 11+", format: ".dmg", file: "TurboSpice-mac.dmg" },
  { id: "windows", os: "windows", title: "Windows", detail: "64-bit installer · Windows 10+", format: ".exe", file: "TurboSpice-windows-x64-setup.exe" },
  { id: "appimage", os: "linux", title: "Linux", detail: "AppImage · x86-64", format: ".AppImage", file: "TurboSpice-linux-x86_64.AppImage" },
  { id: "deb", os: "linux", title: "Debian and Ubuntu", detail: "Package · x86-64", format: ".deb", file: "TurboSpice-linux-amd64.deb" },
];

export const installerUrl = (i: Installer): string => `${DOWNLOAD_URL}/latest/${i.file}`;

/** The visitor's desktop system, or null on phones and tablets (no installer runs there). */
export function detectOs(ua = navigator.userAgent, touchPoints = navigator.maxTouchPoints ?? 0): DesktopOs | null {
  if (/Android|iPhone|iPad|iPod/i.test(ua)) return null;
  // iPadOS asks for desktop pages as a Mac; only it has a touch screen.
  if (/Macintosh/i.test(ua)) return touchPoints > 1 ? null : "mac";
  if (/Windows/i.test(ua)) return "windows";
  if (/Linux|X11|CrOS/i.test(ua)) return "linux";
  return null;
}

/** The installer to offer first: the visitor's system, else macOS. */
export function primaryInstaller(os: DesktopOs | null): Installer {
  return INSTALLERS.find((i) => i.os === os) ?? INSTALLERS[0];
}

export interface Release {
  version: string;
  date: Date | null;
}

let release: Promise<Release | null> | null = null;

/** The published version, from the updater manifest (null before the first release, or offline). */
export function latestRelease(): Promise<Release | null> {
  release ??= fetch(`${DOWNLOAD_URL}/latest.json`, { cache: "no-cache" })
    .then((r) => (r.ok ? r.json() : null))
    .then((m: { version?: string; pub_date?: string } | null) => (m?.version ? { version: m.version, date: m.pub_date ? new Date(m.pub_date) : null } : null))
    .catch(() => null);
  return release;
}
