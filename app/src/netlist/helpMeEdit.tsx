/**
 * "Help me Edit" composers for directives that have no dialog elsewhere:
 * `.meas`, `.include`/`.lib` (with Browse) and `.param`/`.ic`/`.options`
 * and friends. Each resolves to the directive text (or null on cancel) and
 * shows the line it will write as you type. The analysis and `.step`
 * composers are the schematic's (AnalysisDialog.tsx), reused on the text.
 */
import { FolderOpen } from "lucide-react";
import { useState, type JSX, type ReactNode } from "react";
import { basename, bridge, dirname } from "../bridge";
import { Dialog, openModal } from "../ui/modal";
import "../symbol/symbolEditor.css";

function Preview({ text }: { text: string }): JSX.Element {
  return (
    <div className="ts-field">
      <span>Directive</span>
      <code className="hme-preview" data-testid="hme-preview">
        {text}
      </code>
    </div>
  );
}

function Footer({ ok, cancel, okEnabled = true }: { ok: () => void; cancel: () => void; okEnabled?: boolean }): ReactNode {
  return (
    <>
      <button className="ts-btn" onClick={cancel}>
        Cancel
      </button>
      <button className="ts-btn primary" disabled={!okEnabled} onClick={ok}>
        OK
      </button>
    </>
  );
}

// ---------------------------------------------------------------- .meas

export const MEAS_KINDS = ["FIND", "AVG", "RMS", "MAX", "MIN", "PP", "INTEG", "DERIV", "TRIG/TARG", "PARAM"] as const;
export type MeasKind = (typeof MEAS_KINDS)[number];

export interface MeasSpec {
  analysis: "" | "TRAN" | "AC" | "DC" | "OP" | "NOISE" | "TF";
  name: string;
  kind: MeasKind;
  expr: string;
  /** FIND … AT x, or WHEN cond. */
  at: string;
  when: string;
  from: string;
  to: string;
  trig: string;
  targ: string;
}

export function formatMeas(m: MeasSpec): string {
  const parts = [".meas"];
  if (m.analysis) parts.push(m.analysis);
  parts.push(m.name || "result");
  const range = () => {
    if (m.from.trim()) parts.push(`FROM=${m.from.trim()}`);
    if (m.to.trim()) parts.push(`TO=${m.to.trim()}`);
  };
  switch (m.kind) {
    case "FIND":
      parts.push("FIND", m.expr || "V(out)");
      if (m.when.trim()) parts.push("WHEN", m.when.trim());
      else if (m.at.trim()) parts.push(`AT=${m.at.trim()}`);
      break;
    case "DERIV":
      parts.push("DERIV", m.expr || "V(out)");
      if (m.when.trim()) parts.push("WHEN", m.when.trim());
      else parts.push(`AT=${m.at.trim() || "0"}`);
      break;
    case "PARAM":
      parts.push("PARAM", m.expr || "0");
      break;
    case "TRIG/TARG":
      parts.push("TRIG", m.trig.trim() || "V(in)=0.5 RISE=1", "TARG", m.targ.trim() || "V(out)=0.5 RISE=1");
      break;
    default:
      parts.push(m.kind, m.expr || "V(out)");
      range();
  }
  return parts.join(" ");
}

/** Read back a `.meas` line we can represent (others open with the defaults and the line kept as the expression). */
export function parseMeas(line: string): MeasSpec {
  const m: MeasSpec = { analysis: "TRAN", name: "result", kind: "MAX", expr: "V(out)", at: "", when: "", from: "", to: "", trig: "", targ: "" };
  const toks = line.trim().split(/\s+/);
  if (!/^\.meas(ure)?$/i.test(toks[0] ?? "")) return m;
  let i = 1;
  const an = (toks[i] ?? "").toUpperCase();
  if (["TRAN", "AC", "DC", "OP", "NOISE", "TF"].includes(an)) {
    m.analysis = an as MeasSpec["analysis"];
    i++;
  } else m.analysis = "";
  m.name = toks[i++] ?? "result";
  const rest = toks.slice(i).join(" ");
  const kw = (toks[i] ?? "").toUpperCase();
  if (kw === "TRIG") {
    m.kind = "TRIG/TARG";
    const t = /^TRIG\s+(.*?)\s+TARG\s+(.*)$/i.exec(rest);
    m.trig = t?.[1] ?? "";
    m.targ = t?.[2] ?? "";
    return m;
  }
  if ((MEAS_KINDS as readonly string[]).includes(kw)) {
    m.kind = kw as MeasKind;
    const body = rest.slice(kw.length).trim();
    const when = /\bWHEN\s+(.*)$/i.exec(body);
    const at = /\bAT\s*=\s*(\S+)/i.exec(body);
    const from = /\bFROM\s*=\s*(\S+)/i.exec(body);
    const to = /\bTO\s*=\s*(\S+)/i.exec(body);
    m.when = when?.[1] ?? "";
    m.at = at?.[1] ?? "";
    m.from = from?.[1] ?? "";
    m.to = to?.[1] ?? "";
    m.expr = body
      .replace(/\bWHEN\s+.*$/i, "")
      .replace(/\b(AT|FROM|TO)\s*=\s*\S+/gi, "")
      .trim();
  }
  return m;
}

