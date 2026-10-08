/**
 * Editor for independent voltage and current sources: pick a waveform
 * function, fill in its parameters (or a PWL point table), and see the
 * transient waveform update live. DC, small-signal AC and parasitics /
 * active-load options sit beside the preview. The result is written to the
 * `Value`, `Value2` and `SpiceLine` attributes.
 */
import { useEffect, useMemo, useRef, useState, type ClipboardEvent } from "react";
import { ArrowDownToLine, FolderOpen, Plus, Settings2, Trash2 } from "lucide-react";
import { bridge } from "../bridge";
import { ATTR_IDS, getAttr, setAttr, type Attr, type AttrWindow, type SymbolDef, type SymbolInstance } from "../model/schematic";
import { Dialog, openModal } from "../ui/modal";
import { cssVar, themeChanged } from "../styles/theme";
import { formatEng, niceTicks } from "../util/units";
import type { AttributeEdit } from "./AttributeDialog";
import { effectiveWindows, windowVisible } from "./scene";
import {
  formatSourceSpec,
  isValidValue,
  parsePointText,
  parseSourceSpec,
  sampleSource,
  type ArgFn,
  type FormattedSource,
  type SourceFn,
  type SourceSamples,
  type PwlOptions,
  type SourceSpec,
} from "./sources";
import "./sourceDialog.css";
import { platformText } from "../commands/platformText";

type Kind = "V" | "I";

// ---------------------------------------------------------------- metadata

type ParamUnit = "value" | "s" | "Hz" | "1/s" | "°" | "";

interface ParamDef {
  label: string;
  unit: ParamUnit;
  /** Shown when blank: what an omitted parameter means. */
  placeholder: string;
}

const PARAMS: Record<ArgFn, ParamDef[]> = {
  pulse: [
    { label: "Initial value", unit: "value", placeholder: "0" },
    { label: "Pulsed value", unit: "value", placeholder: "0" },
    { label: "Delay", unit: "s", placeholder: "0" },
    { label: "Rise time", unit: "s", placeholder: "0" },
    { label: "Fall time", unit: "s", placeholder: "0" },
    { label: "On time", unit: "s", placeholder: "to the end" },
    { label: "Period", unit: "s", placeholder: "single pulse" },
    { label: "Cycles", unit: "", placeholder: "unlimited" },
  ],
  sine: [
    { label: "Offset", unit: "value", placeholder: "0" },
    { label: "Amplitude", unit: "value", placeholder: "0" },
    { label: "Frequency", unit: "Hz", placeholder: "1 / stop time" },
    { label: "Delay", unit: "s", placeholder: "0" },
    { label: "Damping", unit: "1/s", placeholder: "0" },
    { label: "Phase", unit: "°", placeholder: "0" },
    { label: "Cycles", unit: "", placeholder: "unlimited" },
  ],
  exp: [
    { label: "Initial value", unit: "value", placeholder: "0" },
    { label: "Target value", unit: "value", placeholder: "0" },
    { label: "Rise start", unit: "s", placeholder: "0" },
    { label: "Rise time constant", unit: "s", placeholder: "time step" },
    { label: "Fall start", unit: "s", placeholder: "rise start + step" },
    { label: "Fall time constant", unit: "s", placeholder: "time step" },
  ],
  sffm: [
    { label: "Offset", unit: "value", placeholder: "0" },
    { label: "Amplitude", unit: "value", placeholder: "0" },
    { label: "Carrier frequency", unit: "Hz", placeholder: "1 / stop time" },
    { label: "Modulation index", unit: "", placeholder: "0" },
    { label: "Signal frequency", unit: "Hz", placeholder: "1 / stop time" },
  ],
};

/** Starting arguments when a function is first picked. */
const STARTERS: Record<ArgFn, string[]> = {
  pulse: ["0", "1", "0", "1n", "1n", "0.5m", "1m"],
  sine: ["0", "1", "1k"],
  exp: ["0", "1", "0", "100u", "500u", "100u"],
  sffm: ["0", "1", "10k", "5", "1k"],
};

