// Synthetic mouse input for driving the real desktop app in screenshots and
// smoke tests (macOS; the calling terminal needs Accessibility permission).
// Coordinates are in points relative to the top-left of the app window
// (the first on-screen window whose owner name contains "turbo").
//
//   swift scripts/mac-input.swift click 400 300 [cmd|ctrl|alt|shift ...]
//   swift scripts/mac-input.swift rclick 400 300
//   swift scripts/mac-input.swift dclick 400 300
//   swift scripts/mac-input.swift drag 100 100 300 200
//   swift scripts/mac-input.swift move 400 300
//   swift scripts/mac-input.swift scroll 400 300 -3
//   swift scripts/mac-input.swift bounds
import CoreGraphics
import Foundation

func windowOrigin() -> CGPoint {
  let info = CGWindowListCopyWindowInfo([.optionOnScreenOnly, .excludeDesktopElements], kCGNullWindowID) as? [[String: Any]] ?? []
  for w in info {
    let owner = (w[kCGWindowOwnerName as String] as? String ?? "").lowercased()
    let layer = w[kCGWindowLayer as String] as? Int ?? 0
    if owner.contains("turbo") && layer == 0, let b = w[kCGWindowBounds as String] as? [String: CGFloat] {
      return CGPoint(x: b["X"] ?? 0, y: b["Y"] ?? 0)
    }
  }
  fputs("no turbo-spice window\n", stderr)
  exit(1)
}

let args = Array(CommandLine.arguments.dropFirst())
guard let cmd = args.first else { exit(2) }
let o = windowOrigin()
func pt(_ i: Int) -> CGPoint { CGPoint(x: o.x + CGFloat(Double(args[i])!), y: o.y + CGFloat(Double(args[i + 1])!)) }
func flags(from i: Int) -> CGEventFlags {
  var f: CGEventFlags = []
  for a in args.dropFirst(i) {
    switch a {
    case "cmd": f.insert(.maskCommand)
    case "ctrl": f.insert(.maskControl)
    case "alt": f.insert(.maskAlternate)
    case "shift": f.insert(.maskShift)
    default: break
    }
  }
  return f
}
func post(_ t: CGEventType, _ p: CGPoint, _ b: CGMouseButton = .left, _ f: CGEventFlags = [], clicks: Int64 = 1) {
  let e = CGEvent(mouseEventSource: nil, mouseType: t, mouseCursorPosition: p, mouseButton: b)!
  e.flags = f
  e.setIntegerValueField(.mouseEventClickState, value: clicks)
  e.post(tap: .cghidEventTap)
  usleep(30_000)
}

switch cmd {
case "bounds":
  print(o.x, o.y)
case "move":
  post(.mouseMoved, pt(1))
case "click":
  let p = pt(1), f = flags(from: 3)
  post(.mouseMoved, p)
  post(.leftMouseDown, p, .left, f)
  post(.leftMouseUp, p, .left, f)
case "dclick":
  let p = pt(1)
  post(.mouseMoved, p)
  post(.leftMouseDown, p); post(.leftMouseUp, p)
  post(.leftMouseDown, p, .left, [], clicks: 2); post(.leftMouseUp, p, .left, [], clicks: 2)
case "rclick":
  let p = pt(1), f = flags(from: 3)
  post(.mouseMoved, p)
  post(.rightMouseDown, p, .right, f)
  post(.rightMouseUp, p, .right, f)
case "drag":
  let a = pt(1), b = pt(3), f = flags(from: 5)
  post(.mouseMoved, a)
  post(.leftMouseDown, a, .left, f)
  for k in 1...12 {
    let t = CGFloat(k) / 12
    post(.leftMouseDragged, CGPoint(x: a.x + (b.x - a.x) * t, y: a.y + (b.y - a.y) * t), .left, f)
  }
  post(.leftMouseUp, b, .left, f)
case "scroll":
  let p = pt(1)
  post(.mouseMoved, p)
  let e = CGEvent(scrollWheelEvent2Source: nil, units: .line, wheelCount: 1, wheel1: Int32(args[3])!, wheel2: 0, wheel3: 0)!
  e.location = p
  e.post(tap: .cghidEventTap)
default:
  exit(2)
}
