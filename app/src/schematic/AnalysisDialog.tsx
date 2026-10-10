/**
 * Configure Analysis dialog (tabs for .tran/.ac/.dc/.noise/.tf/.op/.fra) and the
 * .step helper. Both keep their fields and the directive text in two-way sync:
 * editing a field rewrites the text, editing the text re-parses into the
 * fields (when it parses; otherwise the text is kept and flagged).
 */
import { useEffect, useId, useRef, useState, type ReactNode } from "react";
import { Dialog, openModal } from "../ui/modal";
import { formatEng } from "../util/units";
import {
  analysisKindOf,
  defaultAnalysis,
  defaultStep,
  formatAnalysis,
  formatStep,
  frequencyValues,
  getOption,
  hasFlag,
  isValueLike,
  parseAnalysis,
  parseStep,
  setFlag,
  setOption,
  stepValues,
  sweepValues,
  type AcAnalysis,
  type Analysis,
  type AnalysisKind,
  type DcAnalysis,
  type DcSweep,
  type FraAnalysis,
  type NoiseAnalysis,
  type StepCommand,
  type StepTarget,
  type SweepPreview,
  type SweepType,
  type TfAnalysis,
  type TranAnalysis,
  type TranFlag,
} from "./analysis";
import "./analysisDialog.css";

// ------------------------------------------------------------------ shared bits

const IS_MAC = typeof navigator !== "undefined" && /Mac|iPhone|iPad/.test(navigator.platform);
const MOD = IS_MAC ? "⌘" : "Ctrl+";

const SWEEP_LABELS: { type: SweepType; label: string }[] = [
  { type: "lin", label: "Linear" },
  { type: "oct", label: "Octave" },
  { type: "dec", label: "Decade" },
  { type: "list", label: "List" },
];

function valueBad(v: string | undefined, required: boolean): boolean {
  const t = (v ?? "").trim();
  if (!t) return required;
  return !isValueLike(t);
}

function nameBad(v: string): boolean {
  return !/^\S+$/.test(v.trim());
}

function outputBad(v: string, allowCurrent: boolean): boolean {
  const t = v.trim();
  return !(/^v\([^()\s]+(\s*,\s*[^()\s]+)?\)$/i.test(t) || (allowCurrent && /^i\([^()\s]+\)$/i.test(t)));
}

/** One labelled row: label, control, short helper text. */
function Row({ label, hint, children }: { label: string; hint?: ReactNode; children: ReactNode }) {
  return (
    <label className="an-row">
      <span className="an-label">{label}</span>
      <span className="an-control">{children}</span>
      <span className="an-hint">{hint}</span>
    </label>
  );
}

function TextInput({ value, onChange, bad, list, placeholder, label }: { value: string; onChange: (v: string) => void; bad?: boolean; list?: string; placeholder?: string; label?: string }) {
  return (
    <input
      className={`ts-input mono an-input${bad ? " invalid" : ""}`}
      value={value}
      list={list}
      placeholder={placeholder}
      aria-label={label}
      aria-invalid={bad || undefined}
      spellCheck={false}
      autoCapitalize="off"
      autoComplete="off"
      onChange={(e) => onChange(e.target.value)}
    />
  );
}

function NumRow({ label, hint, value, onChange, required = true, placeholder }: { label: string; hint?: ReactNode; value: string | undefined; onChange: (v: string) => void; required?: boolean; placeholder?: string }) {
  return (
    <Row label={label} hint={hint}>
      <TextInput value={value ?? ""} onChange={onChange} bad={valueBad(value, required)} placeholder={placeholder} />
    </Row>
  );
}

/** Space-separated list of values; keeps its own text so spaces can be typed. */
function ListRow({ label, hint, list, onChange }: { label: string; hint?: ReactNode; list: string[]; onChange: (l: string[]) => void }) {
  const joined = list.join(" ");
  const [text, setText] = useState(joined);
  const [seen, setSeen] = useState(joined);
  if (seen !== joined) {
    setSeen(joined);
    if (split(text).join(" ") !== joined) setText(joined);
  }
  const bad = !list.length || list.some((v) => !isValueLike(v));
  return (
    <Row label={label} hint={hint}>
      <TextInput
        value={text}
        bad={bad}
        placeholder="1k 2k 5k"
        onChange={(v) => {
          setText(v);
          const l = split(v);
          setSeen(l.join(" "));
          onChange(l);
        }}
      />
    </Row>
  );
}

function split(v: string): string[] {
  return v.split(/[\s,]+/).filter(Boolean);
}

function SweepTypePicker({ value, onChange, label }: { value: SweepType; onChange: (t: SweepType) => void; label: string }) {
  return (
    <div className="an-row">
      <span className="an-label">{label}</span>
      <div className="ts-segmented an-seg" role="radiogroup" aria-label={label}>
        {SWEEP_LABELS.map((s) => (
          <button key={s.type} type="button" role="radio" aria-checked={value === s.type} className={value === s.type ? "active" : ""} onClick={() => onChange(s.type)}>
            {s.label}
          </button>
        ))}
      </div>
    </div>
  );
}

