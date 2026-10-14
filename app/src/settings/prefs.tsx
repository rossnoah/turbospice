/**
 * Building blocks for Settings panes, Office style: sections with a small
 * uppercase heading, and rows of a label column and a control column. Every
 * control starts at the same x; a changed setting gets an accent bar and a
 * reset button at the end of its label. No description paragraphs: a short
 * tooltip on the label at most.
 *
 *   const m = modOf(s, DEFAULT_SETTINGS, updateSettings);
 *   <PrefGroup title="Appearance">
 *     <PrefRow label="Theme" mod={m("theme", "Light")}><PrefSelect … /></PrefRow>
 *     <PrefChecks label="Show" items={[{ label: "Status bar", checked, onChange, mod: m("showStatusBar") }]} />
 *   </PrefGroup>
 *
 * The same rows serve the Settings dialog's search and Changed view: inside a
 * `PrefFilterContext`, a row renders only when it matches the search words
 * (or, for the Changed view, when it differs from its default).
 */
import { ChevronDown, RotateCcw } from "lucide-react";
import { createContext, useContext, type JSX, type ReactNode } from "react";
import "./prefs.css";

/** A setting's changed state, for the accent bar, the reset button and the Changed view. */
export interface PrefMod {
  changed: boolean;
  reset: () => void;
  /** The default as text, shown in the Changed view. */
  def?: string;
}

/** Rows filtered across panes: by search words, or to changed settings only. */
export interface PrefFilter {
  /** Lower-case search words; a row shows when its text contains all of them. */
  words: string[];
  changedOnly: boolean;
  /** Title of the pane being filtered (part of each row's searchable text and its heading). */
  pane: string;
}

export const PrefFilterContext = createContext<PrefFilter | null>(null);
const GroupTitle = createContext("");

export function usePrefFilter(): PrefFilter | null {
  return useContext(PrefFilterContext);
}

/** Whether a row with this text and changed state shows under `f` (always, without a filter). */
export function rowMatches(f: PrefFilter | null, group: string, text: (string | undefined)[], changed?: boolean): boolean {
  if (!f) return true;
  if (f.changedOnly) return !!changed;
  const hay = [f.pane, group, ...text].join(" ").toLowerCase();
  return f.words.every((w) => hay.includes(w));
}

/** Whether a row with this text and changed state shows under the current filter. */
export function useRowShown(text: (string | undefined)[], mod?: PrefMod): boolean {
  return rowMatches(useContext(PrefFilterContext), useContext(GroupTitle), text, mod?.changed);
}

const escapeRe = (s: string) => s.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");

/** `text` with the search words marked. */
export function Hl({ text }: { text: string }): JSX.Element {
  const f = useContext(PrefFilterContext);
  if (!f || f.changedOnly || !f.words.length || !text) return <>{text}</>;
  const parts = text.split(new RegExp(`(${f.words.map(escapeRe).join("|")})`, "gi"));
  return <>{parts.map((p, i) => (i % 2 ? <mark key={i}>{p}</mark> : p))}</>;
}

const same = (a: unknown, b: unknown) => JSON.stringify(a) === JSON.stringify(b);

/**
 * Changed state of settings in a store: `m(key)` or `m([keys])` compares
 * against `defaults` and resets through `apply`.
 */
export function modOf<T extends object>(cur: T, defaults: T, apply: (patch: Partial<T>) => void) {
  return (keys: keyof T | (keyof T)[], def?: string): PrefMod => {
    const ks = Array.isArray(keys) ? keys : [keys];
    return {
      changed: ks.some((k) => !same(cur[k], defaults[k])),
      reset: () => apply(Object.fromEntries(ks.map((k) => [k, structuredClone(defaults[k])])) as Partial<T>),
      def,
    };
  };
}

/** The label of `value` among select options (for a default's text). */
export function optionLabel<T extends string | number>(options: PrefOption<T>[], value: T): string {
  return options.find((o) => o.value === value)?.label ?? String(value);
}

export function PrefGroup({ title, tip, children, className }: { title?: string; tip?: string; children: ReactNode; className?: string }): JSX.Element {
  const f = useContext(PrefFilterContext);
  return (
    <section className={className ? `pf-group ${className}` : "pf-group"}>
      {title && (
        <h4 className="pf-head" title={tip}>
          {f && <span className="pf-crumb">{f.pane} ›</span>}
          {title}
        </h4>
      )}
      <GroupTitle.Provider value={title ?? ""}>{children}</GroupTitle.Provider>
    </section>
  );
}

function ResetButton({ mod, label }: { mod: PrefMod; label: string }): JSX.Element {
  return (
    <button type="button" className="pf-reset" title={mod.def !== undefined ? `Reset to default (${mod.def})` : "Reset to default"} aria-label={`Reset ${label || "setting"}`} onClick={mod.reset}>
      <RotateCcw size={12} />
    </button>
  );
}

