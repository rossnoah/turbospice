/**
 * The main window body: left dock | (documents over the bottom dock) | right
 * dock. Docks resize by dragging their edge and collapse to a labeled rail
 * that reopens them. Sizes and visibility persist (panelLayout).
 */
import { ChevronLeft, ChevronRight, ChevronDown, X } from "lucide-react";
import { useRef, useState, type JSX, type ReactNode } from "react";
import { useEmitter, useStore } from "../../util/store";
import { panelLayout, setDock, setLeftSplit, showBottomTab, toggleDock, type DockId } from "./panelLayout";
import { panelsChanged, panelsIn, type PanelDef } from "./panelRegistry";
import { workspace } from "../../workspace/workspace";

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

function PanelBox({ p, dock, grow }: { p: PanelDef; dock: DockId; grow?: number }) {
  const Icon = p.icon;
  return (
    <section className="dk-panel" style={grow !== undefined ? { flexGrow: grow, flexBasis: 0 } : undefined} aria-label={p.title}>
      <header className="dk-head">
        {Icon && <Icon size={14} className="dk-head-ic" />}
        <span className="dk-title">{p.title}</span>
        {p.badge?.()}
        <span className="dk-fill" />
        <button className="dk-x" onClick={() => toggleDock(dock, false)} title={`Hide the ${dock} panel`} aria-label="Hide panel">
          {dock === "left" ? <ChevronLeft size={14} /> : <ChevronRight size={14} />}
        </button>
      </header>
      <div className="dk-body">{p.render()}</div>
    </section>
  );
}

function SideDock({ dock }: { dock: "left" | "right" }) {
  const l = useStore(panelLayout);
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
  const split = dock === "left" && list.length === 2;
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
          list.map((p) => <PanelBox key={p.id} p={p} dock={dock} grow={1} />)
        )}
      </aside>
      {dock === "left" && <Splitter dir="v" onDrag={(d) => setDock("left", { size: panelLayout.get().left.size + d })} />}
    </>
  );
}

function BottomDock() {
  const l = useStore(panelLayout);
  useEmitter(workspace.changed);
  // G-15: with no document open (first run, everything closed) the output
  // panel stays folded to its tab strip, whatever its saved state, unless a
  // tab is clicked; it comes back as saved when a document opens.
  const [wanted, setWanted] = useState(false);
  const list = panelsIn("bottom");
  if (!list.length) return null;
  const noDocs = workspace.docs.size === 0;
  const open = l.bottom.open && (!noDocs || wanted);
  const cur = list.find((p) => p.id === l.bottom.tab) ?? list[0];
  const tabs = (
    <div className="dk-tabs" role="tablist">
      {list.map((p) => (
        <button
          key={p.id}
          role="tab"
          aria-selected={open && p.id === cur.id}
          className={`dk-tab${open && p.id === cur.id ? " active" : ""}`}
          onClick={() => {
            setWanted(true);
            showBottomTab(p.id, open);
          }}
          data-panel={p.id}
        >
          {p.icon && <p.icon size={13} />}
          {p.title}
          {p.badge?.()}
        </button>
      ))}
      <span className="dk-fill" />
      <button
        className="dk-x"
        onClick={() => {
          if (open) {
            setWanted(false);
            // Folded only for lack of a document: keep the saved state.
            if (!noDocs) toggleDock("bottom", false);
          } else {
            setWanted(true);
            toggleDock("bottom", true);
          }
        }}
        title={open ? "Hide the output panel" : "Show the output panel"}
        aria-label="Toggle output panel"
      >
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