function pointsLabel(t: SweepType): string {
  return t === "oct" ? "Points per octave" : t === "dec" ? "Points per decade" : "Total points";
}

function Preview({ p, unit = "" }: { p: SweepPreview; unit?: string }) {
  if (p.error || p.count === null) return <div className="an-preview bad">{p.error ?? "Enter numbers to see the points."}</div>;
  const vals = p.first.map((v) => formatEng(v, unit, 5));
  const shown = p.last !== undefined ? [...vals, "…", formatEng(p.last, unit, 5)] : vals;
  return (
    <div className={`an-preview${p.count < 2 || p.note ? " warn" : ""}`}>
      <strong>
        {p.count} {p.count === 1 ? "point" : "points"}
      </strong>
      <span className="mono">{shown.join(", ")}</span>
      {p.count < 2 && <span>(a sweep needs at least two)</span>}
      {p.note && <span className="an-preview-note">{p.note}</span>}
    </div>
  );
}

/** Frequency sweep block shared by AC and noise. */
function FreqSweep<T extends AcAnalysis | NoiseAnalysis>({ a, set }: { a: T; set: (a: T) => void }) {
  return (
    <>
      <SweepTypePicker label="Sweep type" value={a.sweep} onChange={(sweep) => set({ ...a, sweep, list: a.list ?? (sweep === "list" ? [a.fstart || "1k"].filter(Boolean) : undefined), points: a.points || "10000", fstart: a.fstart || "1", fstop: a.fstop || "1meg" })} />
      {a.sweep === "list" ? (
        <ListRow label="Frequencies" hint="Each frequency to solve at, separated by spaces." list={a.list ?? []} onChange={(list) => set({ ...a, list })} />
      ) : (
        <>
          <NumRow label={pointsLabel(a.sweep)} hint={a.sweep === "lin" ? "Evenly spaced across the whole range." : "Logarithmically spaced."} value={a.points} onChange={(points) => set({ ...a, points })} />
          <NumRow label="Start frequency" hint="Hz" value={a.fstart} onChange={(fstart) => set({ ...a, fstart })} />
          <NumRow label="Stop frequency" hint="Hz" value={a.fstop} onChange={(fstop) => set({ ...a, fstop })} />
        </>
      )}
      <Preview p={frequencyValues(a.sweep, a.points, a.fstart, a.fstop, a.list)} unit="Hz" />
    </>
  );
}

/** Focus the first field once mounted (the shared Dialog would focus its close button). */
function useInitialFocus(rootRef: React.RefObject<HTMLElement | null>) {
  useEffect(() => {
    const raf = requestAnimationFrame(() => {
      const el = rootRef.current?.querySelector<HTMLInputElement>(".an-panel input.ts-input, .an-row input.ts-input, .an-directive-input");
      el?.focus();
      el?.select();
    });
    return () => cancelAnimationFrame(raf);
  }, [rootRef]);
}

/** Ctrl/Cmd + digit shortcuts for the topmost dialog. */
function useDigitShortcuts(rootRef: React.RefObject<HTMLElement | null>, count: number, onDigit: (i: number) => void) {
  const cb = useRef(onDigit);
  useEffect(() => {
    cb.current = onDigit;
  });
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (!(e.metaKey || e.ctrlKey) || e.altKey || e.shiftKey) return;
      const n = Number(e.key);
      if (!Number.isInteger(n) || n < 1 || n > count) return;
      const root = rootRef.current?.closest(".ts-dialog");
      const dialogs = document.querySelectorAll(".ts-dialog");
      if (!root || dialogs[dialogs.length - 1] !== root) return;
      e.preventDefault();
      e.stopPropagation();
      cb.current(n - 1);
    };
    window.addEventListener("keydown", onKey, true);
    return () => window.removeEventListener("keydown", onKey, true);
  }, [rootRef, count]);
}

function Datalists({ id, sources, nets, params }: { id: string; sources?: string[]; nets?: string[]; params?: string[] }) {
  return (
    <>
      {sources && (
        <datalist id={`${id}-src`}>
          {sources.map((s) => (
            <option key={s} value={s} />
          ))}
        </datalist>
      )}
      {nets && (
        <datalist id={`${id}-out`}>
          {nets
            .filter((n) => n !== "0")
            .map((n) => (
              <option key={n} value={`V(${n})`} />
            ))}
        </datalist>
      )}
      {params && (
        <datalist id={`${id}-par`}>
          {params.map((p) => (
            <option key={p} value={p} />
          ))}
        </datalist>
      )}
    </>
  );
}

/** Bottom directive line; edits are reported raw, `bad` marks text that didn't parse. */
function DirectiveLine({ value, bad, onChange, label }: { value: string; bad: boolean; onChange: (v: string) => void; label: string }) {
  return (
    <div className="an-directive">
      <div className="an-directive-head">
        <span>{label}</span>
        <span className={`an-directive-status${bad ? " bad" : ""}`}>{bad ? "Not understood; the fields above are not updated. OK keeps this text as is." : "Edit here or above; both stay in sync."}</span>
      </div>
      <input className={`ts-input mono an-directive-input${bad ? " invalid" : ""}`} value={value} spellCheck={false} autoCapitalize="off" autoComplete="off" aria-label={label} aria-invalid={bad || undefined} onChange={(e) => onChange(e.target.value)} />
    </div>
  );
}

