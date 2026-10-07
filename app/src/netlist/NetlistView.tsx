import { useEffect, useRef } from "react";
import type { NetlistController } from "./NetlistController";

/** Hosts the controller's persistent CodeMirror view (state survives tab switches). */
export function NetlistView({ doc }: { doc: NetlistController }) {
  const host = useRef<HTMLDivElement>(null);
  useEffect(() => {
    const el = host.current;
    if (!el) return;
    el.appendChild(doc.view.dom);
    doc.view.requestMeasure();
    return () => {
      if (doc.view.dom.parentElement === el) el.removeChild(doc.view.dom);
    };
  }, [doc]);
  return <div className="ts-netlist" ref={host} />;
}
