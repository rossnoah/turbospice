#!/usr/bin/env node
/**
 * Generates src/netlist/spiceCatalog.json from the behavioural spec
 * (re/docs/spec/spec-machine.json).
 *
 * Clean-room: only STRUCTURAL facts are copied (names, aliases, syntax
 * templates, keyword/parameter names, defaults, units, contexts). No
 * `description`, `notes` or `meaning` text is read into the output; our own
 * prose lives in src/netlist/spiceDocText.ts.
 *
 *   node scripts/gen-spice-catalog.mjs [path/to/spec-machine.json] [out.json]
 */
import { readFileSync, writeFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const appDir = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const specPath = resolve(appDir, process.argv[2] ?? "../re/docs/spec/spec-machine.json");
const outPath = resolve(appDir, process.argv[3] ?? "src/netlist/spiceCatalog.json");
const spec = JSON.parse(readFileSync(specPath, "utf8"));

const byName = (a, b) => a.name.localeCompare(b.name);
const str = (v) => (v === null || v === undefined || v === "" ? undefined : String(v));
const IDENT = /^[A-Za-z_][\w]*$/;

/** Our own short kind names for element letters. */
const ELEMENT_KINDS = {
  A: "special function device",
  B: "behavioral source",
  C: "capacitor",
  D: "diode",
  E: "voltage-controlled voltage source",
  F: "current-controlled current source",
  G: "voltage-controlled current source",
  H: "current-controlled voltage source",
  I: "current source",
  J: "JFET",
  K: "mutual inductance",
  L: "inductor",
  M: "MOSFET",
  O: "lossy transmission line",
  Q: "bipolar transistor",
  R: "resistor",
  S: "voltage-controlled switch",
  T: "lossless transmission line",
  U: "uniform RC line",
  V: "voltage source",
  W: "current-controlled switch",
  X: "subcircuit instance",
  Z: "MESFET / IGBT",
  "@": "frequency response analyzer",
  "&": "frequency response probe",
};

/**
 * Normalise a spec keyword token like `loadstate[=<file>]`, `file=`,
 * `savestatetime=<time>` or `AC|DC|OP` into {name, value} entries.
 * value: "none" (bare flag), "optional" (name[=x]) or "required" (name=x).
 */
/** Keywords whose `=value` form is not visible in the spec's syntax templates. */
const KEYWORD_VALUE_OVERRIDES = { ".meas": { from: "required", to: "required" } };

function keywords(cmd, list, syntax) {
  const joined = syntax.join(" ").toLowerCase();
  const out = new Map();
  for (const k of list ?? []) {
    for (const part of String(k.name).split("|")) {
      let name = part.trim();
      let value = "none";
      if (/\[=/.test(name)) {
        value = "optional";
        name = name.replace(/\[=.*$/, "");
      } else if (name.includes("=")) {
        value = "required";
        name = name.replace(/=.*$/, "");
      }
      name = name.toLowerCase();
      if (!/^[a-z_][\w]*:?$/.test(name)) continue; // wildcards like * ? :
      // `AT=<expr>`, `<RISE|FALL|CROSS>=<n>`, `[[VAL]=]<rhs>`
      if (value === "none" && new RegExp(`\\b${name}(?:\\|\\w+)*>?=`).test(joined)) value = "required";
      if (value === "none" && new RegExp(`\\b${name}\\]=`).test(joined)) value = "optional";
      value = KEYWORD_VALUE_OVERRIDES[cmd]?.[name] ?? value;
      if (!out.has(name)) out.set(name, { name, value });
    }
  }
  return [...out.values()].sort(byName);
}

const dotCommands = spec.dot_commands
  .map((c) => ({
    name: c.name.toLowerCase(),
    aliases: (c.aliases ?? []).map((a) => a.toLowerCase()).sort(),
    syntax: c.syntax ?? [],
    keywords: keywords(c.name.toLowerCase(), c.keywords, c.syntax ?? []),
    params: (c.params ?? []).filter((p) => IDENT.test(p.name)).map((p) => ({ name: p.name, default: str(p.default) })),
  }))
  .sort(byName);

const options = spec.options
  .map((o) => ({ name: o.name.toLowerCase(), default: str(o.default), type: o.type, unit: str(o.unit) }))
  .sort(byName);

const fnMap = new Map();
for (const f of spec.functions) {
  if (!IDENT.test(f.name)) continue; // operators like ! and ~
  const e = fnMap.get(f.name) ?? { name: f.name, signatures: [], contexts: [] };
  for (const s of f.signatures ?? []) if (!e.signatures.includes(s)) e.signatures.push(s);
  for (const c of f.contexts ?? []) if (!e.contexts.includes(c)) e.contexts.push(c);
  fnMap.set(f.name, e);
}
const functions = [...fnMap.values()].map((f) => ({ ...f, contexts: f.contexts.sort() })).sort(byName);

const elements = spec.elements
  .filter((e) => ELEMENT_KINDS[e.letter])
  .map((e) => {
    const syntax = e.syntax ?? [];
    const joined = syntax.join(" ").toLowerCase();
    return {
      letter: e.letter,
      kind: ELEMENT_KINDS[e.letter],
      syntax,
      params: (e.instance_params ?? [])
        .filter((p) => IDENT.test(p.name))
        .map((p) => ({
          name: p.name,
          default: str(p.default),
          unit: str(p.unit),
          ...(joined.includes(`${p.name.toLowerCase()}=`) ? {} : { positional: true }),
        })),
      sourceFunctions: (e.source_functions ?? []).map((s) => ({
        name: s.name,
        syntax: s.syntax,
        params: (s.params ?? []).map((p) => p.name).filter((n) => IDENT.test(n)),
      })),
      modelTypes: e.model_types ?? [],
    };
  });

const modelTypes = spec.model_types
  .filter((m) => !m.type.startsWith("_"))
  .map((m) => ({
    type: m.type,
    aliases: m.aliases ?? [],
    letters: m.device_letters ?? [],
    modelCard: m.model_card !== false,
    levels: (m.levels ?? []).map((l) => String(l.level)),
  }))
  .sort((a, b) => a.type.localeCompare(b.type));

const specialVariables = spec.special_variables
  .map((v) => ({ name: v.name, contexts: v.contexts ?? [], value: str(v.value), aliases: v.aliases }))
  .sort(byName);

const catalog = { dotCommands, options, functions, elements, modelTypes, specialVariables };
writeFileSync(outPath, JSON.stringify(catalog, null, 1) + "\n");
console.log(
  `wrote ${outPath}: ${dotCommands.length} commands, ${options.length} options, ${functions.length} functions, ` +
    `${elements.length} elements, ${modelTypes.length} model types`,
);