function Footer({ onCancel, onOk, hint, textMode }: { onCancel: () => void; onOk: () => void; hint?: string; textMode?: { on: boolean; toggle: () => void } }) {
  return (
    <>
      {textMode && (
        <button className="ts-btn" onClick={textMode.toggle} title={textMode.on ? "Back to the fields" : "Edit the directive as plain SPICE text"}>
          {textMode.on ? "Edit with fields" : "Edit as text…"}
        </button>
      )}
      {hint && !textMode?.on && <span className="sch-hint">{hint}</span>}
      <span style={{ flex: 1 }} />
      <button className="ts-btn" onClick={onCancel}>
        Cancel
      </button>
      <button className="ts-btn primary" onClick={onOk}>
        OK
      </button>
    </>
  );
}

// ------------------------------------------------------------------ Configure Analysis

type Models = { [K in AnalysisKind]: Extract<Analysis, { kind: K }> };

const TABS: { kind: AnalysisKind; label: string; blurb: string }[] = [
  { kind: "tran", label: "Transient", blurb: "Simulates the full nonlinear circuit over time." },
  { kind: "ac", label: "AC Analysis", blurb: "Frequency response of the circuit linearised around its DC bias point. Only sources with an AC amplitude drive it." },
  { kind: "dc", label: "DC Sweep", blurb: "Solves the DC bias point repeatedly while stepping independent sources. Capacitors are open, inductors are shorts." },
  { kind: "noise", label: "Noise", blurb: "Noise density at an output across frequency, also referred back to an input source." },
  { kind: "tf", label: "DC Transfer", blurb: "Small-signal DC gain from a source to an output, with input and output resistance." },
  { kind: "op", label: "DC op pnt", blurb: "Solves the DC bias point once, with capacitors open and inductors shorted. It has no settings." },
  {
    kind: "fra",
    label: "FRA",
    blurb: "Frequency response analysis: a transient run in which each FRA device (@) injects sine stimuli and measures loop gain or impedance. Every setting is optional; the run ends when all analyzers finish.",
  },
];

const FLAG_LABELS: { flag: TranFlag; label: string; hint: string }[] = [
  { flag: "startup", label: "Ramp external supplies up from 0 V", hint: "startup" },
  { flag: "steady", label: "Stop once steady state is reached", hint: "steady" },
  { flag: "nodiscard", label: "Keep data from before steady state", hint: "nodiscard" },
  { flag: "step", label: "Step the load current source", hint: "step" },
  { flag: "uic", label: "Skip the initial operating point solve", hint: "uic" },
  { flag: "convreport", label: "Log a convergence report (slower)", hint: "convreport" },
];

interface AnalysisCtx {
  /** Commented-out analyses to seed the other tabs from. */
  seeds?: string[];
  sources: string[];
  nets: string[];
}

function initialModels(ctx: AnalysisCtx, parsed: Analysis | null): Models {
  const m = {
    tran: defaultAnalysis("tran", ctx),
    ac: defaultAnalysis("ac", ctx),
    dc: defaultAnalysis("dc", ctx),
    noise: defaultAnalysis("noise", ctx),
    tf: defaultAnalysis("tf", ctx),
    op: defaultAnalysis("op", ctx),
    fra: defaultAnalysis("fra", ctx),
  } as Models;
  // Tabs start from earlier analyses that were commented out (`;.ac ...`).
  for (const s of ctx.seeds ?? []) {
    const a = parseAnalysis(s);
    if (a) (m as Record<AnalysisKind, Analysis>)[a.kind] = a;
  }
  if (parsed) (m as Record<AnalysisKind, Analysis>)[parsed.kind] = parsed;
  return m;
}

/** Plain multi-line text editing of a directive ("Edit as text…"). */
function TextModeEditor({ value, onChange, label }: { value: string; onChange: (v: string) => void; label: string }) {
  return (
    <div className="an-textmode">
      <p className="an-blurb">Edit the directive as SPICE text. Continuation lines start with +.</p>
      <textarea className="ts-input mono an-textmode-area" aria-label={label} value={value} spellCheck={false} autoFocus rows={6} onChange={(e) => onChange(e.target.value)} />
    </div>
  );
}

