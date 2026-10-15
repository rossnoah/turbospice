/**
 * The browser build's "Download app" button in the title bar, and its picker:
 * the installer for the visitor's system first, then every other one.
 */
import { Check, ChevronRight, Download } from "lucide-react";
import { useEffect, useRef, useState, type ComponentType, type SVGProps } from "react";
import { Store, useStore } from "../util/store";
import { detectOs, DOWNLOAD_URL, INSTALLERS, installerUrl, latestRelease, primaryInstaller, type DesktopOs, type Installer, type Release } from "./downloads";
import { AppleMark, LinuxMark, WindowsMark } from "./osMarks";
import { openUrl } from "./platformOps";
import "./downloadApp.css";

const pickerOpen = new Store(false);
let mounted = 0;

/** Help › Download the Desktop App: the picker, or (no title bar, e.g. on phones) the likeliest installer. */
export function openDownloadPicker(): void {
  if (mounted) pickerOpen.set(true);
  else void openUrl(installerUrl(primaryInstaller(detectOs())));
}

const MARK: Record<DesktopOs, ComponentType<SVGProps<SVGSVGElement>>> = { mac: AppleMark, windows: WindowsMark, linux: LinuxMark };
const OS_NAME: Record<DesktopOs, string> = { mac: "macOS", windows: "Windows", linux: "Linux" };

const PERKS = ["Runs simulations with the native engine", "Opens and saves files anywhere on your disk", "Works offline", "Lets AI assistants work on your designs over MCP"];

function OsMark({ os, size = 16 }: { os: DesktopOs; size?: number }) {
  const M = MARK[os];
  return <M width={size} height={size} className="dl-mark" />;
}

const fmtDate = (d: Date) => d.toLocaleDateString(undefined, { day: "numeric", month: "short", year: "numeric" });

function Picker({ onClose }: { onClose: () => void }) {
  const os = detectOs();
  const primary = primaryInstaller(os);
  const others = INSTALLERS.filter((i) => i !== primary);
  const [release, setRelease] = useState<Release | null | undefined>(undefined);
  useEffect(() => {
    let live = true;
    void latestRelease().then((r) => live && setRelease(r));
    return () => {
      live = false;
    };
  }, []);

  const get = (i: Installer) => {
    void openUrl(installerUrl(i));
    onClose();
  };

  return (
    <div className="dl-panel" role="dialog" aria-label="Download TurboSpice">
      <header className="dl-head">
        <span className="ts-logo dl-logo" aria-hidden />
        <div>
          <strong>TurboSpice for desktop</strong>
          <span className="dl-dim">{release ? `Version ${release.version}${release.date ? ` · ${fmtDate(release.date)}` : ""}` : release === null ? "Free download" : " "}</span>
        </div>
      </header>

      <button className="dl-primary" onClick={() => get(primary)} autoFocus>
        <OsMark os={primary.os} size={22} />
        <span className="dl-primary-text">
          <b>Download for {OS_NAME[primary.os]}</b>
          <span>
            {primary.format} · {primary.detail}
          </span>
        </span>
        <Download size={16} />
      </button>
      {primary.os === "windows" && <p className="dl-note">Windows may say it protected your PC. Choose More info, then Run anyway.</p>}
      {!os && <p className="dl-note">Installers are for computers. Open turbospice.net on one to download.</p>}

      <ul className="dl-perks">
        {PERKS.map((p) => (
          <li key={p}>
            <Check size={13} />
            {p}
          </li>
        ))}
      </ul>

      <div className="dl-section">Other downloads</div>
      <ul className="dl-list">
        {others.map((i) => (
          <li key={i.id}>
            <button className="dl-row" onClick={() => get(i)}>
              <OsMark os={i.os} />
              <span className="dl-row-text">
                <b>{i.title}</b>
                <span>{i.detail}</span>
              </span>
              <span className="dl-format">{i.format}</span>
              <ChevronRight size={14} className="dl-chev" />
            </button>
          </li>
        ))}
      </ul>

      {release && (
        <footer className="dl-foot">
          <a
            href={`${DOWNLOAD_URL}/releases/${release.version}/SHA256SUMS.txt`}
            onClick={(e) => {
              e.preventDefault();
              void openUrl(e.currentTarget.href);
            }}
          >
            SHA-256 checksums
          </a>
        </footer>
      )}
    </div>
  );
}

export function DownloadAppButton() {
  const open = useStore(pickerOpen);
  const root = useRef<HTMLDivElement>(null);

  useEffect(() => {
    mounted++;
    return () => {
      mounted--;
    };
  }, []);

  useEffect(() => {
    if (!open) return;
    const away = (e: PointerEvent) => {
      if (!root.current?.contains(e.target as Node)) pickerOpen.set(false);
    };
    const esc = (e: KeyboardEvent) => {
      if (e.key === "Escape") pickerOpen.set(false);
    };
    window.addEventListener("pointerdown", away, true);
    window.addEventListener("keydown", esc, true);
    return () => {
      window.removeEventListener("pointerdown", away, true);
      window.removeEventListener("keydown", esc, true);
    };
  }, [open]);

  return (
    <div ref={root} className="dl-anchor">
      <button className={`dl-btn${open ? " open" : ""}`} onClick={() => pickerOpen.set(!open)} aria-haspopup="dialog" aria-expanded={open}>
        <Download size={13} />
        <span>Download app</span>
      </button>
      {open && <Picker onClose={() => pickerOpen.set(false)} />}
    </div>
  );
}
