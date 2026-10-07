/**
 * Tools > Connect AI Assistant…: shows how to hook an AI assistant up to
 * TurboSpice's MCP server (`tspice mcp`, stdio), with the configuration
 * snippet for each client ready to copy.
 */
import { Check, Copy } from "lucide-react";
import { useEffect, useState, type JSX } from "react";
import { isTauri } from "../../bridge";
import { isMac } from "../../commands/keymap";
import { Dialog, openModal } from "../../ui/modal";

export interface McpClientConfig {
  id: string;
  client: string;
  /** Where the snippet goes. */
  where: string;
  language: "json" | "shell";
  text: string;
}

const SERVER = "turbospice";

/** Configuration snippets for the common MCP clients, for a given `tspice` binary. */
export function mcpConfigs(command: string, platform: "mac" | "windows" | "linux" = isMac ? "mac" : "linux"): McpClientConfig[] {
  const entry = { command, args: ["mcp"] };
  const json = (v: unknown) => JSON.stringify(v, null, 2);
  const desktopPath =
    platform === "mac"
      ? "~/Library/Application Support/Claude/claude_desktop_config.json"
      : platform === "windows"
        ? "%APPDATA%\\Claude\\claude_desktop_config.json"
        : "~/.config/Claude/claude_desktop_config.json";
  const quoted = /\s/.test(command) ? `"${command}"` : command;
  return [
    { id: "claude-desktop", client: "Claude Desktop", where: desktopPath, language: "json", text: json({ mcpServers: { [SERVER]: entry } }) },
    { id: "claude-code", client: "Claude Code", where: "Run in a terminal", language: "shell", text: `claude mcp add ${SERVER} -- ${quoted} mcp` },
    { id: "cursor", client: "Cursor", where: "~/.cursor/mcp.json (or .cursor/mcp.json in a project)", language: "json", text: json({ mcpServers: { [SERVER]: entry } }) },
    { id: "vscode", client: "VS Code / GitHub Copilot", where: ".vscode/mcp.json in your workspace", language: "json", text: json({ servers: { [SERVER]: { type: "stdio", ...entry } } }) },
  ];
}

/** Best guess of the bundled `tspice` command-line binary. */
export async function defaultTspiceCommand(): Promise<string> {
  if (!isTauri) return "tspice";
  try {
    const { resourceDir, join } = await import("@tauri-apps/api/path");
    const res = await resourceDir();
    // macOS bundles keep resources in Contents/Resources and binaries in Contents/MacOS.
    if (isMac) return join(res, "..", "MacOS", "tspice");
    return join(res, navigator.userAgent.includes("Windows") ? "tspice.exe" : "tspice");
  } catch {
    return "tspice";
  }
}

function Snippet({ c }: { c: McpClientConfig }) {
  const [copied, setCopied] = useState(false);
  return (
    <section className="ts-ai-snippet" data-client={c.id}>
      <div className="ts-ai-snippet-head">
        <b>{c.client}</b>
        <span className="ts-dim">{c.where}</span>
        <span className="grow" />
        <button
          className="ts-btn"
          onClick={() => {
            void navigator.clipboard?.writeText(c.text).then(() => {
              setCopied(true);
              setTimeout(() => setCopied(false), 1500);
            });
          }}
        >
          {copied ? <Check size={13} /> : <Copy size={13} />} {copied ? "Copied" : "Copy"}
        </button>
      </div>
      <pre>{c.text}</pre>
    </section>
  );
}

function ConnectAiDialog({ close }: { close: () => void }): JSX.Element {
  const [command, setCommand] = useState("tspice");
  useEffect(() => {
    void defaultTspiceCommand().then(setCommand);
  }, []);
  return (
    <Dialog title="Connect AI Assistant" onClose={close} width={760} className="ts-ai" footer={<button className="ts-btn primary" onClick={close}>Done</button>}>
      <p className="ts-hint">
        TurboSpice includes an MCP server. Connected assistants can open and edit schematics and netlists, run simulations and read logs and
        waveforms. It runs on your computer over standard input/output; nothing is sent anywhere by TurboSpice.
      </p>
      <label className="ts-field">
        <span>TurboSpice command-line tool</span>
        <input className="ts-input mono" value={command} onChange={(e) => setCommand(e.target.value)} aria-label="tspice command" />
      </label>
      {mcpConfigs(command).map((c) => (
        <Snippet key={c.id} c={c} />
      ))}
    </Dialog>
  );
}

export function openConnectAi(): Promise<void> {
  return openModal<void>((close) => <ConnectAiDialog close={() => close()} />);
}