/** A row's markup, once it has decided to show. */
function RowView({ label, tip, mod, stack, testId, className, children }: { label: string; tip?: string; mod?: PrefMod; stack?: boolean; testId?: string; className?: string; children: ReactNode }): JSX.Element {
  const f = useContext(PrefFilterContext);
  const cls = ["pf-row", mod?.changed && "mod", className].filter(Boolean).join(" ");
  return (
    <div className={cls} data-testid={testId}>
      <span className="pf-label" title={tip}>
        <span className="pf-label-text">
          <Hl text={label} />
        </span>
        {mod?.changed && <ResetButton mod={mod} label={label} />}
      </span>
      <span className={stack ? "pf-ctl stack" : "pf-ctl"}>
        {children}
        {f?.changedOnly && mod?.def !== undefined && <span className="pf-default">Default: {mod.def}</span>}
      </span>
    </div>
  );
}

/**
 * A label and its control(s). `stack` lays several controls out top to bottom;
 * `keywords` are extra search words (old names, LTspice wording).
 */
export function PrefRow({
  label,
  tip,
  children,
  mod,
  keywords,
  stack,
  testId,
  className,
}: {
  label: string;
  tip?: string;
  children: ReactNode;
  mod?: PrefMod;
  keywords?: string;
  stack?: boolean;
  testId?: string;
  className?: string;
}): JSX.Element | null {
  if (!useRowShown([label, keywords], mod)) return null;
  return (
    <RowView label={label} tip={tip} mod={mod} stack={stack} testId={testId} className={className}>
      {children}
    </RowView>
  );
}

export interface PrefCheckItem {
  label: string;
  checked: boolean;
  onChange: (v: boolean) => void;
  mod?: PrefMod;
  tip?: string;
  disabled?: boolean;
  keywords?: string;
  testId?: string;
}

/** A checkbox with its label to the right. */
export function PrefCheckbox({ label, checked, onChange, tip, disabled, testId }: Omit<PrefCheckItem, "mod" | "keywords">): JSX.Element {
  return (
    <label className={disabled ? "pf-check disabled" : "pf-check"} title={tip} data-testid={testId}>
      <input type="checkbox" className="pf-box" checked={checked} disabled={disabled} onChange={(e) => onChange(e.target.checked)} />
      <span>
        <Hl text={label} />
      </span>
    </label>
  );
}

/**
 * Checkboxes in the control column, one per line, under an optional row
 * label. In the Changed view only the changed boxes show.
 */
export function PrefChecks({ label = "", tip, items, keywords }: { label?: string; tip?: string; items: PrefCheckItem[]; keywords?: string }): JSX.Element | null {
  const f = useContext(PrefFilterContext);
  const changed = items.filter((i) => i.mod?.changed);
  const mod: PrefMod | undefined = items.some((i) => i.mod)
    ? {
        changed: changed.length > 0,
        reset: () => changed.forEach((i) => i.mod!.reset()),
        // A changed box's default is the other state.
        def: changed.length === 1 ? (changed[0].mod!.def ?? (changed[0].checked ? "off" : "on")) : undefined,
      }
    : undefined;
  const shownRow = useRowShown([label, keywords, ...items.map((i) => `${i.label} ${i.keywords ?? ""}`)], mod);
  if (!shownRow) return null;
  const shown = f?.changedOnly ? changed : items;
  return (
    <RowView label={label} tip={tip} mod={mod} stack={shown.length > 1}>
      {shown.map((i) => (
        <PrefCheckbox key={i.label} label={i.label} checked={i.checked} onChange={i.onChange} tip={i.tip} disabled={i.disabled} testId={i.testId} />
      ))}
    </RowView>
  );
}

export interface PrefOption<T extends string | number> {
  value: T;
  label: string;
  /** Tooltip of the option (the only place a description goes). */
  tip?: string;
}

export function PrefSelect<T extends string | number>({
  value,
  options,
  onChange,
  label,
  width,
  className,
  disabled,
}: {
  value: T;
  options: PrefOption<T>[];
  onChange: (v: T) => void;
  /** Accessible name (the row label is not a <label> for selects). */
  label: string;
  width?: number;
  className?: string;
  disabled?: boolean;
}): JSX.Element {
  const cur = options.find((o) => o.value === value);
  return (
    <span className={className ? `pf-select ${className}` : "pf-select"} style={width ? { width } : undefined}>
      <select
        aria-label={label}
        value={String(value)}
        title={cur?.tip}
        disabled={disabled}
        onChange={(e) => {
          const o = options.find((x) => String(x.value) === e.target.value);
          if (o) onChange(o.value);
        }}
      >
        {options.map((o) => (
          <option key={String(o.value)} value={String(o.value)} title={o.tip}>
            {o.label}
          </option>
        ))}
      </select>
      <ChevronDown size={12} aria-hidden />
    </span>
  );
}