/**
 * Whether the composer can show `line` without losing anything: parsing and
 * re-writing it gives the same statement (spacing, case and `.measure`
 * aside). Lines it can't represent are left alone and a new one is added.
 */
export function measRoundTrips(line: string): boolean {
  const norm = (t: string) =>
    t
      .trim()
      .replace(/^\.measure\b/i, ".meas")
      .replace(/\s*=\s*/g, "=")
      .replace(/\s+/g, " ")
      .toLowerCase();
  return norm(formatMeas(parseMeas(line))) === norm(line);
}

function MeasBody({ initial, close }: { initial: string | null; close: (v: string | null) => void }): JSX.Element {
  const [m, setM] = useState<MeasSpec>(() => parseMeas(initial ?? ".meas TRAN result MAX V(out)"));
  const set = (patch: Partial<MeasSpec>) => setM({ ...m, ...patch });
  const line = formatMeas(m);
  const field = (label: string, key: keyof MeasSpec, placeholder = "") => (
    <label className="ts-field">
      <span>{label}</span>
      <input className="ts-input mono" value={m[key]} placeholder={placeholder} onChange={(e) => set({ [key]: e.target.value } as Partial<MeasSpec>)} />
    </label>
  );
  return (
    <Dialog title=".meas Statement" onClose={() => close(null)} onSubmit={() => close(line)} width={560} footer={<Footer ok={() => close(line)} cancel={() => close(null)} />}>
      <div className="ts-row" style={{ gap: 12 }}>
        <label className="ts-field" style={{ flex: 1 }}>
          <span>Analysis</span>
          <select className="ts-input" value={m.analysis} onChange={(e) => set({ analysis: e.target.value as MeasSpec["analysis"] })}>
            {["", "TRAN", "AC", "DC", "OP", "NOISE", "TF"].map((a) => (
              <option key={a} value={a}>
                {a || "(any)"}
              </option>
            ))}
          </select>
        </label>
        <label className="ts-field" style={{ flex: 1 }}>
          <span>Result name</span>
          <input className="ts-input mono" value={m.name} onChange={(e) => set({ name: e.target.value.replace(/\s+/g, "_") })} />
        </label>
        <label className="ts-field" style={{ flex: 1 }}>
          <span>Measurement</span>
          <select className="ts-input" value={m.kind} onChange={(e) => set({ kind: e.target.value as MeasKind })}>
            {MEAS_KINDS.map((k) => (
              <option key={k}>{k}</option>
            ))}
          </select>
        </label>
      </div>
      {m.kind === "TRIG/TARG" ? (
        <>
          {field("Trigger (start)", "trig", "V(in)=0.5 RISE=1")}
          {field("Target (end)", "targ", "V(out)=0.5 RISE=1")}
        </>
      ) : (
        <>
          {field(m.kind === "PARAM" ? "Expression of other results" : "Expression", "expr", "V(out)")}
          {(m.kind === "FIND" || m.kind === "DERIV") && (
            <div className="ts-row" style={{ gap: 12 }}>
              {field("At (x value)", "at", "1m")}
              {field("Or when (condition)", "when", "V(out)=1")}
            </div>
          )}
          {m.kind !== "FIND" && m.kind !== "DERIV" && m.kind !== "PARAM" && (
            <div className="ts-row" style={{ gap: 12 }}>
              {field("From", "from", "start")}
              {field("To", "to", "end")}
            </div>
          )}
        </>
      )}
      <Preview text={line} />
    </Dialog>
  );
}

export function measDialog(initial: string | null): Promise<string | null> {
  return openModal<string | null>((close) => <MeasBody initial={initial} close={close} />);
}

// ---------------------------------------------------------------- .include / .lib

export function formatInclude(kind: "include" | "lib", file: string, section: string): string {
  const f = /\s/.test(file) ? `"${file}"` : file;
  return kind === "lib" ? `.lib ${f}${section.trim() ? ` ${section.trim()}` : ""}` : `.include ${f}`;
}

