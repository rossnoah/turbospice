// Print the CGWindowID of the first on-screen window owned by a process whose
// name contains the given string (default "turbo"). Used with
// `screencapture -l <id>` to screenshot the real desktop app window only.
//   swift scripts/window-id.swift turbo-spice
import CoreGraphics
import Foundation

let needle = (CommandLine.arguments.count > 1 ? CommandLine.arguments[1] : "turbo").lowercased()
let info = CGWindowListCopyWindowInfo([.optionOnScreenOnly, .excludeDesktopElements], kCGNullWindowID) as? [[String: Any]] ?? []
for w in info {
  let owner = (w[kCGWindowOwnerName as String] as? String ?? "").lowercased()
  let layer = w[kCGWindowLayer as String] as? Int ?? 0
  if owner.contains(needle) && layer == 0, let id = w[kCGWindowNumber as String] as? Int {
    print(id)
    exit(0)
  }
}
exit(1)
