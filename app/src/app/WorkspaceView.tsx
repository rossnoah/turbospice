import { CircuitBoard, FileText, LineChart, Loader2, ScrollText, Shapes, X } from "lucide-react";
import { Fragment, useEffect, useRef, useState, type ReactNode } from "react";
import { NetlistController, NetlistView } from "../netlist";
import { GeneratedNetlistBar } from "./generatedNetlistBar";
import { SchematicController, SchematicView } from "../schematic";
import { settings } from "../settings/settings";
import { useEmitter, useStore } from "../util/store";
import { openContextMenu } from "../workspace/ContextMenu";
import { WaveformController, WaveformView } from "../waveform";
import type { DocController } from "../workspace/types";
import { workspace, type TabGroup } from "../workspace/workspace";
import { closeDoc, openPath, saveDoc } from "./documents";
import { FloatShell } from "../workspace/float";
import { ModalHost } from "../ui/modal";
import { ToastHost } from "../ui/toast";
import { TooltipHost } from "../ui/tooltip";
import { installKeyboard } from "./keyboard";
import { PlatformHosts } from "./help/PlatformHosts";
import { Welcome } from "./Welcome";
import { firstRunOpening } from "./help/Examples";
import { contextMenuFor } from "./menuSpec";

function docIcon(doc: DocController) {
  if (doc.kind === "symbol") return <Shapes size={14} />;
  if (doc instanceof SchematicController) return <CircuitBoard size={14} />;
  if (doc instanceof WaveformController) return <LineChart size={14} />;
  if (doc instanceof NetlistController && doc.readOnly) return <ScrollText size={14} />;
  return <FileText size={14} />;
}

export function DocView({ doc }: { doc: DocController }): ReactNode {
  if (doc instanceof SchematicController) return <SchematicView doc={doc} />;
  if (doc instanceof WaveformController) return <WaveformView doc={doc} />;
  if (doc instanceof NetlistController)
    return doc.readOnly ? (
      <div className="gn-wrap">
        <GeneratedNetlistBar doc={doc} />
        <NetlistView doc={doc} />
      </div>
    ) : (
      <NetlistView doc={doc} />
    );
  return <div className="ts-empty">Unsupported document</div>;
}

const DND_TYPE = "application/x-tspice-tab";

function Group({ group, active, single }: { group: TabGroup; active: boolean; single: boolean }) {
  const [dropping, setDropping] = useState(false);
  const showTabs = useStore(settings).showTabs;
  const doc = group.active ? workspace.docs.get(group.active) : undefined;
  return (
    <div
      className={`ts-group${active && !single ? " active" : ""}`}
      data-focused={active ? "true" : undefined}
      data-group={group.id}
      onPointerDownCapture={() => workspace.focusGroup(group.id)}
    >
      {group.tabs.length > 0 && showTabs && (
        <div
          className={`ts-tabs${dropping ? " dropping" : ""}`}
          onDragOver={(e) => {
            if (e.dataTransfer.types.includes(DND_TYPE)) {
              e.preventDefault();
              setDropping(true);
            }
          }}
          onDragLeave={() => setDropping(false)}
          onDrop={(e) => {
            setDropping(false);
            const id = e.dataTransfer.getData(DND_TYPE);
            if (id) workspace.moveTab(id, group.id);
          }}
        >
          {group.tabs.map((id) => {
            const d = workspace.docs.get(id);
            if (!d) return null;
            const isActive = id === group.active;
            return (
              <div
                key={id}
                className={`ts-tab${isActive ? " active" : ""}`}
                draggable
                onDragStart={(e) => e.dataTransfer.setData(DND_TYPE, id)}
                onMouseDown={(e) => {
                  if (e.button === 0) workspace.activate(id);
                }}
                onAuxClick={(e) => {
                  if (e.button === 1) void closeDoc(d);
                }}
                onContextMenu={(e) => {
                  e.preventDefault();
                  workspace.activate(id);
                  openContextMenu(e.clientX, e.clientY, contextMenuFor("tab"), "global");
                }}
                data-doc={id}
                title={d.path ?? d.title()}
              >
                <span className="ts-tab-icon">{docIcon(d)}</span>
                <span className="ts-tab-title">{d.title()}</span>
                <button
                  className={`ts-tab-close${d.isDirty() ? " dirty" : ""}`}
                  onMouseDown={(e) => e.stopPropagation()}
                  onClick={() => void closeDoc(d)}
                  aria-label="Close tab"
                >
                  <X size={13} className="x" />
                  <span className="dot" />
                </button>
              </div>
            );
          })}
          <div
            className="ts-tabs-fill"
            onContextMenu={(e) => {
              e.preventDefault();
              openContextMenu(e.clientX, e.clientY, contextMenuFor("workspace"), "global");
            }}
          />
        </div>
      )}
      <div
        className="ts-group-body"
        data-doc-view={doc?.id}
        // Keys go to the pane under the pointer (keyboard.ts).
        onPointerEnter={() => workspace.setHovered(doc?.id ?? null)}
        onPointerMove={() => {
          if (workspace.hovered.get() !== (doc?.id ?? null)) workspace.setHovered(doc?.id ?? null);
        }}
        onPointerLeave={() => {
          if (workspace.hovered.get() === (doc?.id ?? null)) workspace.setHovered(null);
        }}
        onContextMenu={
          doc
            ? undefined
            : (e) => {
                // The empty workspace: the window menu on right-click.
                if ((e.target as HTMLElement).closest("button, a, input")) return;
                e.preventDefault();
                openContextMenu(e.clientX, e.clientY, contextMenuFor("workspace"), "global");
              }
        }
      >
        {doc ? <DocView key={doc.id} doc={doc} /> : <EmptyWorkspace />}
      </div>
    </div>
  );
}

