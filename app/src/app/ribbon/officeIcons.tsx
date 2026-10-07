/**
 * Multi-coloured command icons in the Office 2010–2016 manner: each icon is a
 * small picture with two or three colours (a yellow folder with a blue arrow,
 * a blue floppy with a white label, a green Run triangle…), not a monochrome
 * glyph. Our own drawings on a 24×24 grid; no third-party artwork.
 *
 * `officeIcon(commandId)` returns the picture for a command (matched on the
 * part after the dot, e.g. `sch.zoomFit` → `zoomFit`), or undefined, in which
 * case `ColorIcon` falls back to a two-hue duotone of the lucide glyph.
 */
import type { JSX, ReactNode } from "react";

export type OfficeIcon = (p: { size?: number; className?: string }) => JSX.Element;

function pic(children: ReactNode): OfficeIcon {
  const P = ({ size = 24, className }: { size?: number; className?: string }) => (
    <svg width={size} height={size} viewBox="0 0 24 24" fill="none" strokeLinecap="round" strokeLinejoin="round" className={className} aria-hidden="true" data-office-icon="">
      {children}
    </svg>
  );
  return P;
}

// Shared palette (Office-like, readable on light and dark ribbons).
const C = {
  paper: "#ffffff",
  paperEdge: "#7a8594",
  blue: "#2b7cd3",
  blueDark: "#1a5aa6",
  blueLight: "#cfe3fa",
  green: "#2e9e3e",
  greenDark: "#1b7a2a",
  greenLight: "#c9efcf",
  red: "#d9363e",
  redDark: "#a4262c",
  orange: "#e8833a",
  gold: "#f2c14e",
  goldDark: "#b88a16",
  purple: "#8a63c8",
  purpleDark: "#5f3f9c",
  gray: "#6b7685",
  grayLight: "#d9dee5",
  teal: "#11a3a8",
  brown: "#8a5a2b",
  ink: "#26313d",
};

const page = (
  <>
    <path d="M5 2.5h9.5l4.5 4.5v14.5H5z" fill={C.paper} stroke={C.paperEdge} strokeWidth="1.1" />
    <path d="M14.5 2.5V7H19" fill={C.blueLight} stroke={C.paperEdge} strokeWidth="1.1" />
  </>
);

const magnifier = (lens: ReactNode = null) => (
  <>
    <path d="M14.2 14.2l6.3 6.3" stroke={C.brown} strokeWidth="3.2" />
    <circle cx="9.5" cy="9.5" r="6.6" fill={C.blueLight} stroke={C.blueDark} strokeWidth="1.8" />
    <path d="M6.2 7.4a4 4 0 0 1 2.4-2.1" stroke="#fff" strokeWidth="1.3" />
    {lens}
  </>
);