function ConfigureAnalysisBody({ initial, ctx, close }: { initial: string; ctx: AnalysisCtx; close: (r: string | null) => void }) {
  const id = useId();
  const rootRef = useRef<HTMLDivElement>(null);
  const [state] = useState(() => {
    const parsed = parseAnalysis(initial);
    const trimmed = initial.trim();
    return {
      parsed,
      tab: parsed?.kind ?? analysisKindOf(trimmed) ?? ("tran" as AnalysisKind),
      text: parsed ? trimmed : trimmed || ".tran 1m",
      bad: !parsed && trimmed !== "",
    };
  });
  const [models, setModels] = useState<Models>(() => initialModels(ctx, state.parsed));
  const [tab, setTabState] = useState<AnalysisKind>(state.tab);
  const [text, setText] = useState(state.text);
  const [bad, setBad] = useState(state.bad);
  const [dcIdx, setDcIdx] = useState(0);
  const [showTstep] = useState(() => state.parsed?.kind === "tran" && !!state.parsed.tstep && state.parsed.tstep !== "0");
  const [textMode, setTextMode] = useState(false);

  const update = <K extends AnalysisKind>(a: Models[K]) => {
    setModels((m) => ({ ...m, [a.kind]: a }));
    setText(formatAnalysis(a));
    setBad(false);
  };
  const selectTab = (k: AnalysisKind) => {
    setTabState(k);
    setText(formatAnalysis(models[k]));
    setBad(false);
  };
  const editText = (v: string) => {
    setText(v);
    const p = parseAnalysis(v);
    if (!p) {
      setBad(true);
      return;
    }
    setBad(false);
    setModels((m) => ({ ...m, [p.kind]: p }));
    setTabState(p.kind);
    if (p.kind === "dc") setDcIdx((i) => Math.min(i, p.sweeps.length - 1));
  };
  useDigitShortcuts(rootRef, TABS.length, (i) => selectTab(TABS[i].kind));
  useInitialFocus(rootRef);

  const submit = () => {
    const t = text.trim();
    close(t ? t : null);
  };
  const toggleText = () => {
    if (textMode) editText(joinContinuations(text));
    setTextMode(!textMode);
  };
  const info = TABS.find((t) => t.kind === tab)!;

  return (
    <Dialog
      title="Configure analysis"
      onClose={() => close(null)}
      onSubmit={submit}
      width={680}
      footer={<Footer onCancel={() => close(null)} onOk={submit} hint={`${MOD}1–${TABS.length} switch tabs · Enter accepts`} textMode={{ on: textMode, toggle: toggleText }} />}
    >
      {textMode ? (
        <TextModeEditor label="Directive text" value={text} onChange={setText} />
      ) : (
      <div ref={rootRef} className="an-root">
        <Datalists id={id} sources={ctx.sources} nets={ctx.nets} />
        <div className="an-tabs" role="tablist" aria-label="Analysis type">
          {TABS.map((t, i) => (
            <button key={t.kind} type="button" role="tab" aria-selected={tab === t.kind} className={`an-tab${tab === t.kind ? " active" : ""}`} title={`${t.label} (${MOD}${i + 1})`} onClick={() => selectTab(t.kind)}>
              {t.label}
            </button>
          ))}
        </div>
        <div className="an-panel" role="tabpanel" aria-label={info.label}>
          <p className="an-blurb">{info.blurb}</p>
          {tab === "tran" && <TranPanel a={models.tran} set={update} showTstep={showTstep} />}
          {tab === "ac" && <FreqSweep a={models.ac} set={update} />}
          {tab === "dc" && <DcPanel a={models.dc} set={update} idx={dcIdx} setIdx={setDcIdx} srcList={`${id}-src`} ctx={ctx} />}
          {tab === "noise" && <NoisePanel a={models.noise} set={update} id={id} />}
          {tab === "tf" && <TfPanel a={models.tf} set={update} id={id} />}
          {tab === "op" && <OpPanel />}
          {tab === "fra" && <FraPanel a={models.fra} set={update} />}
        </div>
        <DirectiveLine label="Directive" value={text} bad={bad} onChange={editText} />
      </div>
      )}
    </Dialog>
  );
}

/** `a\n+ b` → `a b` (going back from text mode to the fields). */
function joinContinuations(t: string): string {
  return t
    .split("\n")
    .map((l, i) => (i === 0 ? l : /^\s*\+/.test(l) ? ` ${l.replace(/^\s*\+\s*/, "")}` : `\n${l}`))
    .join("")
    .trim();
}

function TranPanel({ a, set, showTstep }: { a: TranAnalysis; set: (a: TranAnalysis) => void; showTstep: boolean }) {
  return (
    <>
      <NumRow label="Stop time" hint="How long to simulate, in seconds." value={a.stop} onChange={(stop) => set({ ...a, stop })} />
      <NumRow label="Start saving data at" hint="Optional. The run still begins at 0; earlier data is dropped." value={a.start} required={false} placeholder="0" onChange={(start) => set({ ...a, start })} />
      <NumRow label="Maximum timestep" hint="Optional. Caps the internal step size." value={a.maxStep} required={false} placeholder="auto" onChange={(maxStep) => set({ ...a, maxStep })} />
      {showTstep && <NumRow label="Print step" hint="Optional legacy first argument; it has little effect." value={a.tstep} required={false} placeholder="0" onChange={(tstep) => set({ ...a, tstep })} />}
      <div className="an-checks">
        {FLAG_LABELS.map((f) => (
          <label key={f.flag} className="ts-check an-check">
            <input type="checkbox" checked={a.flags[f.flag]} onChange={(e) => set({ ...a, flags: { ...a.flags, [f.flag]: e.target.checked } })} />
            <span>{f.label}</span>
            <code>{f.hint}</code>
          </label>
        ))}
      </div>
      <StateRows tokens={a.extra} set={(extra) => set({ ...a, extra })} />
      {otherExtra(a.extra).length > 0 && (
        <p className="an-note">
          Also kept from the directive: <code>{otherExtra(a.extra).join(" ")}</code>
        </p>
      )}
    </>
  );
}

