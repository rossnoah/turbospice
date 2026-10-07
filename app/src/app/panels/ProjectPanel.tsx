/** Project panel: open documents, with hierarchical sheets nested under their parent and the active sheet's blocks. */
import { Boxes, CircuitBoard, FileText, LineChart, ScrollText, Shapes } from "lucide-react";
import type { JSX } from "react";
import { NetlistController } from "../../netlist";
import { getAttr } from "../../model/schematic";
import { SchematicController } from "../../schematic/controller";
import { useEmitter } from "../../util/store";
import { WaveformController } from "../../waveform";
import type { DocController } from "../../workspace/types";
import { workspace } from "../../workspace/workspace";

function icon(d: DocController) {
  if (d.kind === "symbol") return <Shapes size={14} className="pj-ic sym" />;
  if (d instanceof SchematicController) return <CircuitBoard size={14} className="pj-ic sch" />;
  if (d instanceof WaveformController) return <LineChart size={14} className="pj-ic wave" />;
  if (d instanceof NetlistController && d.readOnly) return <ScrollText size={14} className="pj-ic log" />;
  return <FileText size={14} className="pj-ic net" />;
}

function Node({ d, depth, active }: { d: DocController; depth: number; active: string | undefined }): JSX.Element {
  const kids = workspace.allDocs().filter((c) => c instanceof SchematicController && c.instance?.parent === d);
  const blocks =
    d.id === active && d instanceof SchematicController && d.kind === "schematic"
      ? d.schematic.symbols.filter((s) => d.symbols.get(s.name)?.type === "BLOCK")
      : [];
  return (
    <>
      <button className={`pj-row${d.id === active ? " active" : ""}`} style={{ paddingLeft: 8 + depth * 14 }} onClick={() => workspace.activate(d.id)} title={d.path ?? d.title()}>
        {icon(d)}
        <span className="pj-name">{d.title()}</span>
        {d.isDirty() && <span className="pj-dirty" title="Unsaved changes" />}
      </button>
      {kids.map((k) => (
        <Node key={k.id} d={k} depth={depth + 1} active={active} />
      ))}
      {blocks.map((b) => (
        <button
          key={b.id}
          className="pj-row block"
          style={{ paddingLeft: 8 + (depth + 1) * 14 }}
          onClick={() => void (d as SchematicController).openBlock(b.id)}
          title="Open this block's sheet"
        >
          <Boxes size={14} className="pj-ic blk" />
          <span className="pj-name">
            {getAttr(b.attrs, "InstName") ?? "X?"} <small>{b.name}</small>
          </span>
        </button>
      ))}
    </>
  );
}

export function ProjectPanel(): JSX.Element {
  useEmitter(workspace.changed);
  const docs = workspace.allDocs();
  const active = workspace.activeDoc()?.id;
  const roots = docs.filter((d) => !(d instanceof SchematicController && d.instance));
  if (!docs.length) return <div className="cp-note">No open files. Use File → Open or New.</div>;
  return (
    <div className="pj-root" role="tree">
      {roots.map((d) => (
        <Node key={d.id} d={d} depth={0} active={active} />
      ))}
    </div>
  );
}
