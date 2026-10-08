/**
 * The non-modal card Ctrl+click on a trace label opens: the interval and,
 * per run, average and RMS (V and A only), AC bandwidths, or total noise.
 */
import { Copy, Sigma, X } from "lucide-react";
import { notify } from "../ui/toast";
import { formatEngLabel } from "./axes";
import type { WaveformController } from "./controller";
import type { IntegrateResult, IntegrateRow } from "./integrate";
import { useFloating } from "./floating";
import { plotColors, wavePrefs } from "./prefs";
import { traceLabelColor } from "./render";
import { useStore } from "../util/store";
import { findTrace } from "./state";
import { platformText } from "../commands/platformText";

function cols(r: IntegrateResult): { key: keyof IntegrateRow; label: string; unit: string }[] {
  if (r.kind === "noise") return [{ key: "total", label: "Total RMS noise", unit: r.unit === "V" || r.unit === "A" ? r.unit : "" }];
  if (r.kind === "ac")
    return [
      { key: "peak", label: "Peak", unit: "" },
      { key: "bw3", label: "−3 dB BW", unit: "Hz" },
      { key: "bwPower", label: "Power BW", unit: "Hz" },
    ];
  const c: { key: keyof IntegrateRow; label: string; unit: string }[] = [{ key: "avg", label: r.unit === "W" ? "Average dissipation" : "Average", unit: r.unit }];
  if (r.rows.some((row) => row.rms !== undefined)) c.push({ key: "rms", label: "RMS", unit: r.unit });
  return c;
}

/** Plain-text table of an integration result (clipboard). */
export function integrationText(r: IntegrateResult, xUnit: string): string {
  const c = cols(r);
  const lines = [`${r.trace}: ${formatEngLabel(r.from, xUnit, 6)} … ${formatEngLabel(r.to, xUnit, 6)}`];
  for (const row of r.rows) {
    const vals = c.map((k) => `${k.label} = ${fmt(row[k.key] as number | null | undefined, k.unit)}`);
    lines.push(`${row.label ? `${row.label}: ` : ""}${vals.join(", ")}`);
  }
  return lines.join("\n");
}

function fmt(v: number | null | undefined, unit: string): string {
  if (v === null || v === undefined || !Number.isFinite(v)) return "—";
  return formatEngLabel(v, unit, 5);
}

/** `docked`: shown in the plot's rail (default: the dock preference; a narrow plot floats it, G-06). */
export function IntegrateCard({ doc, docked: dockedProp }: { doc: WaveformController; docked?: boolean }) {
  const card = doc.integration;
  const prefs = useStore(wavePrefs);
  const docked = dockedProp ?? prefs.readoutDock === "right";
  const float = useFloating(doc, "integratePos", !docked && !!card);
  if (!card) return null;
  const pos = float.pos;
  const r = card.result;
  const hit = findTrace(doc.state, card.traceId);
  const color = hit ? traceLabelColor(plotColors(), hit.trace, doc.isStepped()) : undefined;
  const xUnit = doc.paneModel(hit?.pane ?? doc.state.panes[0]).xUnit;
  const c = cols(r);
  return (
    <div
      ref={float.ref}
      className={`wv-integrate${docked ? " docked" : ""}`}
      role="dialog"
      aria-label={`Integration of ${r.trace}`}
      data-testid="integrate-card"
      style={docked ? undefined : pos ? { right: pos.right, top: pos.top } : { right: 14, top: 40, visibility: "hidden" }}
      onPointerDown={(e) => e.stopPropagation()}
    >
      <div className="wv-integrate-head" {...(docked ? {} : float.handlers)}>
        <Sigma size={14} color="#0f9aa6" />
        <span className="wv-integrate-trace" style={{ color }}>
          {r.trace}
        </span>
        <span className="wv-integrate-range">
          {formatEngLabel(r.from, xUnit, 4)} … {formatEngLabel(r.to, xUnit, 4)}
        </span>
        <button
          className="wv-readout-close"
          title="Copy values"
          aria-label="Copy values"
          onClick={() => {
            void navigator.clipboard?.writeText(integrationText(r, xUnit)).then(() => notify("Copied", "success", 1200));
          }}
        >
          <Copy size={13} />
        </button>
        <button className="wv-readout-close" title="Close (Esc)" aria-label="Close" onClick={() => doc.closeIntegration()}>
          <X size={13} />
        </button>
      </div>
      <table className="wv-integrate-table">
        <thead>
          <tr>
            {r.rows.some((row) => row.label) && <th>Step</th>}
            {c.map((k) => (
              <th key={k.key}>{k.label}</th>
            ))}
          </tr>
        </thead>
        <tbody>
          {r.rows.map((row) => (
            <tr key={row.run}>
              {r.rows.some((x) => x.label) && <td className="wv-integrate-step">{row.label}</td>}
              {c.map((k) => (
                <td key={k.key} data-k={k.key}>
                  {k.key === "peak" && row.peakAt !== undefined ? `${fmt(row.peak, "")} @ ${formatEngLabel(row.peakAt, "Hz", 3)}` : fmt(row[k.key] as number | null | undefined, k.unit)}
                </td>
              ))}
            </tr>
          ))}
        </tbody>
      </table>
      <div className="wv-integrate-foot">{platformText("Over the visible range. Zoom, then Ctrl+click the label again to update.")}</div>
    </div>
  );
}
