// The inputs of scripts/gen-licenses.mjs, hashed, so src/about/credits.test.ts
// can tell when the generated credits are stale.
import { createHash } from "node:crypto";
import { readdirSync, readFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

export const root = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
export const noticesDir = join(root, "third_party/notices");

export function inputsHash() {
  const h = createHash("sha256");
  for (const f of ["Cargo.lock", "app/src-tauri/Cargo.lock", "app/pnpm-lock.yaml"]) h.update(readFileSync(join(root, f)));
  for (const f of readdirSync(noticesDir).sort()) h.update(f).update(readFileSync(join(noticesDir, f)));
  return h.digest("hex").slice(0, 16);
}