const FUNCS: { fn: SourceFn; label: string; blurb: string }[] = [
  { fn: "none", label: "DC only", blurb: "A constant value, with no time dependence." },
  { fn: "pulse", label: "Pulse", blurb: "Trapezoidal pulses, optionally repeating." },
  { fn: "sine", label: "Sine", blurb: "A sine wave with optional delay, damping and phase." },
  { fn: "exp", label: "Exp", blurb: "An exponential rise towards a target, then an exponential return." },
  { fn: "sffm", label: "SFFM", blurb: "A sine carrier frequency-modulated by a second sine." },
  { fn: "pwl", label: "PWL", blurb: "Straight segments through time/value points; the last value is held." },
  { fn: "pwlfile", label: "PWL file", blurb: "Time/value points read from a text file when the simulation runs." },
  { fn: "table", label: "Table", blurb: "The output as a function of the voltage across the source, interpolated between (voltage, output) pairs." },
];

const isArgFn = (fn: SourceFn): fn is ArgFn => fn === "pulse" || fn === "sine" || fn === "exp" || fn === "sffm";

// ---------------------------------------------------------------- attribute plumbing

type VisKey = "Value" | "Value2" | "SpiceLine";
const VIS_KEYS: VisKey[] = ["Value", "Value2", "SpiceLine"];

function attrText(inst: SymbolInstance, def: SymbolDef | null | undefined, key: string): string {
  return getAttr(inst.attrs, key) ?? (def ? getAttr(def.attrs, key) : undefined) ?? "";
}

function initialVisibility(inst: SymbolInstance, def: SymbolDef | null | undefined): Record<VisKey, boolean> {
  const wins = effectiveWindows(inst, def);
  const vis = (key: VisKey) => {
    const w = wins.find((x) => x.id === ATTR_IDS[key]);
    return !!w && windowVisible(w);
  };
  return { Value: vis("Value"), Value2: vis("Value2"), SpiceLine: vis("SpiceLine") };
}

/** Local position for a newly shown window: below the lowest visible one. */
function newWindowPos(wins: AttrWindow[]): { x: number; y: number; just: string } {
  const vis = wins.filter(windowVisible);
  if (!vis.length) return { x: 36, y: 0, just: "Left" };
  const low = vis.reduce((a, b) => (b.y > a.y ? b : a));
  const vertical = low.just.toUpperCase().startsWith("V");
  return vertical ? { x: low.x + 28, y: low.y, just: low.just } : { x: low.x, y: low.y + 28, just: low.just };
}

const norm = (s: string) => s.trim().replace(/\s+/g, " ");

/**
 * The attribute texts OK will leave on the part. An unchanged spec writes
 * nothing, so the attributes keep their text (a fresh source's placeholder
 * `V`/`I` included), and the preview must show that text, not the spec's.
 */
export function writtenSourceAttrs(inst: SymbolInstance, def: SymbolDef | null | undefined, initial: SourceSpec, spec: SourceSpec): FormattedSource {
  if (JSON.stringify(spec) !== JSON.stringify(initial)) return formatSourceSpec(spec);
  const t = (k: VisKey) => attrText(inst, def, k).trim() || null;
  return { value: t("Value") ?? "", value2: t("Value2"), spiceLine: t("SpiceLine") };
}

/** The netlist line the dialog previews (nodes shown as n+ n-). */
export function sourcePreviewLine(name: string, written: FormattedSource): string {
  return [name || "?", "n+ n-", written.value, written.value2, written.spiceLine].map((x) => (x ?? "").trim()).filter(Boolean).join(" ");
}

