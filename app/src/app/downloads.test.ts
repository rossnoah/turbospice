import { describe, expect, it } from "vitest";
import { detectOs, installerUrl, primaryInstaller } from "./downloads";

describe("desktop downloads", () => {
  it("recognises the visitor's desktop system", () => {
    expect(detectOs("Mozilla/5.0 (Windows NT 10.0; Win64; x64)", 0)).toBe("windows");
    expect(detectOs("Mozilla/5.0 (X11; Linux x86_64)", 0)).toBe("linux");
    expect(detectOs("Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7)", 0)).toBe("mac");
  });

  it("offers no system on phones and tablets", () => {
    expect(detectOs("Mozilla/5.0 (Linux; Android 14)", 5)).toBeNull();
    expect(detectOs("Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X)", 5)).toBeNull();
    // iPadOS says it's a Mac; its touch screen gives it away.
    expect(detectOs("Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7)", 5)).toBeNull();
  });

  it("puts the visitor's installer first, macOS when unknown", () => {
    expect(installerUrl(primaryInstaller("windows"))).toMatch(/latest\/TurboSpice-windows-x64-setup\.exe$/);
    expect(installerUrl(primaryInstaller("linux"))).toMatch(/latest\/TurboSpice-linux-x86_64\.AppImage$/);
    expect(installerUrl(primaryInstaller(null))).toMatch(/latest\/TurboSpice-mac\.dmg$/);
  });
});