const ICONS: Record<string, OfficeIcon> = {
  new: pic(
    <>
      {page}
      <path d="M8 12h7M8 15h7M8 18h4.5" stroke={C.blue} strokeWidth="1.2" />
      <path d="M18.5 13.5l1 2.2 2.3.3-1.7 1.6.4 2.3-2-1.1-2 1.1.4-2.3-1.7-1.6 2.3-.3z" fill={C.gold} stroke={C.goldDark} strokeWidth=".8" />
    </>,
  ),
  open: pic(
    <>
      <path d="M2 6.5h7l2 2h9.5v11H2z" fill={C.gold} stroke={C.goldDark} strokeWidth="1.1" />
      <path d="M2 19.5l3-8h18l-3 8z" fill="#f8d77e" stroke={C.goldDark} strokeWidth="1.1" />
      <path d="M15 2.8v6.4M12.2 5.6 15 2.8l2.8 2.8" stroke={C.green} strokeWidth="2" />
    </>,
  ),
  save: pic(
    <>
      <path d="M3 3h15l3 3v15H3z" fill={C.blue} stroke={C.blueDark} strokeWidth="1.1" />
      <rect x="6.5" y="3.6" width="10" height="6" fill={C.paper} stroke={C.blueDark} strokeWidth=".9" />
      <rect x="13" y="4.6" width="2" height="4" fill={C.blueDark} />
      <rect x="6" y="13" width="12" height="7.5" rx=".6" fill={C.grayLight} stroke={C.blueDark} strokeWidth=".9" />
      <path d="M8 15.5h8M8 18h8" stroke={C.gray} strokeWidth=".9" />
    </>,
  ),
  saveAs: pic(
    <>
      <path d="M3 3h13l3 3v6H3z" fill={C.blue} stroke={C.blueDark} strokeWidth="1.1" />
      <path d="M3 12v9h9" stroke={C.blueDark} strokeWidth="1.1" fill={C.blue} />
      <rect x="6.5" y="3.6" width="8.5" height="5.2" fill={C.paper} stroke={C.blueDark} strokeWidth=".9" />
      <path d="M13 21l1-3.5 6.5-6.5 2.5 2.5-6.5 6.5z" fill={C.gold} stroke={C.goldDark} strokeWidth="1" />
      <path d="M13 21l1-3.5 2.5 2.5z" fill={C.ink} />
    </>,
  ),
  print: pic(
    <>
      <path d="M6.5 2.5h9l2 2v5h-11z" fill={C.paper} stroke={C.paperEdge} strokeWidth="1" />
      <rect x="2.5" y="9" width="19" height="8.5" rx="1.6" fill={C.gray} stroke="#454e5a" strokeWidth="1" />
      <circle cx="18.2" cy="11.8" r=".9" fill={C.green} />
      <path d="M6.5 15h11v6.5h-11z" fill={C.paper} stroke={C.paperEdge} strokeWidth="1" />
      <path d="M8.5 17.5h7M8.5 19.5h5" stroke={C.blue} strokeWidth=".9" />
    </>,
  ),
  printPreview: pic(
    <>
      {page}
      <path d="M17 17l4.5 4.5" stroke={C.brown} strokeWidth="2.6" />
      <circle cx="13.5" cy="13.5" r="4.3" fill={C.blueLight} stroke={C.blueDark} strokeWidth="1.5" />
    </>,
  ),
  exportPdf: pic(
    <>
      {page}
      <rect x="2" y="12" width="15" height="7.5" rx="1.2" fill={C.red} stroke={C.redDark} strokeWidth=".9" />
      <text x="9.5" y="18" textAnchor="middle" fontSize="6.2" fontWeight="700" fontFamily="Arial, sans-serif" fill="#fff">
        PDF
      </text>
    </>,
  ),
  run: pic(
    <>
      <path d="M5.5 3.2v17.6c0 .8.9 1.3 1.6.8l13.2-8.8c.6-.4.6-1.2 0-1.6L7.1 2.4c-.7-.5-1.6 0-1.6.8z" fill={C.green} stroke={C.greenDark} strokeWidth="1.2" />
      <path d="M8 6.5v5l6-3.7" fill="#7fd68b" opacity=".85" />
    </>,
  ),
  stop: pic(
    <>
      <rect x="4" y="4" width="16" height="16" rx="2.6" fill={C.red} stroke={C.redDark} strokeWidth="1.2" />
      <path d="M6.6 7.5a2 2 0 0 1 1.6-1.4h7" stroke="#f6a5a8" strokeWidth="1.4" />
    </>,
  ),
  undo: pic(
    <>
      <path d="M9 4.5 3.5 9.5 9 14.5" fill={C.blue} stroke={C.blueDark} strokeWidth="1.4" />
      <path d="M4.5 9.5h9.5a6 6 0 0 1 0 12H10" stroke={C.blue} strokeWidth="3" />
    </>,
  ),
  redo: pic(
    <>
      <path d="M15 4.5l5.5 5-5.5 5" fill={C.blue} stroke={C.blueDark} strokeWidth="1.4" />
      <path d="M19.5 9.5H10a6 6 0 0 0 0 12h4" stroke={C.blue} strokeWidth="3" />
    </>,
  ),
  zoomFit: pic(
    <>
      {magnifier(<path d="M6.8 9.5h5.4M9.5 6.8v5.4" stroke={C.green} strokeWidth="1.6" />)}
      <path d="M1.5 5V1.5H5M23 19v3.5h-3.5" stroke={C.orange} strokeWidth="1.5" />
    </>,
  ),
  zoomArea: pic(
    <>
      <rect x="1.5" y="1.5" width="12" height="9" stroke={C.orange} strokeWidth="1.2" strokeDasharray="2 1.6" />
      {magnifier(<path d="M6.8 9.5h5.4M9.5 6.8v5.4" stroke={C.green} strokeWidth="1.6" />)}
    </>,
  ),
  zoomIn: pic(magnifier(<path d="M6.8 9.5h5.4M9.5 6.8v5.4" stroke={C.green} strokeWidth="1.8" />)),
  zoomBack: pic(magnifier(<path d="M6.6 9.5h5.8" stroke={C.red} strokeWidth="1.8" />)),
  find: pic(magnifier()),
  wire: pic(
    <>
      <path d="M3.5 19.5V8.5h8v7h9" stroke={C.blueDark} strokeWidth="2" />
      <circle cx="3.5" cy="19.5" r="2" fill={C.red} stroke={C.redDark} strokeWidth=".8" />
      <circle cx="20.5" cy="15.5" r="2" fill={C.red} stroke={C.redDark} strokeWidth=".8" />
      <circle cx="11.5" cy="8.5" r="1.5" fill={C.blueDark} />
    </>,
  ),
  component: pic(
    <>
      <path d="M8 3v3M12 3v3M16 3v3M8 18v3M12 18v3M16 18v3" stroke="#9aa3ad" strokeWidth="1.7" />
      <rect x="4.5" y="5.5" width="15" height="13" rx="1.4" fill="#3a4350" stroke={C.ink} strokeWidth="1" />
      <circle cx="7.3" cy="8.3" r="1" fill={C.gold} />
      <path d="M8 13.5h8" stroke={C.purple} strokeWidth="1.6" />
      <path d="M9.5 11h5" stroke="#8fa0b3" strokeWidth="1" />
    </>,
  ),
  netname: pic(
    <>
      <path d="M2.5 7.5h12l5.5 4.5-5.5 4.5h-12z" fill={C.gold} stroke={C.goldDark} strokeWidth="1.1" />
      <circle cx="14.6" cy="12" r="1.3" fill="#fff" stroke={C.goldDark} strokeWidth=".8" />
      <path d="M5 12h6" stroke={C.ink} strokeWidth="1.4" />
      <path d="M20 12h2.5" stroke={C.blueDark} strokeWidth="1.6" />
    </>,
  ),
  directive: pic(
    <>
      {page}
      <text x="11.6" y="17.6" textAnchor="middle" fontSize="7.5" fontWeight="700" fontFamily="Consolas, Menlo, monospace" fill={C.blueDark}>
        .op
      </text>
    </>,
  ),
  comment: pic(
    <>
      <rect x="2.5" y="3.5" width="19" height="14" rx="2" fill="#fff6c8" stroke={C.goldDark} strokeWidth="1.1" />
      <path d="M7 17.5 6 21.5l5-4" fill="#fff6c8" stroke={C.goldDark} strokeWidth="1.1" />
      <path d="M7 7.5h10M12 7.5v7" stroke={C.ink} strokeWidth="1.8" />
    </>,
  ),
  move: pic(
    <>
      <path d="M12 2.5v19M2.5 12h19" stroke={C.blueDark} strokeWidth="1.8" />
      <path d="M9 5.5l3-3 3 3M9 18.5l3 3 3-3M5.5 9l-3 3 3 3M18.5 9l3 3-3 3" stroke={C.orange} strokeWidth="1.8" />
      <rect x="9.5" y="9.5" width="5" height="5" rx=".8" fill={C.blue} stroke={C.blueDark} strokeWidth=".8" />
    </>,
  ),
  drag: pic(
    <>
      <path d="M2.5 18.5h5l4-8h4" stroke={C.blueDark} strokeWidth="1.6" strokeDasharray="2.2 1.6" />
      <rect x="14.5" y="7" width="7" height="7" rx="1" fill={C.blue} stroke={C.blueDark} strokeWidth="1" />
      <circle cx="2.8" cy="18.5" r="1.5" fill={C.red} />
      <path d="M16 18h5M19 16l2 2-2 2" stroke={C.orange} strokeWidth="1.6" />
    </>,
  ),
  rotate: pic(
    <>
      <rect x="7" y="7" width="10" height="10" rx="1.2" fill={C.blueLight} stroke={C.blueDark} strokeWidth="1.2" />
      <path d="M20 12a8 8 0 1 1-2.6-5.9" stroke={C.orange} strokeWidth="2" />
      <path d="M18.8 2.5l-.8 4.3-4.3-.6" stroke={C.orange} strokeWidth="2" />
    </>,
  ),
  mirror: pic(
    <>
      <path d="M12 2v20" stroke={C.gray} strokeWidth="1.2" strokeDasharray="2 1.5" />
      <path d="M10 5.5v13L2.5 18.5z" fill={C.blue} stroke={C.blueDark} strokeWidth="1.1" />
      <path d="M14 5.5v13l7.5 0z" fill={C.blueLight} stroke={C.orange} strokeWidth="1.1" />
    </>,
  ),
  delete: pic(
    <>
      <circle cx="12" cy="12" r="9.5" fill={C.red} stroke={C.redDark} strokeWidth="1.1" />
      <path d="M8 8l8 8M16 8l-8 8" stroke="#fff" strokeWidth="2.4" />
    </>,
  ),
  duplicate: pic(
    <>
      <path d="M3 3h10v12H3z" fill={C.blueLight} stroke={C.blueDark} strokeWidth="1.1" />
      <path d="M9 8.5h11v13H9z" fill={C.paper} stroke={C.paperEdge} strokeWidth="1.1" />
      <path d="M11.5 12h6M11.5 15h6M11.5 18h4" stroke={C.green} strokeWidth="1.2" />
    </>,
  ),
  settings: pic(
    <>
      <path
        d="M10.3 2.5h3.4l.5 2.6 1.9.8 2.2-1.5 2.4 2.4-1.5 2.2.8 1.9 2.5.5v3.4l-2.5.5-.8 1.9 1.5 2.2-2.4 2.4-2.2-1.5-1.9.8-.5 2.5h-3.4l-.5-2.5-1.9-.8-2.2 1.5-2.4-2.4 1.5-2.2-.8-1.9-2.5-.5v-3.4l2.5-.5.8-1.9-1.5-2.2 2.4-2.4 2.2 1.5 1.9-.8z"
        fill="#9aa3ad"
        stroke="#4b5562"
        strokeWidth="1"
      />
      <circle cx="12" cy="12" r="3.6" fill={C.blue} stroke={C.blueDark} strokeWidth="1" />
    </>,
  ),
  keymap: pic(
    <>
      <rect x="1.5" y="6" width="21" height="13" rx="2" fill={C.grayLight} stroke={C.gray} strokeWidth="1.1" />
      <path d="M4.5 9.5h2M8.5 9.5h2M12.5 9.5h2M16.5 9.5h3M4.5 12.5h3M9.5 12.5h2M13.5 12.5h2" stroke={C.ink} strokeWidth="1.5" />
      <path d="M7 16h10" stroke={C.blue} strokeWidth="2" />
      <rect x="17" y="11.3" width="3" height="2.6" rx=".5" fill={C.orange} />
    </>,
  ),
  configureAnalysis: pic(
    <>
      <rect x="2" y="3" width="20" height="16" rx="2" fill="#18222e" stroke={C.ink} strokeWidth="1" />
      <path d="M4 14c2 0 2-7 4-7s2 9 4 9 2-6 4-6 2 3 4 3" stroke="#53e07a" strokeWidth="1.6" />
      <circle cx="18" cy="18.5" r="4" fill={C.gold} stroke={C.goldDark} strokeWidth="1" />
      <path d="M18 16.5v2l1.4 1" stroke={C.ink} strokeWidth="1" />
    </>,
  ),
  step: pic(
    <>
      <path d="M3 18c3 0 3-10 6-10s3 10 6 10 3-10 6-10" stroke={C.orange} strokeWidth="1.8" />
      <path d="M3 14c3 0 3-6 6-6s3 6 6 6 3-6 6-6" stroke={C.blue} strokeWidth="1.8" />
      <path d="M3 10.5c3 0 3-2.5 6-2.5s3 2.5 6 2.5 3-2.5 6-2.5" stroke={C.green} strokeWidth="1.8" />
    </>,
  ),
  grid: pic(
    <>
      <rect x="3" y="3" width="18" height="18" rx="1.5" fill={C.paper} stroke={C.gray} strokeWidth="1.1" />
      <path d="M9 3v18M15 3v18M3 9h18M3 15h18" stroke={C.blue} strokeWidth="1" />
    </>,
  ),
  addTrace: pic(
    <>
      <rect x="2" y="3" width="17" height="15" rx="1.5" fill={C.paper} stroke={C.gray} strokeWidth="1.1" />
      <path d="M4 14c3 0 3-8 6-8s3 6 7 6" stroke={C.blue} strokeWidth="1.7" />
      <circle cx="18" cy="18" r="5" fill={C.green} stroke={C.greenDark} strokeWidth="1" />
      <path d="M18 15.3v5.4M15.3 18h5.4" stroke="#fff" strokeWidth="1.8" />
    </>,
  ),
  placeCursor: pic(
    <>
      <path d="M12 2v20M2 12h20" stroke={C.gray} strokeWidth="1.1" strokeDasharray="2 1.5" />
      <circle cx="12" cy="12" r="5.5" stroke={C.red} strokeWidth="2" />
      <circle cx="12" cy="12" r="1.8" fill={C.blue} />
    </>,
  ),
  fft: pic(
    <>
      <path d="M2.5 21.5h19" stroke={C.gray} strokeWidth="1.2" />
      <rect x="4" y="13" width="2.6" height="8" fill={C.blue} />
      <rect x="8" y="5" width="2.6" height="16" fill={C.green} />
      <rect x="12" y="10" width="2.6" height="11" fill={C.gold} />
      <rect x="16" y="15" width="2.6" height="6" fill={C.orange} />
    </>,
  ),
  help: pic(
    <>
      <circle cx="12" cy="12" r="9.5" fill={C.blue} stroke={C.blueDark} strokeWidth="1.1" />
      <path d="M9.2 9.3a2.9 2.9 0 1 1 4.3 2.5c-.9.5-1.5 1.1-1.5 2.2v.6" stroke="#fff" strokeWidth="2" />
      <circle cx="12" cy="17.6" r="1.25" fill="#fff" />
    </>,
  ),
  cheatSheet: pic(
    <>
      <rect x="3" y="2.5" width="15" height="19" rx="1.2" fill={C.paper} stroke={C.paperEdge} strokeWidth="1.1" />
      <rect x="5.5" y="5.5" width="3.5" height="3" rx=".6" fill={C.blueLight} stroke={C.blue} strokeWidth=".8" />
      <rect x="5.5" y="10.5" width="3.5" height="3" rx=".6" fill={C.blueLight} stroke={C.blue} strokeWidth=".8" />
      <rect x="5.5" y="15.5" width="3.5" height="3" rx=".6" fill={C.blueLight} stroke={C.blue} strokeWidth=".8" />
      <path d="M11 7h5M11 12h5M11 17h4" stroke={C.gray} strokeWidth="1.2" />
      <circle cx="19" cy="19" r="4" fill={C.gold} stroke={C.goldDark} strokeWidth="1" />
    </>,
  ),
  openExamples: pic(
    <>
      <path d="M2.5 4.5c3-1 6-1 9.5 1v15c-3.5-2-6.5-2-9.5-1z" fill={C.blueLight} stroke={C.blueDark} strokeWidth="1.1" />
      <path d="M21.5 4.5c-3-1-6-1-9.5 1v15c3.5-2 6.5-2 9.5-1z" fill="#d7f0da" stroke={C.greenDark} strokeWidth="1.1" />
      <path d="M14.5 10h4M14.5 13h4" stroke={C.green} strokeWidth="1.1" />
      <path d="M5 10l1.5-1.5L8 10l1.5-1.5" stroke={C.red} strokeWidth="1.1" />
    </>,
  ),
  close: pic(
    <>
      {page}
      <circle cx="16" cy="17" r="5" fill={C.red} stroke={C.redDark} strokeWidth="1" />
      <path d="M14 15l4 4M18 15l-4 4" stroke="#fff" strokeWidth="1.6" />
    </>,
  ),
  newNetlist: pic(
    <>
      {page}
      <path d="M7.5 11h4M7.5 14h8M7.5 17h6" stroke={C.ink} strokeWidth="1.2" />
      <path d="M7.5 8h3" stroke={C.green} strokeWidth="1.4" />
    </>,
  ),
  newSymbol: pic(
    <>
      {page}
      <path d="M8 10.5v8l7-4z" fill={C.purple} stroke={C.purpleDark} strokeWidth="1" />
    </>,
  ),
  log: pic(
    <>
      {page}
      <path d="M7.5 10h9M7.5 13h9M7.5 16h6" stroke={C.gray} strokeWidth="1.2" />
      <path d="M7.5 19h4" stroke={C.red} strokeWidth="1.4" />
    </>,
  ),
  netlist: pic(
    <>
      {page}
      <path d="M7.5 10h2M11 10h5.5M7.5 13h2M11 13h4M7.5 16h2M11 16h5" stroke={C.blueDark} strokeWidth="1.2" />
    </>,
  ),
  toggleTheme: pic(
    <>
      <circle cx="12" cy="12" r="9" fill={C.gold} stroke={C.goldDark} strokeWidth="1" />
      <path d="M12 3a9 9 0 0 0 0 18z" fill="#2c3542" />
    </>,
  ),
  connectAi: pic(
    <>
      <rect x="4" y="6" width="16" height="13" rx="3" fill={C.purple} stroke={C.purpleDark} strokeWidth="1" />
      <circle cx="9" cy="12.5" r="1.7" fill="#fff" />
      <circle cx="15" cy="12.5" r="1.7" fill="#fff" />
      <path d="M12 6V2.5" stroke={C.purpleDark} strokeWidth="1.4" />
      <circle cx="12" cy="2.5" r="1.4" fill={C.gold} />
      <path d="M2 11v4M22 11v4" stroke={C.purpleDark} strokeWidth="1.8" />
    </>,
  ),
  float: pic(
    <>
      <rect x="2" y="7" width="14" height="12" rx="1.2" fill={C.grayLight} stroke={C.gray} strokeWidth="1" />
      <rect x="8" y="3" width="14" height="11" rx="1.2" fill={C.paper} stroke={C.blueDark} strokeWidth="1.1" />
      <path d="M8 6h14" stroke={C.blue} strokeWidth="2.4" />
    </>,
  ),
};

// Aliases (several ids share a picture).
const ALIAS: Record<string, string> = {
  example: "openExamples",
  zoomOut: "zoomBack",
  deleteMode: "delete",
  labelCursor: "netname",
  opLabel: "directive",
  configure: "configureAnalysis",
  panelLog: "log",
  panelNetlist: "netlist",
  findNext: "find",
  contents: "help",
  commandPalette: "find",
  printMonochrome: "print",
  helpAnalysis: "configureAnalysis",
  stretch: "drag",
  duplicateAnnotation: "duplicate",
  closeAll: "close",
  closeOthers: "close",
  dock: "float",
  colorPreferences: "toggleTheme",
  keyboard: "keymap",
};

/** The multi-coloured picture for a command id, if it has one. */
export function officeIcon(command: string): OfficeIcon | undefined {
  const name = command.slice(command.indexOf(".") + 1);
  return ICONS[name] ?? (ALIAS[name] ? ICONS[ALIAS[name]] : undefined);
}

/** Names with a multi-coloured picture (for tests). */
export function officeIconNames(): string[] {
  return [...Object.keys(ICONS), ...Object.keys(ALIAS)];
}
