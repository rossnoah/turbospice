// @vitest-environment jsdom
import { describe, expect, it } from "vitest";
import { buildPdf } from "../printPdf";
import { mcpClients, transientPath, type Platform } from "./ConnectAi";
import { exampleEntries, exampleSource, ltspiceExamplesDir } from "./Examples";
import { findTopic, helpTopics, searchTopics, topicForDialog, topicForDirective } from "./topics";

describe("help topics", () => {
  it("has our guide and one topic per directive", () => {
    expect(findTopic("start")).toBeTruthy();
    expect(findTopic("dot:.tran")?.body.join(" ")).toMatch(/\.tran/);
    expect(helpTopics().filter((t) => t.group === "Directives").length).toBeGreaterThan(20);
  });

  it("finds the topic for the directive under focus", () => {
    expect(topicForDirective(".tran 1m")?.id).toBe("dot:.tran");
    expect(topicForDirective("!.MEAS TRAN x MAX V(out)")?.id).toBe("dot:.meas");
    expect(topicForDirective("R1 a b 1k")).toBeUndefined();
  });

  it("finds the topic for an open dialog", () => {
    expect(topicForDialog("Settings")?.id).toBe("settings");
    expect(topicForDialog("Print – amp.asc")?.id).toBe("printing");
  });

  it("searches topics", () => {
    expect(searchTopics("probe").map((t) => t.id)).toContain("probing");
  });
});

describe("AI assistant setup", () => {
  const bin = "/Applications/TurboSpice.app/Contents/MacOS/tspice";
  const win = "C:\\Users\\Ada Lovelace\\AppData\\Local\\TurboSpice\\tspice.exe";
  const setup = (id: string, kind: "command" | "config", platform: Platform = "mac", cmd = bin) =>
    mcpClients(cmd, platform)
      .find((c) => c.id === id)
      ?.setups.find((s) => s.kind === kind)?.text ?? "";

  it("covers Claude Code, Claude Desktop, Codex and any other client", () => {
    expect(mcpClients(bin, "mac").map((c) => c.id)).toEqual(["claude-code", "claude-desktop", "codex-cli", "codex-app", "other"]);
    for (const c of mcpClients(bin, "mac")) expect(c.setups.length).toBeGreaterThan(0);
    // Claude Desktop has no Linux release.
    expect(mcpClients("/usr/bin/tspice", "linux").map((c) => c.id)).not.toContain("claude-desktop");
  });

  it("adds itself only where the config file is safe to edit", () => {
    const add = mcpClients(bin, "mac").filter((c) => c.canAdd).map((c) => c.id);
    expect(add).toEqual(["claude-desktop", "codex-cli", "codex-app"]);
  });

  it("writes valid configs pointing at the command", () => {
    expect(JSON.parse(setup("claude-desktop", "config")).mcpServers.turbospice).toEqual({ command: bin, args: ["mcp"] });
    expect(setup("codex-cli", "config")).toBe(`[mcp_servers.turbospice]\ncommand = "${bin}"\nargs = ["mcp"]`);
    // Windows paths survive JSON and TOML escaping.
    expect(JSON.parse(setup("other", "config", "windows", win)).mcpServers.turbospice.command).toBe(win);
    expect(setup("codex-app", "config", "windows", win)).toContain(`command = ${JSON.stringify(win)}`);
  });

  it("quotes paths in terminal commands for each platform", () => {
    expect(setup("claude-code", "command")).toBe(`claude mcp add --scope user turbospice -- ${bin} mcp`);
    expect(setup("codex-cli", "command", "mac", "/Apps/Turbo Spice/tspice")).toBe("codex mcp add turbospice -- '/Apps/Turbo Spice/tspice' mcp");
    expect(setup("claude-code", "command", "windows", win)).toBe(`claude mcp add --scope user turbospice -- "${win}" mcp`);
    expect(setup("codex-cli", "command", "linux", "/home/a/Apps/TurboSpice.AppImage")).toBe("codex mcp add turbospice -- /home/a/Apps/TurboSpice.AppImage mcp");
  });

  it("names each platform's config files", () => {
    const file = (p: Platform) => mcpClients(bin, p).find((c) => c.id === "claude-desktop")?.setups[0].file;
    expect(file("mac")).toBe("~/Library/Application Support/Claude/claude_desktop_config.json");
    expect(file("windows")).toBe("%APPDATA%\\Claude\\claude_desktop_config.json");
    expect(mcpClients(win, "windows").find((c) => c.id === "codex-cli")?.setups[1].file).toBe("%USERPROFILE%\\.codex\\config.toml");
  });

  it("flags a command in a temporary location", () => {
    expect(transientPath("/Users/me/Downloads/TurboSpice.app/Contents/MacOS/tspice")).toBe(true);
    expect(transientPath("/tmp/.mount_TurboSabc/usr/bin/tspice")).toBe(true);
    expect(transientPath(bin)).toBe(false);
    expect(transientPath(win)).toBe(false);
  });
});

describe("examples", () => {
  it("bundles our example circuits with an index", () => {
    const e = exampleEntries();
    expect(e.length).toBeGreaterThanOrEqual(6);
    for (const x of e) expect(exampleSource(x.file)).toMatch(/^Version 4/);
  });

  it("looks for LTspice's examples next to its library", () => {
    expect(ltspiceExamplesDir("/opt/LTspice/lib")).toBe("/opt/LTspice/examples");
    expect(ltspiceExamplesDir("/opt/LTspice/lib/sym")).toBe("/opt/LTspice/examples");
    expect(ltspiceExamplesDir("")).toBeNull();
  });
});

describe("PDF writer", () => {
  it("writes one page per image with a valid xref", () => {
    const jpeg = new Uint8Array([0xff, 0xd8, 0xff, 0xd9]);
    const pdf = buildPdf([{ jpeg, width: 400, height: 300 }], { pageWidth: 792, pageHeight: 612, title: "amp (1)" });
    const text = new TextDecoder("latin1").decode(pdf);
    expect(text.startsWith("%PDF-1.4")).toBe(true);
    expect(text).toContain("/Count 1");
    expect(text).toContain("/MediaBox [0 0 792 612]");
    expect(text).toContain("/Title (amp \\(1\\))");
    expect(text.trimEnd().endsWith("%%EOF")).toBe(true);
    // The xref offsets point at the objects.
    const xref = Number(/startxref\n(\d+)/.exec(text)![1]);
    const bytes = new TextDecoder("latin1").decode(pdf.slice(xref, xref + 4));
    expect(bytes).toBe("xref");
    const first = /0000000000 65535 f \n(\d{10})/.exec(text)![1];
    expect(new TextDecoder("latin1").decode(pdf.slice(Number(first), Number(first) + 7))).toBe("1 0 obj");
    // Fits the image inside the margins, centred, keeping the aspect ratio.
    expect(text).toMatch(/q 736 0 0 552 28 30 cm \/Im0 Do Q/);
  });

  it("writes several pages", () => {
    const jpeg = new Uint8Array([0xff, 0xd8, 0xff, 0xd9]);
    const pdf = buildPdf(
      [
        { jpeg, width: 100, height: 100 },
        { jpeg, width: 100, height: 100 },
      ],
      { pageWidth: 612, pageHeight: 792 },
    );
    expect(new TextDecoder("latin1").decode(pdf)).toContain("/Count 2");
  });
});
