/**
 * Header bar of read-only netlist documents (a schematic's generated
 * netlist, an expanded listing, a SPICE log): what it is, and the actions
 * Edit as Netlist, Expanded Listing, Refresh, Open Include and Run.
 */
import { FileInput, FilePen, ListTree, Lock, Play, RefreshCw } from "lucide-react";
import type { JSX } from "react";
import { useEmitter } from "../util/store";
import type { NetlistController } from "../netlist/NetlistController";
import { workspace } from "../workspace/workspace";
import { runDeduped } from "./keyboard";
import { generatedInfo } from "./simulate";
import { includeFiles } from "./simHelpers";
import "./simulate.css";
import { platformText } from "../commands/platformText";

export function GeneratedNetlistBar({ doc }: { doc: NetlistController }): JSX.Element {
  useEmitter(workspace.changed);
  const info = generatedInfo(doc);
  const src = info.source?.title();
  const what =
    info.kind === "netlist"
      ? `Netlist generated from ${src ?? "a schematic"}`
      : info.kind === "listing"
        ? `Expanded listing${src ? ` of ${src}` : ""}`
        : info.kind === "log"
          ? "SPICE output log"
          : "Read-only text";
  const hasIncludes = includeFiles(doc.text()).length > 0;
  return (
    <div className="gn-bar" data-testid="generated-bar">
      <Lock size={12} className="gn-lock" />
      <span className="gn-what">{what}</span>
      <span className="gn-hint">read-only</span>
      <span style={{ flex: 1 }} />
      {info.kind !== "log" && (
        <button className="ts-btn small gn-btn" onClick={() => runDeduped("net.editAsNetlist")} title="Save as a .cir file and open it for editing">
          <FilePen size={13} className="gn-ic blue" /> Edit as Netlist
        </button>
      )}
      {info.kind !== "listing" && (
        <button className="ts-btn small gn-btn" onClick={() => runDeduped("sim.expandedListing")} title="Flattened circuit with evaluated values">
          <ListTree size={13} className="gn-ic navy" /> Expanded Listing
        </button>
      )}
      {(info.source || info.kind === "log") && (
        <button className="ts-btn small gn-btn" onClick={() => runDeduped("net.refreshGenerated")} title="Regenerate from the source">
          <RefreshCw size={13} className="gn-ic teal" /> Refresh
        </button>
      )}
      {hasIncludes && (
        <button className="ts-btn small gn-btn" onClick={() => runDeduped("net.openInclude")} title="Open the .include/.lib file at the cursor (or the first one)">
          <FileInput size={13} className="gn-ic gold" /> Open Include
        </button>
      )}
      <button className="ts-btn small gn-btn" onClick={() => runDeduped("sim.run")} title={platformText("Simulate the source circuit ([[sim.run]])", undefined, "netlist")}>
        <Play size={13} className="gn-ic green" /> Run
      </button>
    </div>
  );
}
