/**
 * Tools > Connect AI Assistant…: hook an AI assistant up to TurboSpice's MCP
 * server (`tspice mcp`, stdio). Pick a client on the left; the right shows
 * its steps and the terminal command or config snippet, ready to copy.
 */
import { Check, Copy, FileText, Plug, SquareTerminal, TriangleAlert } from "lucide-react";
import { useEffect, useState, type JSX } from "react";
import { isTauri } from "../../bridge";
import { isMac } from "../../commands/keymap";
import { Dialog, openModal } from "../../ui/modal";
import { CLIENT_LOGOS } from "./clientLogos";

type Platform = "mac" | "windows" | "linux";

/** One way to set a client up: a terminal command, or a snippet for its config file. */
export interface McpSetup {
  kind: "command" | "config";
  language: "shell" | "json" | "toml";
  text: string;
  /** The config file the snippet goes in. */
  file?: string;
  steps: string[];
}

export interface McpClient {
  id: string;
  name: string;
  /** Key into CLIENT_LOGOS; clients without a published logo get a plain icon. */
  logo?: string;
  setups: McpSetup[];
}

const SERVER = "turbospice";
const LAST_CLIENT = "tspice.connectAi.client";

/** A path as one shell word. */
function shellWord(s: string, platform: Platform): string {
  if (platform === "windows") return /[\s&()^]/.test(s) ? `"${s}"` : s;
  return /^[\w@%+=:,./-]+$/.test(s) ? s : `'${s.replace(/'/g, "'\\''")}'`;
}

/** Text as one quoted shell argument (JSON on a command line). */
function shellArg(s: string, platform: Platform): string {
  return platform === "windows" ? `"${s.replace(/"/g, '\\"')}"` : `'${s.replace(/'/g, "'\\''")}'`;
}

/** A path under the user's home folder, written the platform's way. */
function home(rel: string, platform: Platform): string {
  return platform === "windows" ? `%USERPROFILE%\\${rel.replace(/\//g, "\\")}` : `~/${rel}`;
}