/** Build the attribute edit, touching only attributes whose text changed. */
export function applySourceEdit(
  inst: SymbolInstance,
  def: SymbolDef | null | undefined,
  initial: SourceSpec,
  spec: SourceSpec,
  vis: Record<VisKey, boolean>,
): AttributeEdit {
  let attrs: Attr[] = inst.attrs.map((a) => [...a] as Attr);
  if (JSON.stringify(spec) !== JSON.stringify(initial)) {
    const out = formatSourceSpec(spec);
    const next: Record<VisKey, string | null> = { Value: out.value, Value2: out.value2, SpiceLine: out.spiceLine };
    for (const key of VIS_KEYS) {
      const val = next[key];
      const before = attrText(inst, def, key);
      if (norm(val ?? "") === norm(before)) continue;
      const inherited = def ? getAttr(def.attrs, key) : undefined;
      if (val === null && !inherited && key !== "Value") attrs = attrs.filter(([k]) => k.toLowerCase() !== key.toLowerCase());
      else attrs = setAttr(attrs, key, val ?? "");
    }
  }
  let windows = inst.windows.map((w) => ({ ...w }));
  const before = initialVisibility(inst, def);
  for (const key of VIS_KEYS) {
    if (vis[key] === before[key]) continue;
    const id = ATTR_IDS[key];
    const symWin = def?.windows.find((w) => w.id === id);
    windows = windows.filter((w) => w.id !== id);
    if (vis[key]) {
      if (!symWin || !windowVisible(symWin)) {
        const pos = newWindowPos(effectiveWindows({ ...inst, windows }, def));
        windows.push({ id, x: pos.x, y: pos.y, just: pos.just, size: 2 });
      }
    } else {
      windows.push({ id, x: 0, y: 0, just: "Left", size: 0 });
    }
  }
  return { attrs, windows };
}

// ---------------------------------------------------------------- entry point

export interface SourceDialogOptions {
  /** Open the full attribute table with the edit in progress ("All attributes…"). */
  all?: (edit: AttributeEdit) => Promise<AttributeEdit | null>;
  /** The schematic's folder: PWL file paths are stored relative to it. */
  schematicDir?: string | null;
}

export function sourceDialog(inst: SymbolInstance, def: SymbolDef | null | undefined, kind: Kind, opts: SourceDialogOptions = {}): Promise<AttributeEdit | null> {
  return openModal<AttributeEdit | null | { all: AttributeEdit }>((close) => (
    <SourceDialog inst={inst} def={def} kind={kind} close={close} onAll={opts.all ? (e) => close({ all: e }) : undefined} schematicDir={opts.schematicDir ?? null} />
  )).then((r) => (r && "all" in r ? (opts.all ? opts.all(r.all) : r.all) : r));
}

/** `path` relative to `dir` when it is inside it (forward slashes), else as is. */
export function relativeTo(path: string, dir: string | null): string {
  if (!dir) return path;
  const norm = (x: string) => x.replace(/\\/g, "/").replace(/\/+$/, "");
  const p = norm(path);
  const d = norm(dir);
  return p.toLowerCase().startsWith(`${d.toLowerCase()}/`) ? p.slice(d.length + 1) : path;
}

