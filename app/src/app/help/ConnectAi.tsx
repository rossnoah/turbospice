/**
 * Tools > Connect AI Assistant…: hook an AI assistant up to TurboSpice's MCP
 * server (`tspice mcp`, stdio). Pick a client on the left. Claude Desktop and
 * Codex get an Add button (the app edits their config file, keeping a backup;
 * src-tauri/src/mcp_clients.rs); every client has steps and a command or
 * config snippet to copy.
 */
import { Check, ChevronRight, CircleAlert, Copy, FileText, Plug, SquareTerminal, TriangleAlert } from "lucide-react";
import { useCallback, useEffect, useState, type JSX } from "react";
import { isTauri } from "../../bridge";
import { Dialog, openModal } from "../../ui/modal";
import { CLIENT_LOGOS } from "./clientLogos";
import { defineSettings } from "../../settings/settings";

export type Platform = "mac" | "windows" | "linux";

/** One way to set a client up by hand: a terminal command, or a snippet for its config file. */
export interface McpSetup {
  kind: "command" | "config";
  language: "shell" | "json" | "toml";
  text: string;
  /** The config file the snippet goes in. */
  file?: string;
  steps: string[];
}

/** Whose config file holds the entry (the status the app reads). */
export type ConfigId = "claude-code" | "claude-desktop" | "codex";

export interface McpClient {
  id: string;
  name: string;
  /** Key into CLIENT_LOGOS; clients without a published logo get a plain icon. */
  logo?: string;
  icon?: "terminal" | "plug";
  config?: ConfigId;
  /** TurboSpice can add itself to this client's config. */
  canAdd?: boolean;
  /** What to do after Add. */
  then?: string;
  setups: McpSetup[];
}

const SERVER = "turbospice";
/** The client last picked, shown first next time. */
const lastClient = defineSettings("connectAi", { client: "claude-code" });

