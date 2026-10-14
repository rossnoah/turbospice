// @vitest-environment jsdom
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { attachTouchGestures, type TouchGestureHandlers } from "./touchGestures";

/** A pointer event with the fields the gesture layer reads (jsdom has no PointerEvent constructor). */
function pe(type: string, id: number, x: number, y: number, pointerType = "touch"): PointerEvent {
  const e = new Event(type, { bubbles: true, cancelable: true }) as PointerEvent;
  Object.defineProperties(e, { pointerId: { value: id }, clientX: { value: x }, clientY: { value: y }, pointerType: { value: pointerType } });
  return e;
}

describe("touch gestures", () => {
  let el: HTMLDivElement;
  let log: string[];
  let pinches: { scale: number; dx: number }[];
  let detach: () => void;
  beforeEach(() => {
    vi.useFakeTimers();
    el = document.createElement("div");
    document.body.appendChild(el);
    log = [];
    pinches = [];
    const h: TouchGestureHandlers = {
      down: () => void log.push("down"),
      move: () => void log.push("move"),
      up: () => void log.push("up"),
      cancel: () => void log.push("cancel"),
      pinch: (_c, scale, dx) => void pinches.push({ scale, dx }),
      longPress: () => void log.push("longPress"),
      doubleTap: () => void log.push("doubleTap"),
    };
    detach = attachTouchGestures(el, h);
  });
  afterEach(() => {
    detach();
    el.remove();
    vi.useRealTimers();
  });
  const fire = (type: string, id: number, x: number, y: number, kind?: string) => el.dispatchEvent(pe(type, id, x, y, kind));

  it("a tap is a down and an up, delivered when the finger lifts", () => {
    fire("pointerdown", 1, 10, 10);
    expect(log).toEqual([]);
    fire("pointerup", 1, 11, 10);
    expect(log).toEqual(["down", "up"]);
  });

  it("a drag starts once the finger has moved past the slop", () => {
    fire("pointerdown", 1, 10, 10);
    fire("pointermove", 1, 13, 10);
    expect(log).toEqual([]);
    fire("pointermove", 1, 40, 10);
    fire("pointermove", 1, 60, 10);
    fire("pointerup", 1, 60, 10);
    expect(log).toEqual(["down", "move", "move", "up"]);
  });

  it("a second finger turns a drag into a pinch, cancelling the drag", () => {
    fire("pointerdown", 1, 100, 100);
    fire("pointermove", 1, 130, 100);
    fire("pointerdown", 2, 200, 100);
    fire("pointermove", 2, 260, 100);
    fire("pointerup", 1, 130, 100);
    fire("pointerup", 2, 260, 100);
    expect(log).toEqual(["down", "move", "cancel"]);
    expect(pinches).toHaveLength(1);
    expect(pinches[0].scale).toBeCloseTo(130 / 70);
    expect(pinches[0].dx).toBeCloseTo(30);
  });

  it("holding still opens the menu, and nothing else happens on lift", () => {
    fire("pointerdown", 1, 10, 10);
    vi.advanceTimersByTime(600);
    fire("pointerup", 1, 10, 10);
    expect(log).toEqual(["longPress"]);
  });

  it("two quick taps in one place are a double tap", () => {
    fire("pointerdown", 1, 10, 10);
    fire("pointerup", 1, 10, 10);
    fire("pointerdown", 2, 14, 12);
    fire("pointerup", 2, 14, 12);
    expect(log).toEqual(["down", "up", "doubleTap"]);
  });

  it("mouse events pass through untouched", () => {
    fire("pointerdown", 1, 10, 10, "mouse");
    fire("pointerup", 1, 10, 10, "mouse");
    expect(log).toEqual([]);
  });
});