const STATE_KEYS = ["savestate", "loadstate", "savestatetime"];
const otherExtra = (extra: string[]) => extra.filter((t) => !STATE_KEYS.includes((t.split("=")[0] ?? "").toLowerCase()));

/** An optional file name for `savestate[=file]` / `loadstate[=file]`: a checkbox plus a name. */
function StateFileRow({ label, hint, value, onChange }: { label: string; hint: string; value: string | undefined; onChange: (v: string | undefined) => void }) {
  return (
    <Row label={label} hint={hint}>
      <span className="an-state">
        <input type="checkbox" aria-label={label} checked={value !== undefined} onChange={(e) => onChange(e.target.checked ? "" : undefined)} />
        <input
          className="ts-input mono"
          aria-label={`${label} file`}
          placeholder="<schematic>.state"
          value={value ?? ""}
          disabled={value === undefined}
          spellCheck={false}
          onChange={(e) => onChange(e.target.value.trim())}
        />
      </span>
    </Row>
  );
}

/** `.savestate`/`.loadstate` keywords on a .tran or .fra line. */
function StateRows({ tokens, set }: { tokens: string[]; set: (t: string[]) => void }) {
  const save = getOption(tokens, "savestate");
  return (
    <div className="an-staterows">
      <StateFileRow label="Save state" hint="Write the circuit state to a file when the run ends (or at the time below)." value={save} onChange={(v) => set(setOption(v === undefined ? setOption(tokens, "savestatetime", undefined) : tokens, "savestate", v))} />
      {save !== undefined && (
        <NumRow label="Save state at" hint="Optional time; otherwise the final state is saved." value={getOption(tokens, "savestatetime")} required={false} placeholder="end" onChange={(v) => set(setOption(tokens, "savestatetime", v.trim() ? v : undefined))} />
      )}
      <StateFileRow label="Load state" hint="Start from a saved state instead of solving the operating point." value={getOption(tokens, "loadstate")} onChange={(v) => set(setOption(tokens, "loadstate", v))} />
    </div>
  );
}

const FRA_TIMES: { key: string; spell: string; label: string; hint: string; placeholder: string }[] = [
  { key: "tstop", spell: "Tstop", label: "Stop time", hint: "Optional early end (for debugging); by default the run stops when every analyzer is done.", placeholder: "auto" },
  { key: "tstart", spell: "Tstart", label: "Start saving data at", hint: "Optional. Earlier waveform data isn't saved.", placeholder: "0" },
  { key: "dtmax", spell: "dTmax", label: "Maximum timestep", hint: "Optional. Caps the internal step size.", placeholder: "auto" },
  { key: "tstep", spell: "Tstep", label: "Print step", hint: "Optional initial step guess; it has little effect.", placeholder: "0" },
];

const FRA_FLAG_LABELS: { flag: string; label: string }[] = [
  { flag: "startup", label: "Ramp external supplies up from 0 V" },
  { flag: "uic", label: "Skip the initial operating point solve" },
  { flag: "convreport", label: "Log a convergence report (slower)" },
];

function FraPanel({ a, set }: { a: FraAnalysis; set: (a: FraAnalysis) => void }) {
  const tok = (tokens: string[]) => set({ ...a, tokens });
  return (
    <>
      {FRA_TIMES.map((f) => (
        <NumRow key={f.key} label={f.label} hint={f.hint} value={getOption(a.tokens, f.key)} required={false} placeholder={f.placeholder} onChange={(v) => tok(setOption(a.tokens, f.key, v.trim() ? v : undefined, f.spell))} />
      ))}
      <div className="an-checks">
        {FRA_FLAG_LABELS.map((f) => (
          <label key={f.flag} className="ts-check an-check">
            <input type="checkbox" checked={hasFlag(a.tokens, f.flag)} onChange={(e) => tok(setFlag(a.tokens, f.flag, e.target.checked))} />
            <span>{f.label}</span>
            <code>{f.flag}</code>
          </label>
        ))}
      </div>
      <StateRows tokens={a.tokens} set={tok} />
      <p className="an-note">The circuit needs at least one FRA device (@) for this analysis. Results open as a Bode plot.</p>
    </>
  );
}

const ORDINALS = ["1st source", "2nd source", "3rd source"];

