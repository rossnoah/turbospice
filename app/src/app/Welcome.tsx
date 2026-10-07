import { CircuitBoard, Command, FileText, FolderOpen, Settings } from "lucide-react";
import { basename, dirname } from "../bridge";
import { formatKey, keysFor } from "../commands/keymap";
import { executeCommand } from "../commands/registry";
import { settings } from "../settings/settings";
import { useStore } from "../util/store";
import { openPath } from "./documents";

function Action({ icon: Icon, label, command }: { icon: typeof FileText; label: string; command: string }) {
  const k = keysFor(command)[0];
  return (
    <button className="ts-welcome-action" onClick={() => executeCommand(command)}>
      <Icon size={18} />
      <span>{label}</span>
      {k && <kbd>{formatKey(k)}</kbd>}
    </button>
  );
}

export function Welcome() {
  const s = useStore(settings);
  return (
    <div className="ts-welcome">
      <div className="ts-welcome-inner">
        <div className="ts-welcome-brand">
          <div className="ts-logo" />
          <div>
            <h1>turbo-spice</h1>
            <p>Schematic capture, simulation and waveforms.</p>
          </div>
        </div>
        <div className="ts-welcome-cols">
          <section>
            <h2>Start</h2>
            <Action icon={CircuitBoard} label="New schematic" command="file.new" />
            <Action icon={FileText} label="New netlist" command="file.newNetlist" />
            <Action icon={FolderOpen} label="Open file…" command="file.open" />
            <Action icon={Command} label="Command palette" command="app.commandPalette" />
            <Action icon={Settings} label="Settings" command="app.settings" />
          </section>
          <section>
            <h2>Recent</h2>
            {s.recentFiles.length === 0 && <p className="ts-dim">Files you open will show up here.</p>}
            {s.recentFiles.slice(0, 8).map((p) => (
              <button key={p} className="ts-welcome-recent" onClick={() => void openPath(p)} title={p}>
                <span className="name">{basename(p)}</span>
                <span className="dir">{dirname(p)}</span>
              </button>
            ))}
          </section>
        </div>
        {!s.simulator.command && (
          <p className="ts-welcome-note">
            No simulator configured yet: set one in <a onClick={() => executeCommand("sim.settings")}>Settings → Simulator</a> to run
            simulations.
          </p>
        )}
      </div>
    </div>
  );
}
