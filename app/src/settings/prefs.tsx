/**
 * Building blocks for Settings panes, laid out like a macOS settings pane:
 * plain section headings over grouped boxes of rows, each row a label on the
 * left and its control on the right. No description paragraphs: a short
 * tooltip on the label at most.
 *
 *   <PrefGroup title="Appearance">
 *     <PrefRow label="Theme"><PrefSelect value={..} options={..} onChange={..} /></PrefRow>
 *     <PrefSwitch label="Show status bar" checked={..} onChange={..} />
 *   </PrefGroup>
 */
import type { JSX, ReactNode } from "react";
import "./prefs.css";

export function PrefGroup({ title, tip, children, cols, action }: { title?: string; tip?: string; children: ReactNode; cols?: 2; action?: ReactNode }): JSX.Element {
  return (
    <section className="pf-group">
      {title && (
        <div className="pf-headrow">
          <h4 className="pf-head" title={tip}>
            {title}
          </h4>
          {action}
        </div>
      )}
      <div className={`pf-box${cols === 2 ? " cols2" : ""}`}>{children}</div>
    </section>
  );
}

export function PrefRow({ label, tip, children, wide, testId }: { label: ReactNode; tip?: string; children: ReactNode; wide?: boolean; testId?: string }): JSX.Element {
  return (
    <div className={`pf-row${wide ? " wide" : ""}`} data-testid={testId}>
      <span className="pf-label" title={tip}>
        {label}
      </span>
      <span className="pf-ctl">{children}</span>
    </div>
  );
}

/** A row with an on/off switch. The whole row toggles it. */
export function PrefSwitch({
  label,
  tip,
  checked,
  onChange,
  disabled,
  testId,
}: {
  label: ReactNode;
  tip?: string;
  checked: boolean;
  onChange: (v: boolean) => void;
  disabled?: boolean;
  testId?: string;
}): JSX.Element {
  return (
    <label className={`pf-row pf-toggle${disabled ? " disabled" : ""}`} data-testid={testId}>
      <span className="pf-label" title={tip}>
        {label}
      </span>
      <span className="pf-ctl">
        <input type="checkbox" role="switch" className="pf-switch" checked={checked} disabled={disabled} onChange={(e) => onChange(e.target.checked)} />
      </span>
    </label>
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
}: {
  value: T;
  options: PrefOption<T>[];
  onChange: (v: T) => void;
  /** Accessible name (the row label is not a <label> for selects). */
  label: string;
  width?: number;
}): JSX.Element {
  const cur = options.find((o) => o.value === value);
  return (
    <select
      className="ts-input pf-select"
      aria-label={label}
      value={String(value)}
      title={cur?.tip}
      style={width ? { width } : undefined}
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
  );
}