function DcPanel({ a, set, idx, setIdx, srcList, ctx }: { a: DcAnalysis; set: (a: DcAnalysis) => void; idx: number; setIdx: (i: number) => void; srcList: string; ctx: AnalysisCtx }) {
  const s = a.sweeps[idx];
  const setSweep = (n: DcSweep) => set({ ...a, sweeps: a.sweeps.map((x, i) => (i === idx ? n : x)) });
  const add = () => {
    const used = new Set(a.sweeps.map((x) => x.source.toLowerCase()));
    const source = ctx.sources.find((x) => !used.has(x.toLowerCase())) ?? `V${a.sweeps.length + 1}`;
    set({ ...a, sweeps: [...a.sweeps, { source, sweep: "lin", start: "0", stop: "1", incr: "0.005" }] });
  };
  return (
    <>
      <div className="ts-segmented an-subtabs" role="tablist" aria-label="Nested sweeps">
        {ORDINALS.map((o, i) => (
          <button key={o} type="button" role="tab" aria-selected={idx === i} className={`${idx === i ? "active" : ""}${i >= a.sweeps.length ? " unused" : ""}`} onClick={() => setIdx(i)}>
            {o}
          </button>
        ))}
      </div>
      {!s ? (
        <div className="an-empty">
          <p>Not used. An outer sweep steps once for every full pass of the sweeps before it.</p>
          {idx === a.sweeps.length ? (
            <button type="button" className="ts-btn" onClick={add}>
              Add {ORDINALS[idx]}
            </button>
          ) : (
            <p className="an-hint">Add the {ORDINALS[a.sweeps.length]} first.</p>
          )}
        </div>
      ) : (
        <>
          <Row label="Source to sweep" hint={idx === 0 ? "Independent V or I source. This is the innermost (fastest) sweep." : "Stepped once per pass of the inner sweeps."}>
            <TextInput value={s.source} list={srcList} bad={nameBad(s.source)} onChange={(source) => setSweep({ ...s, source })} />
          </Row>
          <SweepTypePicker label="Sweep type" value={s.sweep} onChange={(sweep) => setSweep({ ...s, sweep, list: s.list ?? (sweep === "list" ? [s.start, s.stop].filter(Boolean) : undefined), start: s.start || "0", stop: s.stop || "1", incr: s.incr || "0.001" })} />
          {s.sweep === "list" ? (
            <ListRow label="Values" hint="Each value to solve at, separated by spaces." list={s.list ?? []} onChange={(list) => setSweep({ ...s, list })} />
          ) : (
            <>
              <NumRow label="Start value" value={s.start} onChange={(start) => setSweep({ ...s, start })} />
              <NumRow label="Stop value" value={s.stop} onChange={(stop) => setSweep({ ...s, stop })} />
              <NumRow label={s.sweep === "lin" ? "Increment" : pointsLabel(s.sweep)} hint={s.sweep === "lin" ? "Step size; negative to sweep downwards." : undefined} value={s.incr} onChange={(incr) => setSweep({ ...s, incr })} />
            </>
          )}
          <Preview p={sweepValues(s.sweep, s.start, s.stop, s.incr, s.list)} />
          {idx > 0 && (
            <div>
              <button
                type="button"
                className="ts-btn danger"
                onClick={() => {
                  set({ ...a, sweeps: a.sweeps.slice(0, idx) });
                  setIdx(idx - 1);
                }}
              >
                Remove {idx === a.sweeps.length - 1 ? "this sweep" : "this and later sweeps"}
              </button>
            </div>
          )}
        </>
      )}
    </>
  );
}

function NoisePanel({ a, set, id }: { a: NoiseAnalysis; set: (a: NoiseAnalysis) => void; id: string }) {
  return (
    <>
      <Row label="Output" hint="V(node) or V(node,ref) for a differential output.">
        <TextInput value={a.output} list={`${id}-out`} bad={outputBad(a.output, false)} onChange={(output) => set({ ...a, output })} />
      </Row>
      <Row label="Input source" hint="Noise is also reported referred to this source.">
        <TextInput value={a.input} list={`${id}-src`} bad={nameBad(a.input)} onChange={(input) => set({ ...a, input })} />
      </Row>
      <FreqSweep a={a} set={set} />
    </>
  );
}

function TfPanel({ a, set, id }: { a: TfAnalysis; set: (a: TfAnalysis) => void; id: string }) {
  return (
    <>
      <Row label="Output" hint="V(node), V(node,ref), or I(Vsource) for a branch current.">
        <TextInput value={a.output} list={`${id}-out`} bad={outputBad(a.output, true)} onChange={(output) => set({ ...a, output })} />
      </Row>
      <Row label="Source" hint="The independent source the gain is measured from.">
        <TextInput value={a.source} list={`${id}-src`} bad={nameBad(a.source)} onChange={(source) => set({ ...a, source })} />
      </Row>
    </>
  );
}

function OpPanel() {
  return <p className="an-note">Results open in a table after the run, and node values show when hovering over the schematic.</p>;
}

/**
 * Edit an analysis directive with per-analysis fields. Resolves to the new
 * directive text, or null on cancel.
 */
export function configureAnalysisDialog(initial: string, ctx: { sources: string[]; nets: string[]; seeds?: string[] }): Promise<string | null> {
  return openModal<string | null>((close) => <ConfigureAnalysisBody initial={initial} ctx={ctx} close={close} />);
}

// ------------------------------------------------------------------ .step

const TARGETS: { target: StepTarget; label: string }[] = [
  { target: "param", label: "Parameter" },
  { target: "source", label: "Source" },
  { target: "temp", label: "Temperature" },
  { target: "model", label: "Model parameter" },
];

const MODEL_TYPES = ["NPN", "PNP", "NMOS", "PMOS", "D", "NJF", "PJF", "VDMOS", "SW", "CSW", "R", "C", "L"];