function IncludeBody({ initial, docPath, close }: { initial: string | null; docPath: string | null; close: (v: string | null) => void }): JSX.Element {
  const m = /^\.(inc|include|lib)\s+("[^"]*"|\S+)(?:\s+(\S+))?/i.exec(initial ?? "");
  const [kind, setKind] = useState<"include" | "lib">(m?.[1]?.toLowerCase() === "lib" ? "lib" : "include");
  const [file, setFile] = useState(m?.[2]?.replace(/^"|"$/g, "") ?? "");
  const [section, setSection] = useState(m?.[3] ?? "");
  const line = formatInclude(kind, file || "models.lib", section);
  const browse = async () => {
    const r = await bridge.openDialog({
      title: "Choose a model file",
      defaultPath: docPath ? dirname(docPath) : undefined,
      filters: [
        { name: "Model libraries", extensions: ["lib", "sub", "mod", "inc", "txt", "cir"] },
        { name: "All files", extensions: ["*"] },
      ],
    });
    const p = r?.[0];
    if (!p) return;
    // Files next to the netlist are written by name, like LTspice.
    setFile(docPath && dirname(p) === dirname(docPath) ? basename(p) : p);
  };
  return (
    <Dialog title=".include / .lib Statement" onClose={() => close(null)} onSubmit={() => close(line)} width={560} footer={<Footer ok={() => close(line)} cancel={() => close(null)} okEnabled={!!file.trim()} />}>
      <div className="ts-segmented">
        <button className={kind === "include" ? "active" : ""} onClick={() => setKind("include")}>
          .include (whole file)
        </button>
        <button className={kind === "lib" ? "active" : ""} onClick={() => setKind("lib")}>
          .lib (library, optional section)
        </button>
      </div>
      <label className="ts-field">
        <span>File</span>
        <div className="ts-row">
          <input className="ts-input mono" value={file} placeholder="models.lib" onChange={(e) => setFile(e.target.value)} />
          <button className="ts-btn" onClick={() => void browse()}>
            <FolderOpen size={14} /> Browse…
          </button>
        </div>
      </label>
      {kind === "lib" && (
        <label className="ts-field">
          <span>Section (optional)</span>
          <input className="ts-input mono" value={section} placeholder="tt" onChange={(e) => setSection(e.target.value)} />
        </label>
      )}
      <p className="ts-hint">A relative file is looked up next to this netlist, then on the library search paths.</p>
      <Preview text={line} />
    </Dialog>
  );
}

export function includeDialog(initial: string | null, docPath: string | null): Promise<string | null> {
  return openModal<string | null>((close) => <IncludeBody initial={initial} docPath={docPath} close={close} />);
}

// ---------------------------------------------------------------- .param / .ic / ...

export const STATEMENTS: { dir: string; hint: string; example: string }[] = [
  { dir: ".param", hint: "Parameters usable in {braces} anywhere in the netlist.", example: "R=1k C=1u" },
  { dir: ".ic", hint: "Initial node voltages (and inductor currents) for the transient analysis.", example: "V(out)=0 I(L1)=0" },
  { dir: ".nodeset", hint: "Starting guesses for the DC operating point.", example: "V(out)=2.5" },
  { dir: ".options", hint: "Simulator options.", example: "reltol=1e-4 plotwinsize=0" },
  { dir: ".temp", hint: "Circuit temperatures (°C), one run each.", example: "27 85" },
  { dir: ".func", hint: "A user-defined function.", example: "sq(x) {x*x}" },
  { dir: ".global", hint: "Nodes shared by every subcircuit.", example: "vdd vss" },
  { dir: ".save", hint: "Only save these traces.", example: "V(out) I(R1)" },
];

/** Spellings that mean the same statement (`.params`, `.option`). */
const STATEMENT_ALIASES: Record<string, string> = { ".params": ".param", ".option": ".options" };

/** Split an existing statement into one of `STATEMENTS` and its contents (null if it is none of them). */
export function parseStatement(initial: string): { dir: string; body: string } | null {
  const m = /^(\.\w+)\s*(.*)$/s.exec(initial.trim());
  if (!m) return null;
  const d = m[1].toLowerCase();
  const dir = STATEMENT_ALIASES[d] ?? d;
  return STATEMENTS.some((s) => s.dir === dir) ? { dir, body: m[2].trim() } : null;
}

/** The statement line: nothing to write until there are contents (the example is only a placeholder). */
export function formatStatement(dir: string, body: string): string | null {
  const b = body.trim();
  return b ? `${dir} ${b}` : null;
}

function StatementBody({ initial, close }: { initial: string | null; close: (v: string | null) => void }): JSX.Element {
  const known = initial ? parseStatement(initial) : null;
  const [dir, setDir] = useState(known?.dir ?? ".param");
  const [body, setBody] = useState(known?.body ?? "");
  const spec = STATEMENTS.find((s) => s.dir === dir)!;
  const line = formatStatement(dir, body);
  const ok = () => line && close(line);
  return (
    <Dialog title=".param / .ic / .options Statement" onClose={() => close(null)} onSubmit={ok} width={560} footer={<Footer ok={ok} cancel={() => close(null)} okEnabled={!!line} />}>
      <label className="ts-field">
        <span>Statement</span>
        <select className="ts-input" value={dir} onChange={(e) => setDir(e.target.value)}>
          {STATEMENTS.map((s) => (
            <option key={s.dir}>{s.dir}</option>
          ))}
        </select>
      </label>
      <p className="ts-hint">{spec.hint}</p>
      <label className="ts-field">
        <span>Contents</span>
        <input className="ts-input mono" value={body} placeholder={spec.example} onChange={(e) => setBody(e.target.value)} />
      </label>
      <Preview text={line ?? `${dir} ${spec.example}`} />
    </Dialog>
  );
}

export function statementDialog(initial: string | null): Promise<string | null> {
  return openModal<string | null>((close) => <StatementBody initial={initial} close={close} />);
}
