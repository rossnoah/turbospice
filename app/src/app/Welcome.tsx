import { basename, dirname } from "../bridge";
import { formatKey, keysFor } from "../commands/keymap";
import { describe, executeCommand, getCommand } from "../commands/registry";
import { menuTarget } from "../commands/statusPrompt";
import { orderedRecent, recentLabels } from "../settings/recent";
import { settings } from "../settings/settings";
import { tipProps } from "../ui/tooltip";
import { useStore } from "../util/store";
import { openContextMenu } from "../workspace/ContextMenu";
import { openPath } from "./documents";
import { contextMenuFor } from "./menuSpec";
import { ColorIcon } from "./ribbon/Ribbon";
import { ProfilePicker } from "./keyboardPane";
import { profileInfo } from "../commands/presets";
import { updateSettings } from "../settings/settings";
import { Keyboard } from "lucide-react";

function Action({ label, command }: { label: string; command: string }) {
  const k = keysFor(command)[0];
  return (
    <button
      className="ts-welcome-action"
      data-command={command}
      onClick={() => executeCommand(command)}
      {...tipProps({ title: label, description: describe(command), shortcut: k ? formatKey(k) : undefined })}
    >
      <ColorIcon icon={getCommand(command)?.icon} command={command} size={20} />
      <span>{label}</span>
      {k && <kbd>{formatKey(k)}</kbd>}
    </button>
  );
}

/** First run: pick the keyboard profile your hands already know (non-modal; Settings > Keyboard changes it later). */
function KeyProfileChoice() {
  const s = useStore(settings);
  return (
    <section className="ts-welcome-keys" aria-label="Choose your keyboard shortcuts" data-testid="welcome-keys">
      <div className="ts-welcome-keys-head">
        <Keyboard size={16} />
        <h2>Which shortcuts do your hands know?</h2>
        <span className="ts-dim">Pick a profile; you can change it or any single key later in Settings › Keyboard.</span>
        <span className="grow" />
        <button className="ts-btn small primary" data-action="keep-profile" onClick={() => updateSettings({ keymapChosen: true })}>
          Use {profileInfo(s.keymapPreset).label}
        </button>
      </div>
      <ProfilePicker value={s.keymapPreset} onPick={(id) => updateSettings({ keymapPreset: id })} />
    </section>
  );
}

export function Welcome() {
  const s = useStore(settings);
  const recent = orderedRecent(s.recentFiles, s.pinnedRecent);
  const names = recentLabels(recent);
  return (
    <div className="ts-welcome">
      <div className="ts-welcome-inner">
        <div className="ts-welcome-brand">
          <div className="ts-logo" />
          <div>
            <h1>TurboSpice</h1>
            <p>Schematic capture, simulation and waveforms, with a built-in SPICE engine.</p>
          </div>
        </div>
        {!s.keymapChosen && <KeyProfileChoice />}
        <div className="ts-welcome-cols">
          <section>
            <h2>Start</h2>
            <Action label="New schematic" command="file.new" />
            <Action label="New netlist" command="file.newNetlist" />
            <Action label="Open file…" command="file.open" />
            <Action label="Open an example…" command="file.openExamples" />
            <Action label="Help" command="help.contents" />
            <Action label="Command palette" command="app.commandPalette" />
          </section>
          <section>
            <h2>Recent</h2>
            {recent.length === 0 && <p className="ts-dim">Files you open will show up here.</p>}
            {recent.slice(0, 10).map((p) => (
              <button
                key={p}
                className="ts-welcome-recent"
                onClick={() => void openPath(p)}
                onContextMenu={(e) => {
                  e.preventDefault();
                  e.stopPropagation();
                  menuTarget.path = p;
                  openContextMenu(e.clientX, e.clientY, contextMenuFor("recent"), "global");
                }}
                title={p}
                data-recent={p}
              >
                <span className="name">
                  {names.get(p) ?? basename(p)}
                  {s.pinnedRecent.includes(p) && <span className="ts-badge">pinned</span>}
                </span>
                <span className="dir">{dirname(p)}</span>
              </button>
            ))}
          </section>
        </div>
        <p className="ts-welcome-note">
          Simulations run in TurboSpice&apos;s own engine. Press <kbd>F1</kbd> for help, or right-click a recent file to pin, reveal or remove it.
        </p>
      </div>
    </div>
  );
}