/** The start page, or "Opening…" while the first-run example loads. */
function EmptyWorkspace(): ReactNode {
  const opening = useStore(firstRunOpening);
  if (!opening) return <Welcome />;
  return (
    <div className="ts-opening" role="status">
      <Loader2 size={18} className="spin" /> Opening {opening}…
    </div>
  );
}

export function WorkspaceView() {
  useEmitter(workspace.changed);
  const { layout } = workspace;
  const ref = useRef<HTMLDivElement>(null);
  const row = layout.orientation === "row";
  const total = layout.groups.reduce((s, g) => s + g.weight, 0);

  const startResize = (i: number, e: React.PointerEvent) => {
    e.preventDefault();
    const el = ref.current;
    if (!el) return;
    const rect = el.getBoundingClientRect();
    const size = row ? rect.width : rect.height;
    const weights = layout.groups.map((g) => g.weight);
    const start = row ? e.clientX : e.clientY;
    const pair = weights[i] + weights[i + 1];
    const move = (ev: PointerEvent) => {
      const d = (((row ? ev.clientX : ev.clientY) - start) / size) * total;
      const a = Math.max(pair * 0.1, Math.min(pair * 0.9, weights[i] + d));
      const next = [...weights];
      next[i] = a;
      next[i + 1] = pair - a;
      workspace.setWeights(next);
    };
    const up = () => {
      window.removeEventListener("pointermove", move);
      window.removeEventListener("pointerup", up);
    };
    window.addEventListener("pointermove", move);
    window.addEventListener("pointerup", up);
  };

  return (
    <div ref={ref} className={`ts-workspace ${row ? "row" : "column"}${layout.groups.length > 1 ? " tiled" : ""}`}>
      {layout.groups.map((g, i) => (
        <Fragment key={g.id}>
          {i > 0 && <div className={`ts-splitter ${row ? "v" : "h"}`} onPointerDown={(e) => startResize(i - 1, e)} />}
          <div className="ts-group-slot" style={{ flexGrow: g.weight, flexBasis: 0 }}>
            <Group group={g} active={g.id === layout.activeGroup} single={layout.groups.length === 1} />
          </div>
        </Fragment>
      ))}
    </div>
  );
}

/**
 * The whole UI of a floating document window (`?float=<path>`): the document's
 * editor under a slim bar with Dock Back, with keys, dialogs and menus.
 */
export function FloatApp({ path }: { path: string }) {
  useEffect(() => installKeyboard(), []);
  return (
    <FloatShell
      path={path}
      open={openPath}
      view={() => <WorkspaceView />}
      beforeDock={async (d) => !d.isDirty() || (await saveDoc(d))}
      hosts={
        <>
          <ModalHost />
          <ToastHost />
          <TooltipHost />
          <PlatformHosts />
        </>
      }
    />
  );
}