/** A path as one shell word (PowerShell or cmd on Windows, a POSIX shell elsewhere). */
function shellWord(s: string, platform: Platform): string {
  if (platform === "windows") return /[\s&()^'"]/.test(s) ? `"${s}"` : s;
  return /^[\w@%+=:,./-]+$/.test(s) ? s : `'${s.replace(/'/g, "'\\''")}'`;
}

/** A path under the user's home folder, written the platform's way. */
function home(rel: string, platform: Platform): string {
  return platform === "windows" ? `%USERPROFILE%\\${rel.replace(/\//g, "\\")}` : `~/${rel}`;
}

/** Setup for the supported MCP clients, for a given command (`tspice`, or an AppImage). */
export function mcpClients(command: string, platform: Platform): McpClient[] {
  const servers = JSON.stringify({ mcpServers: { [SERVER]: { command, args: ["mcp"] } } }, null, 2);
  const toml = `[mcp_servers.${SERVER}]\ncommand = ${JSON.stringify(command)}\nargs = ["mcp"]`;
  const cmd = shellWord(command, platform);
  const desktopFile = platform === "mac" ? "~/Library/Application Support/Claude/claude_desktop_config.json" : "%APPDATA%\\Claude\\claude_desktop_config.json";
  const codexToml: McpSetup = {
    kind: "config",
    language: "toml",
    file: home(".codex/config.toml", platform),
    text: toml,
    steps: ["Open or create the file below.", "Add this table, keeping any other servers."],
  };
  const clients: McpClient[] = [
    {
      id: "claude-code",
      name: "Claude Code",
      logo: "claude",
      config: "claude-code",
      setups: [
        {
          kind: "command",
          language: "shell",
          text: `claude mcp add --scope user ${SERVER} -- ${cmd} mcp`,
          steps: ["Run this in a terminal. It makes TurboSpice available in every project.", "In Claude Code, /mcp shows turbospice once it's connected."],
        },
        {
          kind: "config",
          language: "json",
          file: ".mcp.json in your project's folder",
          text: servers,
          steps: ["Save this as .mcp.json in a project's root folder, to share TurboSpice with that project.", "Claude Code asks you to approve the server the next time it starts there."],
        },
      ],
    },
    {
      id: "claude-desktop",
      name: "Claude Desktop",
      logo: "claude",
      config: "claude-desktop",
      canAdd: true,
      then: platform === "windows" ? "Quit Claude (right-click its icon by the clock, then Quit) and open it again." : "Quit Claude (⌘Q) and open it again.",
      setups: [
        {
          kind: "config",
          language: "json",
          file: desktopFile,
          text: servers,
          steps: [
            "In Claude, open Settings › Developer › Edit Config.",
            "Add the turbospice entry to mcpServers, keeping any servers already there.",
            ...(platform === "windows" ? ["Claude from the Microsoft Store reads a different copy of this file, so prefer the Add button above."] : []),
            "Quit Claude and open it again.",
          ],
        },
      ],
    },
    {
      id: "codex-cli",
      name: "Codex CLI",
      logo: "codex",
      config: "codex",
      canAdd: true,
      then: "Start a new Codex session. /mcp lists turbospice.",
      setups: [
        { kind: "command", language: "shell", text: `codex mcp add ${SERVER} -- ${cmd} mcp`, steps: ["Run this in a terminal.", "Start a new Codex session. /mcp lists turbospice."] },
        { ...codexToml, steps: [...codexToml.steps, "Start a new Codex session."] },
      ],
    },
    {
      id: "codex-app",
      name: "Codex app",
      logo: "codexApp",
      config: "codex",
      canAdd: true,
      then: "Quit the Codex app and open it again. It shares its settings with Codex CLI.",
      setups: [{ ...codexToml, steps: [...codexToml.steps, "Quit the Codex app and open it again. It shares this file with Codex CLI."] }],
    },
    {
      id: "other",
      name: "Other clients",
      icon: "plug",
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
  // Claude Desktop has no Linux release.
  return platform === "linux" ? clients.filter((c) => c.id !== "claude-desktop") : clients;
}

// ---------------------------------------------------------------- the app's side (Tauri)

interface McpCommand {
  os: Platform;
  command: string;
  args: string[];
  version: string | null;
  error: string | null;
  transient: boolean;
}

type EntryState = "missing" | "current" | "outdated";

interface ClientStatus {
  id: ConfigId;
  present: boolean;
  state: EntryState;
  files: string[];
  error: string | null;
}

const browserPlatform = (): Platform => (/Windows/i.test(navigator.userAgent) ? "windows" : /Macintosh/i.test(navigator.userAgent) ? "mac" : "linux");

async function invoke<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  const { invoke } = await import("@tauri-apps/api/core");
  return invoke<T>(cmd, args);
}

/** The command clients run, checked by the app (the browser dev build guesses). */
async function resolveCommand(): Promise<McpCommand> {
  if (!isTauri) return { os: browserPlatform(), command: "tspice", args: ["mcp"], version: null, error: null, transient: false };
  return invoke<McpCommand>("mcp_command");
}

/** A path that won't last: the app was run from Downloads, a disk image or macOS's quarantine copy. */
export function transientPath(command: string): boolean {
  return /\/Downloads\/|^\/Volumes\/|\/AppTranslocation\/|\/tmp\/\.mount_/.test(command.replace(/\\/g, "/"));
}

// ---------------------------------------------------------------- UI

function ClientLogo({ client, size }: { client: McpClient; size: number }): JSX.Element {
  const logo = client.logo ? CLIENT_LOGOS[client.logo] : undefined;
  const Fallback = client.icon === "plug" ? Plug : SquareTerminal;
  return (
    <span className="ts-ai-logo" style={{ width: size, height: size, background: logo?.hex }} data-plain={logo ? undefined : ""} aria-hidden="true">
      {logo ? (
        <svg viewBox="0 0 24 24" width={size * (logo.full ? 1 : 0.62)} height={size * (logo.full ? 1 : 0.62)}>
          {Array.isArray(logo.fill) && (
            <defs>
              <linearGradient id={`ts-ai-grad-${client.logo}`} gradientUnits="userSpaceOnUse" x1="12" x2="12" y1="3" y2="21">
                {logo.fill.map((c, i, all) => (
                  <stop key={c} offset={i / (all.length - 1)} stopColor={c} />
                ))}
              </linearGradient>
            </defs>
          )}
          <path d={logo.path} fill={Array.isArray(logo.fill) ? `url(#ts-ai-grad-${client.logo})` : (logo.fill ?? "#fff")} fillRule={logo.evenodd ? "evenodd" : undefined} />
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

const STATE_LABEL: Record<EntryState, string> = { current: "Connected", outdated: "Needs updating", missing: "Not set up" };

function StatusPill({ status }: { status: ClientStatus | undefined }): JSX.Element | null {
  if (!status) return null;
  const label = !status.present && status.state === "missing" ? "Not installed" : STATE_LABEL[status.state];
  return (
    <span className="ts-ai-pill" data-state={status.present || status.state !== "missing" ? status.state : "absent"}>
      {status.state === "current" ? <Check size={12} /> : status.state === "outdated" ? <CircleAlert size={12} /> : null}
      {label}
    </span>
  );
}

function ManualSetup({ client }: { client: McpClient }): JSX.Element {
  const [kind, setKind] = useState<McpSetup["kind"]>(client.setups[0].kind);
  const setup = client.setups.find((s) => s.kind === kind) ?? client.setups[0];
  return (
    <div className="ts-ai-manual">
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
    </div>
  );
}

function AddPanel({ client, status, command, onChanged }: { client: McpClient; status: ClientStatus | undefined; command: string; onChanged: () => void }): JSX.Element {
  const [busy, setBusy] = useState(false);
  const [done, setDone] = useState<"added" | "removed" | null>(null);
  const [error, setError] = useState<string | null>(null);
  const set = async (add: boolean) => {
    setBusy(true);
    setError(null);
    try {
      await invoke<string[]>("mcp_client_set", { client: client.config, command, add });
      setDone(add ? "added" : "removed");
      onChanged();
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(false);
    }
  };
  const state = status?.state ?? "missing";
  const where = client.config === "codex" ? "Codex" : client.name;
  // Claude Desktop makes its config folder on first launch; Codex's is created here if need be.
  if (client.config === "claude-desktop" && status && !status.present && state === "missing")
    return (
      <div className="ts-ai-add">
        <button className="ts-btn primary ts-ai-add-btn" disabled>
          Add TurboSpice to {where}
        </button>
        <p className="ts-ai-then">Install Claude Desktop and open it once, then come back here.</p>
      </div>
    );
  return (
    <div className="ts-ai-add">
      {state === "current" ? (
        <p className="ts-ai-added">
          <Check size={14} /> TurboSpice is set up in {where}.
        </p>
      ) : (
        <button className="ts-btn primary ts-ai-add-btn" disabled={busy} onClick={() => void set(true)}>
          {state === "outdated" ? `Update TurboSpice in ${where}` : `Add TurboSpice to ${where}`}
        </button>
      )}
      {done === "added" && client.then && <p className="ts-ai-then">Next: {client.then}</p>}
      {done === "removed" && <p className="ts-ai-then">Removed. Restart {where} to finish.</p>}
      {state === "outdated" && !done && <p className="ts-ai-then">{where} runs TurboSpice from another location. Update it to use this copy.</p>}
      {error && (
        <p className="ts-ai-error">
          <TriangleAlert size={13} /> {error}
        </p>
      )}
      {status && status.files.length > 0 && (
        <p className="ts-ai-files" title={status.files.join("\n")}>
          {status.files.length > 1 ? "Files" : "File"}: {status.files.join(", ")}
          {state !== "missing" && (
            <>
              {" · "}
              <button className="ts-linkbtn" disabled={busy} onClick={() => void set(false)}>
                Remove
              </button>
            </>
          )}
        </p>
      )}
    </div>
  );
}

function ClientDetail({ client, status, command, live, onChanged }: { client: McpClient; status: ClientStatus | undefined; command: string; live: boolean; onChanged: () => void }): JSX.Element {
  const add = client.canAdd && live;
  return (
    <section className="ts-ai-detail" data-client={client.id} role="tabpanel" aria-label={client.name}>
      <header className="ts-ai-detail-head">
        <ClientLogo client={client} size={36} />
        <h3>{client.name}</h3>
        <StatusPill status={status} />
      </header>
      {status?.error && (
        <p className="ts-ai-error">
          <TriangleAlert size={13} /> {status.error}
        </p>
      )}
      {add ? (
        <>
          <AddPanel client={client} status={status} command={command} onChanged={onChanged} />
          <details className="ts-ai-byhand">
            <summary>
              <ChevronRight size={13} /> Set it up by hand instead
            </summary>
            <ManualSetup client={client} />
          </details>
        </>
      ) : (
        <ManualSetup client={client} />
      )}
    </section>
  );
}

function ConnectAiDialog({ close }: { close: () => void }): JSX.Element {
  const [resolved, setResolved] = useState<McpCommand | null>(null);
  const [statuses, setStatuses] = useState<ClientStatus[]>([]);
  const [selected, setSelected] = useState(() => lastClient.get().client);
  const command = resolved?.command ?? "tspice";
  const platform = resolved?.os ?? browserPlatform();

  const refresh = useCallback(() => {
    if (!isTauri || !resolved) return;
    void invoke<ClientStatus[]>("mcp_client_status", { command: resolved.command }).then(setStatuses, () => setStatuses([]));
  }, [resolved]);
  useEffect(() => {
    void resolveCommand().then(setResolved, (e) => setResolved({ os: browserPlatform(), command: "tspice", args: ["mcp"], version: null, error: String(e), transient: false }));
  }, []);
  useEffect(refresh, [refresh]);

  const clients = mcpClients(command, platform);
  const client = clients.find((c) => c.id === selected) ?? clients[0];
  const statusOf = (c: McpClient) => statuses.find((s) => s.id === c.config);
  const pick = (id: string) => {
    setSelected(id);
    lastClient.set({ client: id });
  };
  const transient = resolved?.transient ?? transientPath(command);
  return (
    <Dialog title="Connect AI Assistant" onClose={close} width={860} className="ts-ai" footer={<button className="ts-btn primary" onClick={close}>Done</button>}>
      <p className="ts-ai-intro">
        Let an AI assistant open, edit and simulate your circuits through TurboSpice's MCP server.
      </p>
      <div className="ts-ai-body">
        <div className="ts-ai-clients" role="tablist" aria-orientation="vertical" aria-label="AI assistant">
          {clients.map((c) => {
            const st = statusOf(c)?.state;
            return (
              // the chosen client takes focus on open
              <button key={c.id} type="button" role="tab" aria-selected={c.id === client.id} autoFocus={c.id === client.id} className={c.id === client.id ? "active" : ""} onClick={() => pick(c.id)}>
                <ClientLogo client={c} size={26} />
                <span>{c.name}</span>
                {st === "current" && <Check size={14} className="ts-ai-tick" aria-label="Connected" />}
                {st === "outdated" && <CircleAlert size={14} className="ts-ai-tick outdated" aria-label="Needs updating" />}
              </button>
            );
          })}
        </div>
        {/* keyed so the manual setup's command/config choice resets per client */}
        <ClientDetail key={client.id} client={client} status={statusOf(client)} command={command} live={isTauri && !!resolved && !resolved.error} onChanged={refresh} />
      </div>
      <div className="ts-ai-cmdline">
        <span className="ts-ai-cmdlabel">Clients run</span>
        <code title={command}>
          {shellWord(command, platform)} mcp
        </code>
        {resolved?.version && (
          <span className="ts-ai-ok">
            <Check size={13} /> responds (tspice {resolved.version})
          </span>
        )}
        {resolved?.error && (
          <span className="ts-ai-bad">
            <TriangleAlert size={13} /> {resolved.error}
          </span>
        )}
      </div>
      {transient && (
        <p className="ts-ai-warn">
          <TriangleAlert size={13} /> TurboSpice is running from a temporary location. {platform === "linux" ? "Keep the AppImage somewhere permanent first" : "Move it to Applications first"}, or this path will stop working.
        </p>
      )}
    </Dialog>
  );
}

export function openConnectAi(): Promise<void> {
  return openModal<void>((close) => <ConnectAiDialog close={() => close()} />);
}