interface StepCtx {
  sources: string[];
  params: string[];
}

function StepBody({ initial, ctx, close }: { initial: string | null; ctx: StepCtx; close: (r: string | null) => void }) {
  const id = useId();
  const rootRef = useRef<HTMLDivElement>(null);
  useInitialFocus(rootRef);
  const [init] = useState(() => {
    const raw = (initial ?? "").trim();
    const parsed = raw ? parseStep(raw) : null;
    const s = parsed ?? defaultStep(ctx);
    return { s, text: raw || formatStep(s), bad: !!raw && !parsed };
  });
  const [s, setS] = useState<StepCommand>(init.s);
  const [text, setText] = useState(init.text);
  const [bad, setBad] = useState(init.bad);
  // remember names per target so switching back and forth doesn't lose them
  const [names, setNames] = useState<Partial<Record<StepTarget, string>>>({ [init.s.target]: init.s.name });

  const update = (n: StepCommand) => {
    setS(n);
    setText(formatStep(n));
    setBad(false);
  };
  const editText = (v: string) => {
    setText(v);
    const p = parseStep(v);
    setBad(!p);
    if (p) setS(p);
  };
  const setTarget = (target: StepTarget) => {
    const saved = { ...names, [s.target]: s.name };
    setNames(saved);
    const fallback = target === "param" ? (ctx.params[0] ?? "X") : target === "source" ? (ctx.sources[0] ?? "V1") : target === "model" ? "2N2222" : "";
    const n: StepCommand = { ...s, target, name: saved[target] ?? fallback };
    if (target === "model") {
      n.modelType = s.modelType || "NPN";
      n.modelParam = s.modelParam || "BF";
    }
    // a typical temperature range is a better starting point than the old values
    if (target === "temp" && s.target !== "temp" && s.sweep === "lin") Object.assign(n, { start: "-40", stop: "85", incr: "25" });
    update(n);
  };
  const submit = () => {
    const t = text.trim();
    close(t ? t : null);
  };
  const preview = stepValues(s);
  const unit = s.target === "temp" ? "°C" : "";
  const [textMode, setTextMode] = useState(false);
  const toggleText = () => {
    if (textMode) editText(joinContinuations(text));
    setTextMode(!textMode);
  };

  return (
    <Dialog
      title="Parameter sweep (.step)"
      onClose={() => close(null)}
      onSubmit={submit}
      width={620}
      footer={<Footer onCancel={() => close(null)} onOk={submit} hint="Enter accepts" textMode={{ on: textMode, toggle: toggleText }} />}
    >
      {textMode ? (
        <TextModeEditor label=".step text" value={text} onChange={setText} />
      ) : (
      <div ref={rootRef} className="an-root">
        <Datalists id={id} sources={ctx.sources} params={ctx.params} />
        <p className="an-blurb">Re-runs the analysis for each value and overlays the results. Up to three .step lines can be nested.</p>
        <div className="an-row">
          <span className="an-label">What to sweep</span>
          <div className="ts-segmented an-seg" role="radiogroup" aria-label="What to sweep">
            {TARGETS.map((t) => (
              <button key={t.target} type="button" role="radio" aria-checked={s.target === t.target} className={s.target === t.target ? "active" : ""} onClick={() => setTarget(t.target)}>
                {t.label}
              </button>
            ))}
          </div>
        </div>
        {s.target === "param" && (
          <Row label="Parameter name" hint="A .param defined in the schematic; use it in values as {name}.">
            <TextInput value={s.name} list={`${id}-par`} bad={nameBad(s.name)} onChange={(name) => update({ ...s, name })} />
          </Row>
        )}
        {s.target === "source" && (
          <Row label="Source name" hint="An independent voltage or current source; its DC value is stepped.">
            <TextInput value={s.name} list={`${id}-src`} bad={nameBad(s.name)} onChange={(name) => update({ ...s, name })} />
          </Row>
        )}
        {s.target === "model" && (
          <>
            <Row label="Model type" hint="The kind of model, as on its .model line.">
              <TextInput value={s.modelType ?? ""} list={`${id}-mt`} bad={nameBad(s.modelType ?? "")} onChange={(modelType) => update({ ...s, modelType })} />
            </Row>
            <datalist id={`${id}-mt`}>
              {MODEL_TYPES.map((m) => (
                <option key={m} value={m} />
              ))}
            </datalist>
            <Row label="Model name" hint="The name given on the .model line.">
              <TextInput value={s.name} bad={nameBad(s.name)} onChange={(name) => update({ ...s, name })} />
            </Row>
            <Row label="Model parameter" hint="For example BF, VAF, IS or VTO.">
              <TextInput value={s.modelParam ?? ""} bad={nameBad(s.modelParam ?? "")} onChange={(modelParam) => update({ ...s, modelParam })} />
            </Row>
          </>
        )}
        {s.target === "temp" && <p className="an-note">Steps the circuit temperature, in °C.</p>}
        <SweepTypePicker
          label="Sweep type"
          value={s.sweep}
          onChange={(sweep) => update({ ...s, sweep, list: s.list ?? (sweep === "list" ? [s.start, s.stop].filter(Boolean) : undefined), start: s.start || "1", stop: s.stop || "10", incr: s.incr || "1" })}
        />
        {s.sweep === "list" ? (
          <ListRow label="Values" hint="Plain numbers separated by spaces." list={s.list ?? []} onChange={(list) => update({ ...s, list })} />
        ) : (
          <>
            <NumRow label="Start value" value={s.start} onChange={(start) => update({ ...s, start })} />
            <NumRow label="Stop value" value={s.stop} onChange={(stop) => update({ ...s, stop })} />
            <NumRow label={s.sweep === "lin" ? "Increment" : pointsLabel(s.sweep)} hint={s.sweep === "lin" ? "Step size. Runs always go from the lowest value up." : undefined} value={s.incr} onChange={(incr) => update({ ...s, incr })} />
          </>
        )}
        <Preview p={preview} unit={unit} />
        <DirectiveLine label=".step line" value={text} bad={bad} onChange={editText} />
      </div>
      )}
    </Dialog>
  );
}

