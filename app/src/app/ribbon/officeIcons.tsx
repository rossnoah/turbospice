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
  pink: "#b4009e",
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

/** An application window with one region highlighted (panel / layout icons). */
const frame = (region: ReactNode) => (
  <>
    <rect x="2" y="3.5" width="20" height="17" rx="1.6" fill={C.paper} stroke={C.gray} strokeWidth="1.1" />
    <path d="M2.6 7h18.8" stroke={C.blue} strokeWidth="2.6" />
    {region}
  </>
);

/** A plot pane: white chart with a coloured trace. */
const chart = (extra: ReactNode = null) => (
  <>
    <rect x="2" y="3" width="17" height="15" rx="1.4" fill={C.paper} stroke={C.gray} strokeWidth="1.1" />
    <path d="M4 14c3 0 3-8 6-8s3 6 7 6" stroke={C.blue} strokeWidth="1.6" />
    {extra}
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
  // Plot styles: each a different object, so they read apart at a glance.
  // TurboSpice: an app window (blue title bar) holding a chart.
  "plotTheme.app": pic(
    <>
      <rect x="2" y="3" width="20" height="18" rx="2" fill={C.blueLight} stroke={C.blueDark} strokeWidth="1.1" />
      <path d="M2 5a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2v2.5H2z" fill={C.blue} stroke={C.blueDark} strokeWidth="1.1" />
      <circle cx="4.8" cy="5.2" r=".8" fill="#fff" />
      <circle cx="7.2" cy="5.2" r=".8" fill="#fff" />
      <path d="M4.5 18c2.5-6 4.5-8 6.5-5.5s3.5 2 8-5" stroke={C.blueDark} strokeWidth="1.9" />
      <path d="M4.5 19c3-2.5 6-3 8.5-2s3.5.3 6.5-2" stroke={C.orange} strokeWidth="1.6" />
    </>,
  ),
  // LTspice style: the classic black plot with a bright green trace and grey grid.
  "plotTheme.ltspice": pic(
    <>
      <rect x="2" y="3" width="20" height="18" rx=".5" fill="#000000" stroke={C.gray} strokeWidth="1.1" />
      <path d="M2 9h20M2 15h20M8.7 3v18M15.3 3v18" stroke="#9a9a9a" strokeWidth=".7" strokeDasharray="1 1.2" />
      <path d="M3.5 18c3.5-10 5.5-12 8.5-7s4.5 1 8.5-7" stroke="#22e33a" strokeWidth="2.2" />
      <path d="M3.5 19.5c4-2 9-3 17-1" stroke="#4d7dff" strokeWidth="1.6" />
    </>,
  ),
  // Publication: a printed page with a black-framed figure.
  "plotTheme.publication": pic(
    <>
      {page}
      <path d="M7.5 9v9.5h9.5" stroke={C.ink} strokeWidth="1.3" />
      <path d="M7.5 11.5h1M7.5 15h1M11 18.5v-1M14.5 18.5v-1" stroke={C.ink} strokeWidth=".9" />
      <path d="M8.5 16.5c2-4.5 3.5-5.5 4.5-3.5s2.5 1 4-3.5" stroke="#0072b2" strokeWidth="1.5" />
      <path d="M8.5 17.5c2-1.5 4-2 6-1.2" stroke="#d55e00" strokeWidth="1.3" />
    </>,
  ),
  // Auto-plot labels: a big gold net label (tag) with a green waveform coming off it.
  autoPlotLabelled: pic(
    <>
      <path d="M2.5 4.5h11l4 4.5-4 4.5h-11z" fill={C.gold} stroke={C.goldDark} strokeWidth="1.2" />
      <circle cx="5.5" cy="9" r="1.3" fill="#fff" stroke={C.goldDark} strokeWidth=".9" />
      <path d="M8 7.8h4M8 10.2h3" stroke={C.brown} strokeWidth="1" />
      <path d="M9 20.5c2-5 3.5-6 5-3.5s2.5 2 7-6" stroke={C.green} strokeWidth="2.2" />
      <path d="M20 4l.7 1.6 1.6.7-1.6.7-.7 1.6-.7-1.6-1.6-.7 1.6-.7z" fill={C.purple} />
    </>,
  ),
  exportImage: pic(
    <>
      <rect x="2.5" y="4" width="19" height="16" rx="1.5" fill={C.blueLight} stroke={C.blueDark} strokeWidth="1.2" />
      <path d="M2.5 17l5.5-5.5 4 4 3-3 6.5 6.5" fill={C.green} stroke={C.greenDark} strokeWidth="1" />
      <circle cx="16.5" cy="8.5" r="2" fill={C.gold} stroke={C.goldDark} strokeWidth=".8" />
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
  // Image exports: a page with a small picture, badged with the format in
  // its own colour so PNG, SVG and PDF read apart at a glance.
  exportPng: pic(
    <>
      {page}
      <path d="M7 4.8h6v5.4H7z" fill={C.blueLight} stroke={C.blueDark} strokeWidth=".7" />
      <path d="M7.3 9.9l2-2.2 1.4 1.4 1-1 1.1 1.8" fill={C.green} stroke={C.greenDark} strokeWidth=".6" />
      <rect x="2" y="12" width="15" height="7.5" rx="1.2" fill={C.green} stroke={C.greenDark} strokeWidth=".9" />
      <text x="9.5" y="18" textAnchor="middle" fontSize="6" fontWeight="700" fontFamily="Arial, sans-serif" fill="#fff">
        PNG
      </text>
    </>,
  ),
  exportSvg: pic(
    <>
      {page}
      <path d="M7 9.8C8 5 12 5 13.2 9.8" stroke={C.purple} strokeWidth="1" />
      <rect x="6.2" y="9" width="1.6" height="1.6" fill={C.paper} stroke={C.purpleDark} strokeWidth=".6" />
      <rect x="12.4" y="9" width="1.6" height="1.6" fill={C.paper} stroke={C.purpleDark} strokeWidth=".6" />
      <rect x="2" y="12" width="15" height="7.5" rx="1.2" fill={C.orange} stroke={C.brown} strokeWidth=".9" />
      <text x="9.5" y="18" textAnchor="middle" fontSize="6" fontWeight="700" fontFamily="Arial, sans-serif" fill="#fff">
        SVG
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
  // A wave in a shaded range with its peak (green) and trough (red) marked.
  minMaxCursors: pic(
    <>
      <rect x="4" y="2.5" width="16" height="19" fill={C.blueLight} stroke={C.blue} strokeWidth="1" strokeDasharray="2 1.5" />
      <path d="M2 13c2.5-9 5-9 7.5 0s5 9 7.5 0 3-6 5-4" stroke={C.blueDark} strokeWidth="1.7" />
      <circle cx="5.8" cy="6.3" r="2.2" fill={C.green} stroke="#fff" strokeWidth="0.9" />
      <circle cx="13.3" cy="19.7" r="2.2" fill={C.red} stroke="#fff" strokeWidth="0.9" />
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
  about: pic(
    <>
      <circle cx="12" cy="12" r="9.5" fill={C.blue} stroke={C.blueDark} strokeWidth="1.1" />
      <circle cx="12" cy="7.3" r="1.4" fill="#fff" />
      <path d="M12 11v6.5" stroke="#fff" strokeWidth="2.4" />
      <path d="M16.5 3.5l1.2-1.2" stroke={C.gold} strokeWidth="1.6" />
    </>,
  ),
  // Drawing and annotation.
  drawLine: pic(
    <>
      <path d="M3.5 19.5 20.5 4.5" stroke={C.blueDark} strokeWidth="2" />
      <rect x="1.8" y="17.8" width="3.4" height="3.4" fill={C.paper} stroke={C.orange} strokeWidth="1.1" />
      <rect x="18.8" y="2.8" width="3.4" height="3.4" fill={C.paper} stroke={C.orange} strokeWidth="1.1" />
    </>,
  ),
  drawRect: pic(
    <>
      <rect x="3" y="5" width="18" height="14" rx="1" fill={C.blueLight} stroke={C.blueDark} strokeWidth="1.8" />
      <rect x="19.3" y="17.3" width="3.4" height="3.4" fill={C.paper} stroke={C.orange} strokeWidth="1.1" />
    </>,
  ),
  drawCircle: pic(
    <>
      <circle cx="12" cy="12" r="8.5" fill={C.greenLight} stroke={C.greenDark} strokeWidth="1.8" />
      <path d="M12 12h8.5" stroke={C.orange} strokeWidth="1.2" strokeDasharray="1.6 1.2" />
      <circle cx="12" cy="12" r="1.4" fill={C.orange} />
    </>,
  ),
  drawArc: pic(
    <>
      <path d="M3.5 18.5a9.5 9.5 0 0 1 17 0" stroke={C.purpleDark} strokeWidth="2" />
      <circle cx="3.5" cy="18.5" r="1.8" fill={C.orange} />
      <circle cx="20.5" cy="18.5" r="1.8" fill={C.orange} />
      <circle cx="12" cy="18.5" r="1.2" fill={C.gray} />
    </>,
  ),
  text: pic(
    <>
      <rect x="3" y="3" width="18" height="18" rx="1.5" fill="#fff6c8" stroke={C.goldDark} strokeWidth="1.1" />
      <path d="M7 7.5h10M12 7.5v10" stroke={C.ink} strokeWidth="2" />
      <path d="M9.5 17.5h5" stroke={C.blue} strokeWidth="1.4" />
    </>,
  ),
  anchors: pic(
    <>
      <path d="M12 6.5v14M7 10h10" stroke={C.blueDark} strokeWidth="1.8" />
      <path d="M4 14.5a8 8 0 0 0 16 0" stroke={C.blueDark} strokeWidth="1.8" />
      <circle cx="12" cy="4.5" r="2.3" fill={C.gold} stroke={C.goldDark} strokeWidth="1" />
      <circle cx="4" cy="14.5" r="1.3" fill={C.red} />
      <circle cx="20" cy="14.5" r="1.3" fill={C.red} />
    </>,
  ),
  unconnPins: pic(
    <>
      <rect x="6" y="5" width="12" height="14" rx="1.2" fill="#3a4350" stroke={C.ink} strokeWidth="1" />
      <path d="M2 9h4M2 15h4M18 9h4" stroke="#9aa3ad" strokeWidth="1.6" />
      <rect x="18.6" y="13.1" width="3.8" height="3.8" fill="#fff" stroke={C.red} strokeWidth="1.4" strokeDasharray="1.4 1" />
      <path d="M9 12h6" stroke={C.gold} strokeWidth="1.6" />
    </>,
  ),
  problems: pic(
    <>
      <path d="M12 2.8 22 20H2z" fill={C.gold} stroke={C.goldDark} strokeWidth="1.1" />
      <path d="M12 8.5v5.5" stroke={C.ink} strokeWidth="2.2" />
      <circle cx="12" cy="17" r="1.3" fill={C.ink} />
    </>,
  ),
  paste: pic(
    <>
      <rect x="3" y="4" width="13" height="17" rx="1.3" fill={C.brown} stroke="#5e3c1a" strokeWidth="1" />
      <rect x="6.5" y="2.5" width="6" height="3.4" rx=".8" fill={C.grayLight} stroke={C.gray} strokeWidth="1" />
      <path d="M10 9h11v12.5H10z" fill={C.paper} stroke={C.paperEdge} strokeWidth="1.1" />
      <path d="M12.3 12.5h6.5M12.3 15.5h6.5M12.3 18.5h4" stroke={C.blue} strokeWidth="1.2" />
    </>,
  ),
  openSheet: pic(
    <>
      <rect x="2" y="7" width="9" height="10" rx="1" fill={C.purple} stroke={C.purpleDark} strokeWidth="1" />
      <path d="M13.5 3.5h6l2.5 2.5v14.5h-8.5z" fill={C.paper} stroke={C.paperEdge} strokeWidth="1" />
      <path d="M15.5 10h4M15.5 13h4M15.5 16h3" stroke={C.blueDark} strokeWidth="1.1" />
      <path d="M8 12h7M13 10l2 2-2 2" stroke={C.orange} strokeWidth="1.6" />
    </>,
  ),
  useExternal: pic(
    <>
      <rect x="2" y="4" width="13" height="11" rx="1.3" fill="#18222e" stroke={C.ink} strokeWidth="1" />
      <path d="M4 12c2 0 2-5 4-5s2 5 5 5" stroke="#53e07a" strokeWidth="1.4" />
      <path d="M13 15v3.5h8.5V10H17" stroke={C.blueDark} strokeWidth="1.4" />
      <path d="M15 7l5-4.5M16.5 2.5H20.5V6.5" stroke={C.orange} strokeWidth="1.8" />
    </>,
  ),
  gotoLine: pic(
    <>
      {page}
      <path d="M7.5 9.5h8M7.5 15.5h8M7.5 18.5h5" stroke={C.gray} strokeWidth="1.1" />
      <rect x="6" y="11" width="11.5" height="3" fill={C.gold} />
      <path d="M1.5 12.5h4M3.8 10.5l2 2-2 2" stroke={C.green} strokeWidth="1.6" />
    </>,
  ),
  // Symbol editor.
  addPin: pic(
    <>
      <rect x="9" y="4" width="12" height="16" rx="1.2" fill={C.purple} stroke={C.purpleDark} strokeWidth="1" />
      <path d="M2 12h7" stroke={C.ink} strokeWidth="1.6" />
      <rect x="1" y="10" width="4" height="4" fill="#fff" stroke={C.red} strokeWidth="1.3" />
      <circle cx="16" cy="16" r="4.5" fill={C.green} stroke={C.greenDark} strokeWidth="1" />
      <path d="M16 13.8v4.4M13.8 16h4.4" stroke="#fff" strokeWidth="1.6" />
    </>,
  ),
  pinTable: pic(
    <>
      <rect x="2.5" y="3.5" width="19" height="17" rx="1.2" fill={C.paper} stroke={C.gray} strokeWidth="1.1" />
      <rect x="2.5" y="3.5" width="19" height="4" fill={C.purple} />
      <path d="M2.5 12h19M2.5 16h19M9 7.5v13" stroke={C.grayLight} strokeWidth="1" />
      <rect x="4" y="9" width="3" height="2" fill={C.red} />
      <rect x="4" y="13" width="3" height="2" fill={C.red} />
    </>,
  ),
  attributes: pic(
    <>
      <path d="M3 3.5h9l9 9-8.5 8.5-9-9z" fill={C.gold} stroke={C.goldDark} strokeWidth="1.1" />
      <circle cx="7.5" cy="8" r="1.8" fill="#fff" stroke={C.goldDark} strokeWidth=".9" />
      <path d="M10 13l4-4M12 15l4-4" stroke={C.blueDark} strokeWidth="1.4" />
    </>,
  ),
  attrWindow: pic(
    <>
      <rect x="2" y="3" width="14" height="14" rx="1" fill={C.purple} stroke={C.purpleDark} strokeWidth="1" />
      <rect x="10" y="11" width="12" height="9" rx="1" fill="#fff6c8" stroke={C.goldDark} strokeWidth="1.1" />
      <path d="M12.5 14h7M12.5 17h4.5" stroke={C.ink} strokeWidth="1.3" />
    </>,
  ),
  // Panels and window layout.
  componentsPanel: pic(frame(<rect x="3" y="8" width="6" height="11.5" fill={C.green} opacity=".85" />)),
  propertiesPanel: pic(frame(<rect x="15" y="8" width="6" height="11.5" fill={C.purple} opacity=".85" />)),
  bottomPanel: pic(frame(<rect x="3" y="14.5" width="18" height="5" fill={C.orange} opacity=".85" />)),
  panelMeas: pic(
    <>
      <rect x="2" y="9" width="20" height="8" rx="1" fill={C.gold} stroke={C.goldDark} strokeWidth="1" />
      <path d="M5 9v3.5M8 9v2M11 9v3.5M14 9v2M17 9v3.5M20 9v2" stroke={C.ink} strokeWidth="1.1" />
      <path d="M4 5.5h16M4 5.5l2-2M4 5.5l2 2M20 5.5l-2-2M20 5.5l-2 2" stroke={C.blueDark} strokeWidth="1.3" />
    </>,
  ),
  panelOp: pic(
    <>
      <path d="M3 17a9 9 0 0 1 18 0" fill={C.grayLight} stroke={C.gray} strokeWidth="1.2" />
      <path d="M3 17a9 9 0 0 1 4-7.5" stroke={C.green} strokeWidth="2.2" />
      <path d="M17 9.5a9 9 0 0 1 4 7.5" stroke={C.red} strokeWidth="2.2" />
      <path d="M12 17l4-6" stroke={C.ink} strokeWidth="1.8" />
      <circle cx="12" cy="17" r="1.8" fill={C.blue} />
    </>,
  ),
  resetLayout: pic(
    <>
      {frame(
        <>
          <rect x="3" y="8" width="4.5" height="11.5" fill={C.green} opacity=".7" />
          <rect x="16.5" y="8" width="4.5" height="11.5" fill={C.purple} opacity=".7" />
        </>,
      )}
      <path d="M15 13.5a3.5 3.5 0 1 1-1-2.5" stroke={C.orange} strokeWidth="1.6" />
      <path d="M14.4 9.2v2.2h-2.2" stroke={C.orange} strokeWidth="1.6" />
    </>,
  ),
  ribbon: pic(
    frame(
      <>
        <rect x="3" y="8" width="18" height="4.5" fill={C.blueLight} />
        <rect x="4" y="9" width="2.5" height="2.5" fill={C.green} />
        <rect x="8" y="9" width="2.5" height="2.5" fill={C.gold} />
        <rect x="12" y="9" width="2.5" height="2.5" fill={C.red} />
      </>,
    ),
  ),
  classicToolbar: pic(
    frame(
      <>
        <path d="M3 10h18" stroke={C.grayLight} strokeWidth="3" />
        <circle cx="5" cy="10" r="1" fill={C.green} />
        <circle cx="8" cy="10" r="1" fill={C.red} />
        <circle cx="11" cy="10" r="1" fill={C.gold} />
      </>,
    ),
  ),
  statusbar: pic(frame(<rect x="3" y="17" width="18" height="2.6" fill={C.blueDark} />)),
  windowTabs: pic(
    <>
      <rect x="2" y="8" width="20" height="12.5" rx="1.2" fill={C.paper} stroke={C.gray} strokeWidth="1.1" />
      <path d="M2.5 8V5a1 1 0 0 1 1-1h5.5a1 1 0 0 1 1 1v3" fill={C.blue} stroke={C.blueDark} strokeWidth="1" />
      <path d="M10.5 8V5.5a1 1 0 0 1 1-1h4.5a1 1 0 0 1 1 1V8" fill={C.grayLight} stroke={C.gray} strokeWidth="1" />
      <path d="M5 12h12M5 15h9" stroke={C.blueLight} strokeWidth="1.4" />
    </>,
  ),
  tileH: pic(
    <>
      <rect x="2.5" y="2.5" width="19" height="9" rx="1" fill={C.blueLight} stroke={C.blueDark} strokeWidth="1.1" />
      <rect x="2.5" y="12.5" width="19" height="9" rx="1" fill={C.greenLight} stroke={C.greenDark} strokeWidth="1.1" />
    </>,
  ),
  tileV: pic(
    <>
      <rect x="2.5" y="2.5" width="9" height="19" rx="1" fill={C.blueLight} stroke={C.blueDark} strokeWidth="1.1" />
      <rect x="12.5" y="2.5" width="9" height="19" rx="1" fill={C.greenLight} stroke={C.greenDark} strokeWidth="1.1" />
    </>,
  ),
  cascade: pic(
    <>
      <rect x="2" y="2" width="13" height="10" rx="1" fill={C.greenLight} stroke={C.greenDark} strokeWidth="1" />
      <rect x="5" y="6" width="13" height="10" rx="1" fill={C.gold} stroke={C.goldDark} strokeWidth="1" />
      <rect x="9" y="11" width="13" height="10" rx="1" fill={C.blueLight} stroke={C.blueDark} strokeWidth="1" />
      <path d="M9 13.5h13" stroke={C.blue} strokeWidth="2" />
    </>,
  ),
  // Waveform viewer.
  addPaneAbove: pic(
    <>
      <rect x="2" y="11" width="20" height="10" rx="1.2" fill={C.paper} stroke={C.gray} strokeWidth="1.1" />
      <path d="M4 18c3 0 3-4 6-4s3 3 8 3" stroke={C.blue} strokeWidth="1.5" />
      <rect x="2" y="2.5" width="20" height="7" rx="1.2" fill={C.greenLight} stroke={C.greenDark} strokeWidth="1.1" strokeDasharray="2 1.3" />
      <path d="M12 3.8v4.4M9.8 6h4.4" stroke={C.green} strokeWidth="1.8" />
    </>,
  ),
  addPaneBelow: pic(
    <>
      <rect x="2" y="3" width="20" height="10" rx="1.2" fill={C.paper} stroke={C.gray} strokeWidth="1.1" />
      <path d="M4 10c3 0 3-4 6-4s3 3 8 3" stroke={C.blue} strokeWidth="1.5" />
      <rect x="2" y="14.5" width="20" height="7" rx="1.2" fill={C.greenLight} stroke={C.greenDark} strokeWidth="1.1" strokeDasharray="2 1.3" />
      <path d="M12 15.8v4.4M9.8 18h4.4" stroke={C.green} strokeWidth="1.8" />
    </>,
  ),
  deletePane: pic(
    chart(
      <>
        <circle cx="18" cy="18" r="5" fill={C.red} stroke={C.redDark} strokeWidth="1" />
        <path d="M16 16l4 4M20 16l-4 4" stroke="#fff" strokeWidth="1.6" />
      </>,
    ),
  ),
  autorangeY: pic(
    chart(
      <>
        <path d="M21 3v15M19 5l2-2 2 2M19 16l2 2 2-2" stroke={C.orange} strokeWidth="1.5" />
      </>,
    ),
  ),
  manualLimits: pic(
    chart(
      <>
        <rect x="13" y="13" width="10" height="9" rx="1" fill={C.gold} stroke={C.goldDark} strokeWidth="1" />
        <path d="M15 16h6M15 19h4" stroke={C.ink} strokeWidth="1.2" />
      </>,
    ),
  ),
  logAxes: pic(
    <>
      <path d="M3 2.5v18.5h18.5" stroke={C.ink} strokeWidth="1.4" />
      <path d="M7 21v-2M10 21v-1.5M12 21v-1.2M13.5 21v-1M17 21v-2M20 21v-1.5" stroke={C.gray} strokeWidth="1" />
      <path d="M4 17C9 16 12 8 21 4" stroke={C.purple} strokeWidth="1.8" />
      <text x="6" y="10" fontSize="6.5" fontWeight="700" fontFamily="Segoe UI, Helvetica, sans-serif" fill={C.blueDark}>
        log
      </text>
    </>,
  ),
  markPoints: pic(
    chart(
      <>
        <circle cx="7" cy="9" r="1.7" fill={C.red} />
        <circle cx="10" cy="6" r="1.7" fill={C.red} />
        <circle cx="13" cy="10" r="1.7" fill={C.red} />
        <circle cx="17" cy="12" r="1.7" fill={C.red} />
      </>,
    ),
  ),
  clearCursors: pic(
    chart(
      <>
        <path d="M10 3v15" stroke={C.gray} strokeWidth="1.1" strokeDasharray="1.6 1.2" />
        <rect x="13" y="14" width="9" height="6" rx="1" transform="rotate(-35 17.5 17)" fill={C.pink} stroke="#7a0068" strokeWidth="1" />
      </>,
    ),
  ),
  selectSteps: pic(
    <>
      <path d="M3 18c3 0 3-10 6-10s3 10 6 10" stroke={C.orange} strokeWidth="1.6" />
      <path d="M3 14c3 0 3-6 6-6s3 6 6 6" stroke={C.blue} strokeWidth="1.6" />
      <rect x="14" y="3" width="8" height="9" rx="1" fill={C.paper} stroke={C.gray} strokeWidth="1" />
      <path d="M15.5 5.5l1 1 2-2M15.5 9.5l1 1 2-2" stroke={C.green} strokeWidth="1.3" />
    </>,
  ),
  syncX: pic(
    <>
      <rect x="2" y="2.5" width="20" height="8" rx="1" fill={C.paper} stroke={C.gray} strokeWidth="1" />
      <rect x="2" y="13.5" width="20" height="8" rx="1" fill={C.paper} stroke={C.gray} strokeWidth="1" />
      <path d="M4 8c3 0 4-4 8-4s5 3 8 3M4 19c3 0 4-3 8-3s5 2 8 2" stroke={C.blue} strokeWidth="1.3" />
      <path d="M12 1.5v21" stroke={C.orange} strokeWidth="1.6" />
    </>,
  ),
  exportCsv: pic(
    <>
      {page}
      <path d="M7 10h3M11.5 10h3M7 13h3M11.5 13h3M7 16h3M11.5 16h3" stroke={C.green} strokeWidth="1.3" />
      <path d="M14 20h8M19 17.5l3 2.5-3 2.5" stroke={C.orange} strokeWidth="1.6" />
    </>,
  ),
  openPlt: pic(
    <>
      <path d="M2 6.5h7l2 2h9.5v11H2z" fill={C.gold} stroke={C.goldDark} strokeWidth="1.1" />
      <path d="M2 19.5l3-8h18l-3 8z" fill="#f8d77e" stroke={C.goldDark} strokeWidth="1.1" />
      <path d="M7 17c2 0 2-3 4-3s2 2 5 2" stroke={C.blue} strokeWidth="1.5" />
    </>,
  ),
  savePlt: pic(
    <>
      <rect x="3" y="3" width="18" height="18" rx="1.5" fill={C.purple} stroke={C.purpleDark} strokeWidth="1" />
      <rect x="6" y="3.6" width="12" height="7" fill={C.paper} />
      <path d="M7 9c2 0 2-3 4-3s3 2 6 2" stroke={C.blue} strokeWidth="1.3" />
      <rect x="7" y="14" width="10" height="6.4" fill={C.grayLight} />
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
  openSheetSymbol: "openSheet",
  // simulation, rendering, hierarchy and netlist-editor commands
  pause: "stop",
  clearWaveforms: "delete",
  makeActive: "configureAnalysis",
  expandedListing: "netlist",
  plotMeas: "addTrace",
  compare: "useExternal",
  panelCompare: "panelMeas",
  showHiddenText: "anchors",
  pageView: "printPreview",
  infoBadges: "problems",
  declutter: "anchors",
  upToParent: "openSheet",
  syncBlockSymbol: "pinTable",
  exportSubckt: "saveAs",
  copyImage: "paste",
  createSheet: "openSheet",
  lineStyle: "drawLine",
  gotoDefinition: "gotoLine",
  createSymbol: "newSymbol",
  openInclude: "open",
  helpStep: "step",
  helpMeas: "panelMeas",
  helpInclude: "open",
  helpStatement: "directive",
  editAsNetlist: "newNetlist",
  refreshGenerated: "redo",
  nextProblem: "problems",
  wrap: "text",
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
