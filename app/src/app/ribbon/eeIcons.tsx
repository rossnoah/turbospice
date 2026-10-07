/**
 * Schematic glyphs for the ribbon and panels (resistor, capacitor, …), drawn
 * in the lucide style (24×24 viewBox, round strokes, currentColor) so they
 * sit naturally next to lucide icons. Our own generic drawings.
 */
import type { JSX, ReactNode } from "react";

export interface GlyphProps {
  size?: number;
  strokeWidth?: number;
  className?: string;
  /** Accepted for parity with lucide icons; glyphs carry their own colors. */
  fill?: string;
  fillOpacity?: number;
}

export type IconComponent = (p: GlyphProps) => JSX.Element;

function glyph(children: ReactNode): IconComponent {
  const G = ({ size = 24, strokeWidth = 1.75, className }: GlyphProps) => (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth={strokeWidth}
      strokeLinecap="round"
      strokeLinejoin="round"
      className={className}
      aria-hidden="true"
    >
      {children}
    </svg>
  );
  // These glyphs carry their own colours: ColorIcon keeps them as they are.
  (G as IconComponent & { multicolor?: boolean }).multicolor = true;
  return G;
}

export const ResistorIcon = glyph(
  <>
    <path d="M1.5 12h4M18.5 12h4" stroke="#6b4a2b" />
    <rect x="5.5" y="8" width="13" height="8" rx="3" fill="#e4c193" stroke="#8a5a2b" />
    <path d="M9 8.3v7.4" stroke="#c0392b" strokeWidth="1.6" />
    <path d="M12 8.3v7.4" stroke="#7d3c98" strokeWidth="1.6" />
    <path d="M15 8.3v7.4" stroke="#d4a017" strokeWidth="1.6" />
  </>,
);
export const CapacitorIcon = glyph(
  <>
    <path d="M1.5 12h7.5M15 12h7.5" stroke="#1f4e99" />
    <rect x="8.5" y="4" width="2.6" height="16" rx="0.8" fill="#2b7cd3" stroke="#1f4e99" strokeWidth="1" />
    <rect x="12.9" y="4" width="2.6" height="16" rx="0.8" fill="#2b7cd3" stroke="#1f4e99" strokeWidth="1" />
  </>,
);
export const InductorIcon = glyph(
  <>
    <path d="M1 15h2.5M18.5 15H23" stroke="#444" />
    <path d="M3.5 15a3 3 0 0 1 5 0a3 3 0 0 1 5 0a3 3 0 0 1 5 0" stroke="#ca5010" strokeWidth="2.1" />
    <path d="M4 18.5h14" stroke="#5f6b7a" strokeWidth="1.3" />
  </>,
);
export const DiodeIcon = glyph(
  <>
    <path d="M1.5 12h6.5M16 12h6.5" stroke="#444" />
    <path d="M8 5.5v13l8-6.5z" fill="#e8615a" stroke="#a4262c" />
    <path d="M16 5.5v13" stroke="#a4262c" strokeWidth="2.2" />
  </>,
);
export const VoltageIcon = glyph(
  <>
    <path d="M12 1.5v3.5M12 19v3.5" stroke="#444" />
    <circle cx="12" cy="12" r="7" fill="#fde7d4" stroke="#ca5010" />
    <path d="M12 7.5v4M10 9.5h4" stroke="#c0392b" strokeWidth="1.6" />
    <path d="M10 15h4" stroke="#1f4e99" strokeWidth="1.6" />
  </>,
);
export const CurrentIcon = glyph(
  <>
    <path d="M12 1.5v3.5M12 19v3.5" stroke="#444" />
    <circle cx="12" cy="12" r="7" fill="#f5dcf2" stroke="#b4009e" />
    <path d="M12 16V8M9.5 10.5 12 8l2.5 2.5" stroke="#b4009e" strokeWidth="1.7" />
  </>,
);
export const GroundIcon = glyph(
  <>
    <path d="M12 2.5v9" stroke="#444" />
    <path d="M4.5 12h15" stroke="#107c10" strokeWidth="2.4" />
    <path d="M7.5 16h9" stroke="#107c10" strokeWidth="2.2" />
    <path d="M10.3 20h3.4" stroke="#107c10" strokeWidth="2" />
  </>,
);
export const OpAmpIcon = glyph(
  <>
    <path d="M2 9h4M2 15h4M20 12h2" stroke="#444" />
    <path d="M6 4v16l14-8z" fill="#e3d9f3" stroke="#8764b8" />
    <path d="M8 9h3M9.5 7.5v3M8 15h3" stroke="#5c2e91" />
  </>,
);
export const DirectiveIcon = glyph(
  <>
    <rect x="3.5" y="3.5" width="17" height="17" rx="2" fill="#e8eef8" stroke="#1f4e99" />
    <circle cx="7.5" cy="9" r="1.1" fill="#1f4e99" stroke="none" />
    <path d="M10.5 9h6.5M7 13h10M7 16.5h7" stroke="#2b7cd3" />
  </>,
);