function SourceDialog(props: {
  inst: SymbolInstance;
  def: SymbolDef | null | undefined;
  kind: Kind;
  close: (r: AttributeEdit | null) => void;
  onAll?: (e: AttributeEdit) => void;
  schematicDir: string | null;
}) {
  const { inst, def, kind, close, onAll, schematicDir } = props;
  const [name, setName] = useState(() => getAttr(inst.attrs, "InstName") ?? "");
  const initial = useMemo(
    () => parseSourceSpec(attrText(inst, def, "Value"), attrText(inst, def, "Value2"), attrText(inst, def, "SpiceLine")),
    [inst, def],
  );
  const [spec, setSpec] = useState<SourceSpec>(initial);
  const [vis, setVis] = useState(() => initialVisibility(inst, def));
  // Arguments of functions the user switched away from, restored on return.
  const stash = useRef<Partial<Record<SourceFn, Pick<SourceSpec, "args" | "keyword">>>>({});
  const firstField = useRef<HTMLDivElement>(null);

  useEffect(() => {
    const el = firstField.current?.querySelector<HTMLInputElement>("input");
    el?.focus();
    el?.select();
  }, []);

  const unit = kind === "V" ? "V" : "A";
  const update = (patch: Partial<SourceSpec>) => setSpec((s) => ({ ...s, ...patch }));
  const pick = (fn: SourceFn) => {
    if (fn === spec.fn || (fn === "pwlfile" && spec.fn === "scopedata")) return;
    stash.current[spec.fn] = { args: spec.args, keyword: spec.keyword };
    const saved = stash.current[fn];
    const patch: Partial<SourceSpec> = { fn, args: saved?.args ?? (isArgFn(fn) ? [...STARTERS[fn]] : []), keyword: saved?.keyword };
    if (fn === "table" && !spec.table?.length) {
      patch.table = [
        ["0", "0"],
        ["1", kind === "V" ? "1" : "1m"],
      ];
    }
    if (fn === "pwl" && !spec.pwl.length) {
      patch.pwl = [
        ["0", "0"],
        ["1m", "1"],
      ];
    }
    update(patch);
  };

  const samples = useMemo(() => sampleSource(spec), [spec]);
  const out = writtenSourceAttrs(inst, def, initial, spec);
  const result = (): AttributeEdit => {
    const e = applySourceEdit(inst, def, initial, spec, vis);
    const before = getAttr(inst.attrs, "InstName") ?? "";
    return name.trim() && name.trim() !== before ? { ...e, attrs: setAttr(e.attrs, "InstName", name.trim()) } : e;
  };
  const submit = () => close(result());
  const browse = async () => {
    const r = await bridge.openDialog({ title: "PWL points file", filters: [{ name: "Text", extensions: ["txt", "csv", "pwl", "dat"] }, { name: "All files", extensions: ["*"] }], defaultPath: schematicDir ?? undefined });
    if (r?.[0]) update({ pwlFile: relativeTo(r[0], schematicDir) });
  };
  const setOpts = (patch: Partial<PwlOptions>) => update({ pwlOpts: { repeat: "", timeScale: "", valueScale: "", ...spec.pwlOpts, ...patch } });
  const funcs = initial.fn === "raw" ? [...FUNCS, { fn: "raw" as SourceFn, label: "Custom", blurb: "A form this editor doesn't model; edit its text directly." }] : FUNCS;
  const blurb = funcs.find((f) => f.fn === (spec.fn === "scopedata" ? "pwlfile" : spec.fn))?.blurb;

  return (
    <Dialog
      title={`${name || inst.name} — ${kind === "V" ? "voltage" : "current"} source`}
      onClose={() => close(null)}
      onSubmit={submit}
      width={900}
      footer={
        <>
          {onAll && (
            <button className="ts-btn" onClick={() => onAll(result())} title={platformText("Every attribute, with visibility (Ctrl+right-click)")}>
              <Settings2 size={14} /> All attributes…
            </button>
          )}
          <span style={{ flex: 1 }} />
          <button className="ts-btn" onClick={() => close(null)}>
            Cancel
          </button>
          <button className="ts-btn primary" onClick={submit}>
            OK
          </button>
        </>
      }
    >
      <div className="src-head">
        <label className="src-name">
          <span>Name</span>
          <input className="ts-input mono" value={name} spellCheck={false} aria-label="Instance name" onChange={(e) => setName(e.target.value)} />
        </label>
        <code className="src-line" title="The netlist line this source writes">
          {sourcePreviewLine(name, out)}
        </code>
      </div>
      <div className="src-dlg">
        <div className="src-left">
          <div className="src-seg" role="radiogroup" aria-label="Waveform">
            {funcs.map((f) => (
              <button
                key={f.fn}
                role="radio"
                aria-checked={spec.fn === f.fn || (f.fn === "pwlfile" && spec.fn === "scopedata")}
                className={`src-seg-btn${spec.fn === f.fn || (f.fn === "pwlfile" && spec.fn === "scopedata") ? " on" : ""}`}
                onClick={() => pick(f.fn)}
              >
                {f.label}
              </button>
            ))}
          </div>
          <div className="src-fn-head">
            <p className="src-blurb">{blurb}</p>
            <label className="ts-check src-vis">
              <input type="checkbox" checked={vis.Value} onChange={(e) => setVis({ ...vis, Value: e.target.checked })} />
              Show on schematic
            </label>
          </div>
          <div className="src-fn-body" ref={firstField}>
            {spec.fn === "none" && (
              <div className="src-params">
                <Field label="Value" unit={unit} value={spec.dc} placeholder="0" onChange={(dc) => update({ dc })} />
              </div>
            )}
            {isArgFn(spec.fn) && <ArgFields fn={spec.fn} args={spec.args} unit={unit} onChange={(args) => update({ args })} />}
            {spec.fn === "pwl" && <PwlTable points={spec.pwl} unit={unit} onChange={(pwl) => update({ pwl })} />}
            {(spec.fn === "pwlfile" || spec.fn === "scopedata") && (
              <div className="src-params">
                <div className="src-file-row">
                  <Field label="File" value={spec.pwlFile} placeholder="points.txt" wide mono check={false} onChange={(pwlFile) => update({ pwlFile })} />
                  <button className="ts-btn src-browse" onClick={() => void browse()} title="Choose the points file (stored relative to the schematic)">
                    <FolderOpen size={14} className="src-ic-amber" /> Browse…
                  </button>
                </div>
                <label className="ts-check">
                  <input type="checkbox" checked={spec.fn === "scopedata"} onChange={(e) => update({ fn: e.target.checked ? "scopedata" : "pwlfile" })} />
                  Tolerant reader (SCOPEDATA): plain numbers only, repeated times averaged
                </label>
                <p className="ts-hint src-note">
                  A path relative to the schematic&apos;s folder, or absolute. The file holds time/value pairs separated by spaces, commas or new lines.
                </p>
              </div>
            )}
            {(spec.fn === "pwl" || spec.fn === "pwlfile" || spec.fn === "scopedata") && (
              <div className="src-params src-pwlopts" aria-label="PWL options">
                <label className="src-field">
                  <span className="src-label">Repeat</span>
                  <span className="src-input">
                    <select
                      value={!spec.pwlOpts?.repeat ? "" : spec.pwlOpts.repeat.toLowerCase() === "forever" ? "forever" : "count"}
                      aria-label="Repeat"
                      onChange={(e) => setOpts({ repeat: e.target.value === "count" ? "2" : e.target.value })}
                    >
                      <option value="">Once</option>
                      <option value="count">A number of times</option>
                      <option value="forever">Forever</option>
                    </select>
                  </span>
                </label>
                {spec.pwlOpts?.repeat && spec.pwlOpts.repeat.toLowerCase() !== "forever" && (
                  <Field label="Times" value={spec.pwlOpts.repeat} placeholder="2" onChange={(repeat) => setOpts({ repeat })} />
                )}
                <Field label="Time scale" value={spec.pwlOpts?.timeScale ?? ""} placeholder="1" onChange={(timeScale) => setOpts({ timeScale })} />
                <Field label="Value scale" value={spec.pwlOpts?.valueScale ?? ""} placeholder="1" onChange={(valueScale) => setOpts({ valueScale })} />
              </div>
            )}
            {spec.fn === "table" && (
              <PwlTable points={spec.table ?? []} unit={unit} onChange={(table) => update({ table })} xLabel="Voltage across (V)" relative={false} />
            )}
            {spec.fn === "raw" && (
              <div className="src-params">
                <Field label="Function" value={spec.raw} wide mono check={false} onChange={(raw) => update({ raw })} />
              </div>
            )}
          </div>
          <label className="src-extra">
            <span>Other options</span>
            <input
              className="ts-input mono"
              value={spec.extra}
              placeholder="kept exactly as written"
              spellCheck={false}
              onChange={(e) => update({ extra: e.target.value })}
            />
          </label>
        </div>

        <div className="src-right">
          <WavePreview samples={samples} unit={unit} />
          {spec.fn !== "none" && (
            <section className="src-section">
              <header>
                <h4>DC value</h4>
              </header>
              <div className="src-params">
                <Field label="DC value" unit={unit} value={spec.dc} placeholder="none" onChange={(dc) => update({ dc })} />
              </div>
              <p className="ts-hint src-note">Optional. Written in front of the waveform as DC …</p>
            </section>
          )}
          <section className="src-section">
            <header>
              <h4>AC (small signal)</h4>
              <label className="ts-check src-vis">
                <input type="checkbox" checked={vis.Value2} onChange={(e) => setVis({ ...vis, Value2: e.target.checked })} />
                Show on schematic
              </label>
            </header>
            <div className="src-params">
              <Field
                label="Amplitude"
                unit={unit}
                value={spec.ac?.amp ?? ""}
                placeholder="none"
                onChange={(amp) => update({ ac: { amp, phase: spec.ac?.phase ?? "" } })}
              />
              <Field
                label="Phase"
                unit="°"
                value={spec.ac?.phase ?? ""}
                placeholder="0"
                onChange={(phase) => update({ ac: { amp: spec.ac?.amp ?? "", phase } })}
              />
            </div>
          </section>
          {kind === "V" ? (
            <section className="src-section">
              <header>
                <h4>Parasitics</h4>
                <label className="ts-check src-vis">
                  <input type="checkbox" checked={vis.SpiceLine} onChange={(e) => setVis({ ...vis, SpiceLine: e.target.checked })} />
                  Show on schematic
                </label>
              </header>
              <div className="src-params">
                <Field label="Series resistance" unit="Ω" value={spec.rser} placeholder="0" onChange={(rser) => update({ rser })} />
                <Field label="Parallel capacitance" unit="F" value={spec.cpar} placeholder="0" onChange={(cpar) => update({ cpar })} />
              </div>
            </section>
          ) : (
            <section className="src-section">
              <header>
                <h4>Active load</h4>
              </header>
              <label className="ts-check">
                <input type="checkbox" checked={spec.load} onChange={(e) => update({ load: e.target.checked })} />
                Behave as a load
              </label>
              <p className="ts-hint src-note">The current falls to zero as the voltage across the source collapses, so it never delivers power.</p>
            </section>
          )}
        </div>
      </div>

      <div className="src-result" aria-label="Resulting attributes">
        <ResultRow name="Value" text={out.value} shown={vis.Value} />
        <ResultRow name="Value2" text={out.value2} shown={vis.Value2} />
        {(kind === "V" || out.spiceLine) && <ResultRow name="SpiceLine" text={out.spiceLine} shown={vis.SpiceLine} />}
      </div>
    </Dialog>
  );
}

