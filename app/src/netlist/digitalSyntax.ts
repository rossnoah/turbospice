/**
 * `.digital` ... `.enddigital` blocks (TurboSpice's event-driven logic, our
 * own syntax: docs/spec/digital.md): the primitives, their pins and
 * parameters, for the netlist editor's highlighting, completion and hover.
 *
 * Pure module (no DOM).
 */
import type { Text } from "@codemirror/state";

export interface DigitalPrimitive {
  name: string;
  aliases?: string[];
  /** Pins in order, outputs first (`[x]` optional, `[w]` a bus). */
  pins: string;
  text: string;
  /** Instance parameters besides the timing ones every primitive takes. */
  params?: string[];
  /** Position (0-based, among the pins) of the analog node of a bridge. */
  analogPin?: number;
}

const GATE = "Any number of inputs; a bus pin adds all its bits.";

export const DIGITAL_PRIMITIVES: DigitalPrimitive[] = [
  { name: "buf", pins: "y a", text: "Buffer: y = a." },
  { name: "inv", aliases: ["not"], pins: "y a", text: "Inverter: y = not a." },
  { name: "and", pins: "y a b ...", text: `AND gate. ${GATE}` },
  { name: "nand", pins: "y a b ...", text: `NAND gate. ${GATE}` },
  { name: "or", pins: "y a b ...", text: `OR gate. ${GATE}` },
  { name: "nor", pins: "y a b ...", text: `NOR gate. ${GATE}` },
  { name: "xor", pins: "y a b ...", text: `XOR gate (odd parity). ${GATE}` },
  { name: "xnor", pins: "y a b ...", text: `XNOR gate (even parity). ${GATE}` },
  { name: "tbuf", pins: "y a en", text: "Tri-state buffer: y = a while en = 1, Z while en = 0, X while en is X." },
  { name: "mux", pins: "y[w] sel[k] d0[w] ... d(2^k-1)[w]", text: "Multiplexer: y = d[sel]. With an unknown select, a bit is known only where every data word agrees." },
  { name: "dff", pins: "q qb d clk [rst] [set]", text: "Rising-edge D flip-flop with optional asynchronous, active-high reset and set.", params: ["ic"] },
  { name: "tff", pins: "q qb t clk [rst] [set]", text: "Toggle flip-flop: q toggles on a rising clk edge while t = 1.", params: ["ic"] },
  { name: "jkff", pins: "q qb j k clk [rst] [set]", text: "Rising-edge JK flip-flop.", params: ["ic"] },
  { name: "dlatch", aliases: ["latch"], pins: "q qb d en [rst] [set]", text: "D latch, transparent while en = 1.", params: ["ic"] },
  { name: "counter", pins: "q[w] clk [rst] [en] [up]", text: "Binary counter of rising clk edges, modulo `modulus` (default 2^w); counts down while up = 0.", params: ["modulus", "ic"] },
  { name: "shift", pins: "q[w] clk d [rst]", text: "Shift register: on a rising clk edge bit 0 takes d and bit i takes bit i-1.", params: ["ic"] },
  { name: "cmp", pins: "y a[w] b[w2]", text: "Unsigned magnitude comparator: y = (a op b).", params: ["op"] },
  { name: "const", pins: "y[w]", text: "Constant word: value=<integer>, value=x or value=z.", params: ["value"] },
  { name: "ram", pins: "dout[w] addr[k] din[w] we clk", text: "RAM: writes din on the rising clk edge while we = 1, reads asynchronously; k <= 16.", params: ["data", "ic"] },
  { name: "rom", pins: "dout[w] addr[k]", text: "ROM: data=w0,w1,... (decimal, 0x.., 0b..; commas or spaces, never `;`, which starts a comment).", params: ["data", "ic"] },
  { name: "clock", pins: "y", text: "Clock: low until `delay`, then high for duty*period at the start of each period.", params: ["period", "duty", "delay"] },
  { name: "a2d", pins: "y node", text: "Analog to digital bridge: y goes to 1 when the node rises above vih and to 0 when it falls below vil. The crossing is located to ttol and posted at its interpolated time.", analogPin: 1 },
  { name: "adc", pins: "q[w] node [clk]", text: "ADC: quantizes the node voltage to (v - voffset)/vlsb, continuously (every code boundary located like a2d) or on the rising clk edge.", analogPin: 1 },
  { name: "d2a", pins: "node a", text: "Digital to analog bridge: drives the node to vol (0) or voh (1) behind rout, with trise/tfall ramps; X drives the midpoint, Z switches to rz.", analogPin: 0 },
  { name: "dac", pins: "node d[w]", text: "DAC: drives the node to voffset + code*vlsb behind rout (mid-scale if any bit is X or Z).", analogPin: 0 },
  { name: "block", pins: "<pins in port order>", text: "User block (the `blocks` build feature): type=<block type>.", params: ["type"] },
];