/**
 * Edit (or create, when `initial` is null) a `.step` line. Resolves to the new
 * line, or null on cancel.
 */
export function stepDialog(initial: string | null, ctx: { sources: string[]; params: string[] }): Promise<string | null> {
  return openModal<string | null>((close) => <StepBody initial={initial} ctx={ctx} close={close} />);
}

// ------------------------------------------------------------------ choose analysis / no analysis

export interface AnalysisChoice {
  /** Index into the offered lines. */
  index: number;
  /** Also comment out the other analyses in the document ("Make active"). */
  makeActive: boolean;
}

const KIND_LABEL: Record<AnalysisKind, string> = {
  tran: "Transient",
  ac: "AC sweep",
  dc: "DC sweep",
  noise: "Noise",
  tf: "DC transfer function",
  op: "DC operating point",
  fra: "Frequency response analysis",
};

function ChooseAnalysisBody({ lines, initial, close }: { lines: string[]; initial: number; close: (r: AnalysisChoice | null) => void }) {
  const [sel, setSel] = useState(Math.max(0, Math.min(lines.length - 1, initial)));
  const [makeActive, setMakeActive] = useState(false);
  const ok = () => close({ index: sel, makeActive });
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "ArrowDown" || e.key === "ArrowUp") {
        e.preventDefault();
        setSel((i) => Math.max(0, Math.min(lines.length - 1, i + (e.key === "ArrowDown" ? 1 : -1))));
      }
    };
    window.addEventListener("keydown", onKey, true);
    return () => window.removeEventListener("keydown", onKey, true);
  }, [lines.length]);
  return (
    <Dialog title="Choose the analysis to run" onClose={() => close(null)} onSubmit={ok} width={520} footer={<Footer onCancel={() => close(null)} onOk={ok} hint="↑↓ choose · Enter runs" />}>
      <div className="an-root an-choose">
        <p className="an-blurb">This circuit has {lines.length} analysis directives. A run performs one of them; the others are left as they are.</p>
        <div className="an-choose-list" role="listbox" aria-label="Analyses">
          {lines.map((l, i) => {
            const kind = analysisKindOf(l);
            return (
              <button
                key={i}
                type="button"
                role="option"
                aria-selected={sel === i}
                className={`an-choose-item${sel === i ? " active" : ""}`}
                onClick={() => setSel(i)}
                onDoubleClick={() => close({ index: i, makeActive })}
              >
                <span className="an-choose-kind">{kind ? KIND_LABEL[kind] : "Analysis"}</span>
                <code>{l}</code>
              </button>
            );
          })}
        </div>
        <label className="ts-check an-check">
          <input type="checkbox" checked={makeActive} onChange={(e) => setMakeActive(e.target.checked)} />
          <span>Make it the only active analysis (comment out the others with ;)</span>
        </label>
      </div>
    </Dialog>
  );
}

/**
 * "Choose the analysis to run" for a circuit with several analysis
 * directives. `initial` preselects the one chosen last time.
 */
export function chooseAnalysisDialog(lines: string[], initial = 0): Promise<AnalysisChoice | null> {
  return openModal<AnalysisChoice | null>((close) => <ChooseAnalysisBody lines={lines} initial={initial} close={close} />);
}

/** A netlist without an analysis: offer to add one. Resolves to true to configure one. */
export function noAnalysisDialog(name: string): Promise<boolean> {
  return openModal<boolean>((close) => (
    <Dialog
      title="No analysis to run"
      onClose={() => close(false)}
      onSubmit={() => close(true)}
      width={460}
      footer={
        <>
          <span style={{ flex: 1 }} />
          <button className="ts-btn" onClick={() => close(false)}>
            Cancel
          </button>
          <button className="ts-btn primary" onClick={() => close(true)}>
            Add an analysis…
          </button>
        </>
      }
    >
      <p className="an-blurb">
        <b>{name}</b> has no analysis directive (<code>.tran</code>, <code>.ac</code>, <code>.dc</code>, <code>.op</code>, <code>.noise</code> or <code>.tf</code>). Add one with Configure
        Analysis; it is inserted before <code>.end</code> and the run starts.
      </p>
    </Dialog>
  ));
}