// ---------------------------------------------------------------- pieces

function unitText(u: ParamUnit, valueUnit: string): string {
  return u === "value" ? valueUnit : u;
}

function Field(props: {
  label: string;
  value: string;
  onChange: (v: string) => void;
  unit?: string;
  placeholder?: string;
  wide?: boolean;
  mono?: boolean;
  /** Validate as a number/expression (default true). */
  check?: boolean;
}) {
  const { label, value, onChange, unit, placeholder, wide, mono = true, check = true } = props;
  const bad = check && !isValidValue(value);
  return (
    <label className={`src-field${wide ? " wide" : ""}`}>
      <span className="src-label">{label}</span>
      <span className={`src-input${bad ? " invalid" : ""}`}>
        <input
          className={mono ? "mono" : undefined}
          value={value}
          placeholder={placeholder}
          spellCheck={false}
          aria-label={label}
          aria-invalid={bad || undefined}
          title={bad ? "Not a number (use 1k, 2.2u, 10meg … or a {expression})" : undefined}
          onChange={(e) => onChange(e.target.value)}
        />
        {unit && <span className="src-unit">{unit}</span>}
      </span>
    </label>
  );
}

function ArgFields({ fn, args, unit, onChange }: { fn: ArgFn; args: string[]; unit: string; onChange: (a: string[]) => void }) {
  const defs = PARAMS[fn];
  const count = Math.max(defs.length, args.length);
  const set = (i: number, v: string) => {
    const next = [...args];
    while (next.length <= i) next.push("");
    next[i] = v;
    onChange(next);
  };
  return (
    <div className="src-params">
      {Array.from({ length: count }, (_, i) => {
        const d = defs[i] ?? { label: `Argument ${i + 1}`, unit: "" as ParamUnit, placeholder: "" };
        return <Field key={i} label={d.label} unit={unitText(d.unit, unit)} value={args[i] ?? ""} placeholder={d.placeholder} onChange={(v) => set(i, v)} />;
      })}
    </div>
  );
}

