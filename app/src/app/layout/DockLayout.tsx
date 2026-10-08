/**
 * The main window body: left dock | (documents over the bottom dock) | right
 * dock. Docks resize by dragging their edge and collapse to a labeled rail
 * that reopens them. Sizes and visibility persist (panelLayout).
 */
import { ChevronLeft, ChevronRight, ChevronDown, X } from "lucide-react";
import { useEffect, useRef, useState, type JSX, type ReactNode } from "react";
import { useEmitter, useStore } from "../../util/store";
import { workspace } from "../../workspace/workspace";
import { panelLayout, setDock, setLeftSplit, showBottomTab, toggleDock, type DockId } from "./panelLayout";
import { panelsChanged, panelsIn, type PanelDef } from "./panelRegistry";

function Splitter({ dir, onDrag, onEnd }: { dir: "v" | "h"; onDrag: (d: number) => void; onEnd?: () => void }) {
  const start = useRef(0);
  return (
    <div
      className={`dk-splitter ${dir}`}
      onPointerDown={(e) => {
        e.preventDefault();
        start.current = dir === "v" ? e.clientX : e.clientY;
        e.currentTarget.setPointerCapture(e.pointerId);
      }}
      onPointerMove={(e) => {
        if (!e.currentTarget.hasPointerCapture(e.pointerId)) return;
        const p = dir === "v" ? e.clientX : e.clientY;
        onDrag(p - start.current);
        start.current = p;
      }}
      onPointerUp={(e) => {
        e.currentTarget.releasePointerCapture(e.pointerId);
        onEnd?.();
      }}
    />
  );
}

function PanelBox({ p, dock, grow, idle }: { p: PanelDef; dock: DockId; grow?: number; idle?: boolean }) {
  const Icon = p.icon;
  return (
    <section className={`dk-panel${idle ? " idle" : ""}`} style={grow !== undefined && !idle ? { flexGrow: grow, flexBasis: 0 } : undefined} aria-label={p.title}>
      <header className="dk-head">
        {Icon && <Icon size={14} className="dk-head-ic" />}
        <span className="dk-title">{p.title}</span>
        {p.badge?.()}
        <span className="dk-fill" />
        <button className="dk-x" onClick={() => toggleDock(dock, false)} title={`Hide the ${dock} panel`} aria-label="Hide panel">
          {dock === "left" ? <ChevronLeft size={14} /> : <ChevronRight size={14} />}
        </button>
      </header>
      {!idle && <div className="dk-body">{p.render()}</div>}
    </section>
  );
}

function SideDock({ dock }: { dock: "left" | "right" }) {
  const l = useStore(panelLayout);
  useEmitter(workspace.changed);
  const ref = useRef<HTMLDivElement>(null);
  const list = panelsIn(dock);
  const st = l[dock];
  if (!list.length) return null;
  if (!st.open) {
    return (
      <div className={`dk-rail ${dock}`}>
        {list.map((p) => (
          <button key={p.id} className="dk-rail-btn" onClick={() => toggleDock(dock, true)} title={`Show ${p.title}`}>
            {p.icon && <p.icon size={14} />}
            <span>{p.title}</span>
          </button>
        ))}
      </div>
    );
  }
  const idle = list.map((p) => !!p.idle?.());
  const split = dock === "left" && list.length === 2 && !idle.some(Boolean);
  return (
    <>
      {dock === "right" && <Splitter dir="v" onDrag={(d) => setDock("right", { size: panelLayout.get().right.size - d })} />}
      <aside ref={ref} className={`dk-side ${dock}`} style={{ width: st.size }}>
        {split ? (
          <>
            <PanelBox p={list[0]} dock={dock} grow={l.leftSplit} />
            <Splitter
              dir="h"
              onDrag={(d) => {
                const h = ref.current?.clientHeight ?? 600;
                setLeftSplit(panelLayout.get().leftSplit + d / h);
              }}
            />
            <PanelBox p={list[1]} dock={dock} grow={1 - l.leftSplit} />
          </>
        ) : (
          list.map((p, i) => <PanelBox key={p.id} p={p} dock={dock} grow={1} idle={idle[i]} />)
        )}
      </aside>
      {dock === "left" && <Splitter dir="v" onDrag={(d) => setDock("left", { size: panelLayout.get().left.size + d })} />}
    </>
  );
}

function BottomDock() {
  const l = useStore(panelLayout);
  useEmitter(workspace.changed);
  // An idle tab (nothing for this document) folds the dock until clicked; switching documents re-folds it.
  const [forced, setForced] = useState<string | null>(null);
  const docId = workspace.activeDoc()?.id;
  useEffect(() => setForced(null), [docId]);
  const list = panelsIn("bottom");
  if (!list.length) return null;
  const cur = list.find((p) => p.id === l.bottom.tab) ?? list[0];
  const folded = l.bottom.open && forced !== cur.id && !!cur.idle?.();
  const open = l.bottom.open && !folded;
  const tabs = (
    <div className="dk-tabs" role="tablist">
      {list.map((p) => (
        <button
          key={p.id}
          role="tab"
          aria-selected={open && p.id === cur.id}
          className={`dk-tab${open && p.id === cur.id ? " active" : ""}`}
          onClick={() => (folded && p.id === cur.id ? setForced(p.id) : showBottomTab(p.id, true))}
          data-panel={p.id}
        >
          {p.icon && <p.icon size={13} />}
          {p.title}
          {p.badge?.()}
        </button>
      ))}
      <span className="dk-fill" />
      <button className="dk-x" onClick={() => (folded ? setForced(cur.id) : toggleDock("bottom"))} title={open ? "Hide the output panel" : "Show the output panel"} aria-label="Toggle output panel">
        {open ? <X size={14} /> : <ChevronDown size={14} style={{ transform: "rotate(180deg)" }} />}
      </button>
    </div>
  );
  if (!open) return <div className="dk-bottom closed">{tabs}</div>;
  return (
    <>
      <Splitter dir="h" onDrag={(d) => setDock("bottom", { size: panelLayout.get().bottom.size - d })} />
      <div className="dk-bottom" style={{ height: l.bottom.size }}>
        {tabs}
        <div className="dk-bottom-body" role="tabpanel">
          {cur.render()}
        </div>
      </div>
    </>
  );
}

export function DockLayout({ children }: { children: ReactNode }): JSX.Element {
  useEmitter(panelsChanged);
  return (
    <div className="dk-main">
      <SideDock dock="left" />
      <div className="dk-center">
        <div className="dk-docs">{children}</div>
        <BottomDock />
      </div>
      <SideDock dock="right" />
    </div>
  );
}