/** Logic model (`.model <name> logic`) and per-instance bridge/timing parameters. */
export const DIGITAL_PARAMS: Record<string, string> = {
  vol: "Output low level (d2a) and bottom of the adc/dac scale; default 0 V.",
  voh: "Output high level (d2a) and top of the adc/dac scale; default 1 V.",
  vth: "Input threshold (sets vil and vih); default (vol+voh)/2.",
  vil: "Input falls to 0 below this voltage (hysteresis).",
  vih: "Input rises to 1 above this voltage (hysteresis).",
  xband: "1: the band between vil and vih reads as X instead of holding.",
  rout: "Output resistance of d2a/dac; default 1 ohm.",
  rz: "Output resistance while the input is Z (tri-state); default 1 Gohm.",
  trise: "Output rise time (0: an ideal step); default 1 ns.",
  tfall: "Output fall time; default trise.",
  ttol: "How closely an input threshold crossing is located in time; default max(1 ns, Tstop*1e-6).",
  vlsb: "adc/dac volts per code; default (voh-vol)/2^bits.",
  voffset: "adc/dac voltage of code 0; default vol.",
  signed: "1: two's complement codes.",
  tpd: "Propagation delay (both edges).",
  tplh: "Propagation delay to 1.",
  tphl: "Propagation delay to 0.",
  model: "The logic model (`.model <name> logic`) this instance uses; default: a model called `default`.",
  ic: "Initial state (default 0; ic=x starts unknown).",
  modulus: "Counter modulus (an integer, default 2^w).",
  op: "Comparison: lt (default), le, eq, ne, gt, ge.",
  value: "The constant: an integer, x or z.",
  data: "Initial words: decimal, 0x.., 0b.., separated by commas or spaces.",
  period: "Clock period.",
  duty: "Clock duty cycle (0.5).",
  delay: "Time the clock stays low before its first rising edge.",
  type: "The block type.",
};

const byName = new Map<string, DigitalPrimitive>();
for (const p of DIGITAL_PRIMITIVES) for (const n of [p.name, ...(p.aliases ?? [])]) byName.set(n, p);

export function digitalPrimitive(word: string): DigitalPrimitive | undefined {
  return byName.get(word.toLowerCase());
}

/** Docs for `.digital` / `.enddigital` (not in LTspice's catalog). */
export const DIGITAL_COMMAND_DOCS: Record<string, { syntax: string[]; text: string }> = {
  ".digital": {
    syntax: [".digital", "<name> <primitive> <pin> ... [<param>=<value> ...]", ".model <name> logic [<param>=<value> ...]", ".enddigital"],
    text: "TurboSpice extension (not LTspice): event-driven 4-state logic (0, 1, X, Z). Digital nets are their own namespace; a2d/adc/d2a/dac bridges connect them to analog nodes. Buses: q[3:0] stands for q[3] q[2] q[1] q[0]. Results: D(net) change lists, plotted as logic traces.",
  },
  ".enddigital": { syntax: [".enddigital"], text: "Ends a .digital block." },
};

/**
 * True if `pos` is inside a `.digital` block (after a `.digital` line and
 * before its `.enddigital`).
 */
export function inDigitalBlock(doc: Text, pos: number): boolean {
  const at = doc.lineAt(pos).number;
  for (let n = at - 1; n >= 1; n--) {
    const t = doc.line(n).text.trim().toLowerCase();
    if (t.startsWith(".enddigital")) return false;
    if (/^\.digital\b/.test(t)) return true;
    // a few hundred lines is plenty; blocks are small
    if (at - n > 2000) return false;
  }
  return false;
}