function PwlTable({ points, unit, onChange, xLabel = "Time (s)", relative = true }: { points: [string, string][]; unit: string; onChange: (p: [string, string][]) => void; xLabel?: string; relative?: boolean }) {
  const set = (i: number, col: 0 | 1, v: string) => onChange(points.map((p, j) => (j === i ? (col === 0 ? [v, p[1]] : [p[0], v]) : p)));
  const insertAfter = (i: number) => onChange([...points.slice(0, i + 1), ["", ""], ...points.slice(i + 1)]);
  const remove = (i: number) => onChange(points.filter((_, j) => j !== i));
  const onPaste = (i: number) => (e: ClipboardEvent<HTMLInputElement>) => {
    const text = e.clipboardData.getData("text/plain");
    const pts = parsePointText(text);
    if (pts.length < 1 || (pts.length === 1 && pts[0][1] === "")) return; // a single value: normal paste
    e.preventDefault();
    const next = [...points];
    pts.forEach((p, k) => (next[i + k] = p));
    onChange(next);
  };
  return (
    <div className="src-pwl">
      <div className="src-pwl-scroll">
        <table>
          <thead>
            <tr>
              <th className="n">#</th>
              <th>{xLabel}</th>
              <th>Value ({unit})</th>
              <th />
            </tr>
          </thead>
          <tbody>
            {points.map(([t, v], i) => (
              <tr key={i}>
                <td className="n">{i + 1}</td>
                <td>
                  <input
                    className={`mono${isValidValue(t, relative) ? "" : " invalid"}`}
                    value={t}
                    aria-label={`${relative ? "Time" : "Input"} ${i + 1}`}
                    spellCheck={false}
                    onChange={(e) => set(i, 0, e.target.value)}
                    onPaste={onPaste(i)}
                  />
                </td>
                <td>
                  <input
                    className={`mono${isValidValue(v) ? "" : " invalid"}`}
                    value={v}
                    aria-label={`Value ${i + 1}`}
                    spellCheck={false}
                    onChange={(e) => set(i, 1, e.target.value)}
                    onPaste={onPaste(i)}
                  />
                </td>
                <td className="act">
                  <button className="ts-icon-btn" title="Insert a point below" aria-label={`Insert after ${i + 1}`} onClick={() => insertAfter(i)}>
                    <ArrowDownToLine size={14} />
                  </button>
                  <button className="ts-icon-btn" title="Remove this point" aria-label={`Remove ${i + 1}`} onClick={() => remove(i)}>
                    <Trash2 size={14} />
                  </button>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
      <div className="src-pwl-foot">
        <button className="ts-btn" onClick={() => onChange([...points, ["", ""]])}>
          <Plus size={14} /> Add point
        </button>
        <span className="ts-hint">
          Paste two columns from a spreadsheet or text file.{relative && <> A time starting with <code>+</code> is relative to the previous point.</>}
        </span>
      </div>
    </div>
  );
}

function ResultRow({ name, text, shown }: { name: string; text: string | null; shown: boolean }) {
  return (
    <div className="src-result-row">
      <span className="src-result-key">{name}</span>
      {text ? <code className="src-result-text">{text}</code> : <span className="src-result-empty">(not set)</span>}
      {text && !shown && <span className="sch-chip">hidden</span>}
    </div>
  );
}

// ---------------------------------------------------------------- preview

function WavePreview({ samples, unit }: { samples: SourceSamples; unit: string }) {
  const ref = useRef<HTMLCanvasElement>(null);
  const [size, setSize] = useState({ w: 0, h: 0 });

  useEffect(() => {
    const el = ref.current;
    if (!el) return;
    const measure = () => setSize({ w: el.clientWidth, h: el.clientHeight });
    measure();
    if (typeof ResizeObserver === "undefined") return;
    const ro = new ResizeObserver(measure);
    ro.observe(el);
    return () => ro.disconnect();
  }, []);

  const [themeTick, setThemeTick] = useState(0);
  useEffect(() => themeChanged.subscribe(() => setThemeTick((n) => n + 1)), []);

  useEffect(() => {
    const canvas = ref.current;
    const ctx = canvas?.getContext?.("2d");
    if (!canvas || !ctx || size.w <= 0 || size.h <= 0) return;
    drawPreview(canvas, ctx, size.w, size.h, samples, unit);
  }, [samples, unit, size, themeTick]);

  return (
    <div className="src-preview">
      <canvas ref={ref} aria-label="Waveform preview" role="img" />
      {samples.error && <div className="src-preview-msg">
          <span>{samples.error}</span>
        </div>}
    </div>
  );
}

function drawPreview(canvas: HTMLCanvasElement, ctx: CanvasRenderingContext2D, w: number, h: number, s: SourceSamples, unit: string) {
  const dpr = window.devicePixelRatio || 1;
  canvas.width = Math.round(w * dpr);
  canvas.height = Math.round(h * dpr);
  ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
  ctx.fillStyle = cssVar("--wave-bg");
  ctx.fillRect(0, 0, w, h);

  const L = 52;
  const R = 12;
  const T = 10;
  const B = 22;
  const pw = w - L - R;
  const ph = h - T - B;
  if (pw <= 10 || ph <= 10) return;

  let lo = Infinity;
  let hi = -Infinity;
  for (const v of s.v) {
    if (!Number.isFinite(v)) continue;
    if (v < lo) lo = v;
    if (v > hi) hi = v;
  }
  if (!Number.isFinite(lo)) {
    lo = -1;
    hi = 1;
  } else if (hi - lo < 1e-12 * Math.max(1, Math.abs(hi))) {
    const pad = Math.abs(hi) > 0 ? Math.abs(hi) * 0.5 : 1;
    lo -= pad;
    hi += pad;
  } else {
    const pad = (hi - lo) * 0.08;
    lo -= pad;
    hi += pad;
  }
  const x = (t: number) => L + (t / s.tStop) * pw;
  const y = (v: number) => T + ph - ((v - lo) / (hi - lo)) * ph;

  ctx.font = `10px ${cssVar("--font-mono")}`;
  ctx.lineWidth = 1;
  const grid = cssVar("--wave-grid");
  const text = cssVar("--wave-text");

  const xt = niceTicks(0, s.tStop, Math.max(2, Math.floor(pw / 80)));
  ctx.textAlign = "center";
  ctx.textBaseline = "top";
  for (const t of xt.ticks) {
    const px = Math.round(x(t)) + 0.5;
    ctx.strokeStyle = grid;
    ctx.beginPath();
    ctx.moveTo(px, T);
    ctx.lineTo(px, T + ph);
    ctx.stroke();
    ctx.fillStyle = text;
    ctx.fillText(formatEng(t, "s", 3), Math.min(Math.max(px, L + 12), w - 18), T + ph + 5);
  }
  const yt = niceTicks(lo, hi, Math.max(2, Math.floor(ph / 36)));
  ctx.textAlign = "right";
  ctx.textBaseline = "middle";
  for (const v of yt.ticks) {
    const py = Math.round(y(v)) + 0.5;
    ctx.strokeStyle = v === 0 ? cssVar("--wave-axis") : grid;
    ctx.beginPath();
    ctx.moveTo(L, py);
    ctx.lineTo(L + pw, py);
    ctx.stroke();
    ctx.fillStyle = text;
    ctx.fillText(formatEng(v, unit, 3), L - 6, py);
  }
  ctx.strokeStyle = cssVar("--wave-axis");
  ctx.strokeRect(L + 0.5, T + 0.5, pw - 1, ph - 1);

  if (!s.t.length) return;
  ctx.save();
  ctx.beginPath();
  ctx.rect(L, T, pw, ph);
  ctx.clip();
  ctx.strokeStyle = cssVar("--trace-0");
  ctx.lineWidth = 1.6;
  ctx.lineJoin = "round";
  ctx.beginPath();
  let pen = false;
  for (let i = 0; i < s.t.length; i++) {
    const v = s.v[i];
    if (!Number.isFinite(v)) {
      pen = false;
      continue;
    }
    if (pen) ctx.lineTo(x(s.t[i]), y(v));
    else ctx.moveTo(x(s.t[i]), y(v));
    pen = true;
  }
  ctx.stroke();
  ctx.restore();
}
