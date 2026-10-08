// @vitest-environment jsdom
import { describe, expect, it } from "vitest";
import { buildPdf } from "../printPdf";
import { mcpConfigs } from "./ConnectAi";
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
  it("generates a config for each client", () => {
    const c = mcpConfigs("/Applications/TurboSpice.app/Contents/MacOS/tspice", "mac");
    expect(c.map((x) => x.id)).toEqual(["claude-desktop", "claude-code", "cursor", "vscode"]);
    const desktop = JSON.parse(c[0].text);
    expect(desktop.mcpServers.turbospice).toEqual({ command: "/Applications/TurboSpice.app/Contents/MacOS/tspice", args: ["mcp"] });
    expect(c[1].text).toBe("claude mcp add turbospice -- /Applications/TurboSpice.app/Contents/MacOS/tspice mcp");
    expect(JSON.parse(c[3].text).servers.turbospice.type).toBe("stdio");
    expect(mcpConfigs("C:\\Program Files\\TurboSpice\\tspice.exe", "windows")[1].text).toContain('-- "C:\\Program Files\\TurboSpice\\tspice.exe" mcp');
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