/** Setup instructions for the common MCP clients, for a given `tspice` binary. */
export function mcpClients(command: string, platform: Platform = isMac ? "mac" : "linux"): McpClient[] {
  const entry = { command, args: ["mcp"] };
  const json = (v: unknown) => JSON.stringify(v, null, 2);
  const servers = json({ mcpServers: { [SERVER]: entry } });
  const cmd = shellWord(command, platform);
  const keep = "Add the turbospice entry, keeping any servers already listed there.";
  const desktopFile =
    platform === "mac"
      ? "~/Library/Application Support/Claude/claude_desktop_config.json"
      : platform === "windows"
        ? "%APPDATA%\\Claude\\claude_desktop_config.json"
        : "~/.config/Claude/claude_desktop_config.json";
  const toml = `[mcp_servers.${SERVER}]\ncommand = ${JSON.stringify(command)}\nargs = ["mcp"]`;
  return [
    {
      id: "claude-code",
      name: "Claude Code",
      logo: "claude",
      setups: [
        {
          kind: "command",
          language: "shell",
          text: `claude mcp add --scope user ${SERVER} -- ${cmd} mcp`,
          steps: ["Run this in a terminal. It makes TurboSpice available in every project.", "In Claude Code, /mcp lists turbospice once it's connected."],
        },
        {
          kind: "config",
          language: "json",
          file: ".mcp.json in your project's folder",
          text: servers,
          steps: ["Save this as .mcp.json in the project's root folder, to share it with the project.", "Claude Code asks you to approve the server the next time it starts there."],
        },
      ],
    },
    {
      id: "claude-desktop",
      name: "Claude Desktop",
      logo: "claude",
      setups: [
        {
          kind: "config",
          language: "json",
          file: desktopFile,
          text: servers,
          steps: ["In Claude, open Settings › Developer › Edit Config.", keep, "Quit and reopen Claude."],
        },
      ],
    },
    {
      id: "cursor",
      name: "Cursor",
      logo: "cursor",
      setups: [
        {
          kind: "config",
          language: "json",
          file: `${home(".cursor/mcp.json", platform)} (or .cursor/mcp.json in a project)`,
          text: servers,
          steps: ["Open or create the file below.", keep, "Save. Cursor's MCP settings show turbospice once it's running."],
        },
      ],
    },
    {
      id: "vscode",
      name: "VS Code · Copilot",
      logo: "copilot",
      setups: [
        {
          kind: "command",
          language: "shell",
          text: `code --add-mcp ${shellArg(JSON.stringify({ name: SERVER, ...entry }), platform)}`,
          steps: ["Run this in a terminal (it needs VS Code's code command on your PATH).", "Use Copilot Chat in Agent mode; TurboSpice's tools appear in its tool list."],
        },
        {
          kind: "config",
          language: "json",
          file: ".vscode/mcp.json in your workspace",
          text: json({ servers: { [SERVER]: { type: "stdio", ...entry } } }),
          steps: ["Open or create the file below.", keep, "Save, then start the server from the file's CodeLens or the MCP view."],
        },
      ],
    },
    {
      id: "codex",
      name: "Codex CLI",
      setups: [
        {
          kind: "command",
          language: "shell",
          text: `codex mcp add ${SERVER} -- ${cmd} mcp`,
          steps: ["Run this in a terminal.", "Start a new Codex session to use it."],
        },
        {
          kind: "config",
          language: "toml",
          file: home(".codex/config.toml", platform),
          text: toml,
          steps: ["Open or create the file below.", "Add this table, keeping any other servers.", "Start a new Codex session."],
        },
      ],
    },
    {
      id: "gemini",
      name: "Gemini CLI",
      logo: "gemini",
      setups: [
        {
          kind: "command",
          language: "shell",
          text: `gemini mcp add --scope user ${SERVER} ${cmd} mcp`,
          steps: ["Run this in a terminal.", "In Gemini CLI, /mcp lists turbospice."],
        },
        {
          kind: "config",
          language: "json",
          file: home(".gemini/settings.json", platform),
          text: servers,
          steps: ["Open or create the file below.", keep, "Restart Gemini CLI."],
        },
      ],
    },
    {
      id: "windsurf",
      name: "Windsurf",
      logo: "windsurf",
      setups: [
        {
          kind: "config",
          language: "json",
          file: home(".codeium/windsurf/mcp_config.json", platform),
          text: servers,
          steps: ["Open or create the file below (Windsurf Settings › MCP opens it too).", keep, "Refresh the MCP server list in Windsurf."],
        },
      ],
    },
    {
      id: "other",
      name: "Other clients",
      setups: [
        {
          kind: "config",
          language: "json",
          text: servers,
          steps: [
            "TurboSpice's server speaks MCP over stdio. Most clients take an mcpServers entry like this one.",
            `If yours asks for a command instead, use ${cmd} with the argument mcp.`,
          ],
        },
      ],
    },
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

/** A path that won't last: the app was run from Downloads, a disk image or macOS's quarantine copy. */
export function transientPath(command: string): boolean {
  return /\/Downloads\/|^\/Volumes\/|\/AppTranslocation\//.test(command);
}

function ClientLogo({ client, size }: { client: McpClient; size: number }): JSX.Element {
  const logo = client.logo ? CLIENT_LOGOS[client.logo] : undefined;
  const Fallback = client.id === "other" ? Plug : SquareTerminal;
  return (
    <span className="ts-ai-logo" style={{ width: size, height: size, background: logo?.hex }} data-plain={logo ? undefined : ""} aria-hidden="true">
      {logo ? (
        <svg viewBox="0 0 24 24" width={size * 0.62} height={size * 0.62}>
          <path d={logo.path} fill="#fff" />
        </svg>
      ) : (
        <Fallback size={size * 0.6} strokeWidth={1.8} />
      )}
    </span>
  );
}

function CopyButton({ text }: { text: string }): JSX.Element {
  const [copied, setCopied] = useState(false);
  return (
    <button
      className="ts-btn ts-ai-copy"
      onClick={() => {
        void navigator.clipboard?.writeText(text).then(() => {
          setCopied(true);
          setTimeout(() => setCopied(false), 1500);
        });
      }}
    >
      {copied ? <Check size={13} /> : <Copy size={13} />} {copied ? "Copied" : "Copy"}
    </button>
  );
}

function ClientDetail({ client }: { client: McpClient }): JSX.Element {
  const [kind, setKind] = useState<McpSetup["kind"]>(client.setups[0].kind);
  const setup = client.setups.find((s) => s.kind === kind) ?? client.setups[0];
  return (
    <section className="ts-ai-detail" data-client={client.id} role="tabpanel" aria-label={client.name}>
      <header className="ts-ai-detail-head">
        <ClientLogo client={client} size={36} />
        <h3>{client.name}</h3>
        {client.setups.length > 1 && (
          <div className="ts-segmented" role="radiogroup" aria-label="Set up with">
            {client.setups.map((s) => (
              <button key={s.kind} type="button" role="radio" aria-checked={s.kind === setup.kind} className={s.kind === setup.kind ? "active" : ""} onClick={() => setKind(s.kind)}>
                {s.kind === "command" ? <SquareTerminal size={13} /> : <FileText size={13} />}
                {s.kind === "command" ? "Terminal command" : "Config file"}
              </button>
            ))}
          </div>
        )}
      </header>
      <ol className="ts-ai-steps">
        {setup.steps.map((s) => (
          <li key={s}>{s}</li>
        ))}
      </ol>
      <div className="ts-ai-code">
        <div className="ts-ai-code-head">
          {setup.kind === "command" ? <SquareTerminal size={13} /> : <FileText size={13} />}
          <span className="ts-ai-file">{setup.file ?? (setup.kind === "command" ? "Terminal" : "Configuration")}</span>
          <CopyButton text={setup.text} />
        </div>
        <pre data-language={setup.language}>{setup.text}</pre>
      </div>
    </section>
  );
}

function ConnectAiDialog({ close }: { close: () => void }): JSX.Element {
  const [command, setCommand] = useState("tspice");
  const [selected, setSelected] = useState(() => localStorage.getItem(LAST_CLIENT) ?? "claude-code");
  useEffect(() => {
    void defaultTspiceCommand().then(setCommand);
  }, []);
  const clients = mcpClients(command);
  const client = clients.find((c) => c.id === selected) ?? clients[0];
  const pick = (id: string) => {
    setSelected(id);
    localStorage.setItem(LAST_CLIENT, id);
  };
  return (
    <Dialog title="Connect AI Assistant" onClose={close} width={860} className="ts-ai" footer={<button className="ts-btn primary" onClick={close}>Done</button>}>
      <p className="ts-ai-intro">
        Let an AI assistant open, edit and simulate your circuits through TurboSpice's MCP server. It runs on this computer; nothing is sent anywhere.
      </p>
      <div className="ts-ai-body">
        <div className="ts-ai-clients" role="tablist" aria-orientation="vertical" aria-label="AI assistant">
          {clients.map((c) => (
            // the chosen client takes focus on open (not the command field below)
            <button key={c.id} type="button" role="tab" aria-selected={c.id === client.id} autoFocus={c.id === client.id} className={c.id === client.id ? "active" : ""} onClick={() => pick(c.id)}>
              <ClientLogo client={c} size={26} />
              <span>{c.name}</span>
            </button>
          ))}
        </div>
        {/* keyed so the command/config choice resets per client */}
        <ClientDetail key={client.id} client={client} />
      </div>
      <label className="ts-field ts-ai-command">
        <span title="The bundled command-line tool; the snippets above use this path">TurboSpice command-line tool</span>
        <input className="ts-input mono" value={command} onChange={(e) => setCommand(e.target.value)} aria-label="tspice command" />
      </label>
      {transientPath(command) && (
        <p className="ts-ai-warn">
          <TriangleAlert size={13} /> TurboSpice is running from a temporary location. Move it to Applications first, or this path will stop working.
        </p>
      )}
    </Dialog>
  );
}

export function openConnectAi(): Promise<void> {
  return openModal<void>((close) => <ConnectAiDialog close={() => close()} />);
}
