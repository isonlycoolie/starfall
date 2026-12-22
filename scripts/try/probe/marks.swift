// What lets a page in Safari be marked from outside?
import ApplicationServices
import AppKit
func get(_ e: AXUIElement, _ n: String) -> CFTypeRef? { var v: CFTypeRef?; AXUIElementCopyAttributeValue(e, n as CFString, &v); return v }
func ask(_ e: AXUIElement, _ n: String, _ p: CFTypeRef) -> CFTypeRef? { var v: CFTypeRef?; let r = AXUIElementCopyParameterizedAttributeValue(e, n as CFString, p, &v); if r != .success { print("   \(n): error \(r.rawValue)") }; return v }
func find(_ e: AXUIElement, _ depth: Int, _ fits: (AXUIElement) -> Bool) -> AXUIElement? {
  if fits(e) { return e }; if depth > 25 { return nil }
  for c in (get(e, "AXChildren") as? [AXUIElement]) ?? [] { if let f = find(c, depth + 1, fits) { return f } }; return nil
}
let app = NSWorkspace.shared.runningApplications.first { $0.bundleIdentifier == (CommandLine.arguments.count > 1 ? CommandLine.arguments[1] : "com.apple.Safari") }!
let top = AXUIElementCreateApplication(app.processIdentifier)
var page: AXUIElement?
for _ in 0..<20 { AXUIElementSetAttributeValue(top, "AXEnhancedUserInterface" as CFString, kCFBooleanTrue)
  page = find(top, 0) { get($0, "AXRole") as? String == "AXWebArea" && find($0, 0) { (get($0, "AXValue") as? String ?? "").hasPrefix("Marked") } != nil }
  if page != nil { break }; sleep(1) }
guard let web = page else { print("no page:", get(top, "AXWindows") ?? "no windows" as CFString); exit(0) }
func header() -> String { get(find(web, 0) { (get($0, "AXValue") as? String ?? "").hasPrefix("Marked") }!, "AXValue") as? String ?? "?" }
var names: CFArray?; AXUIElementCopyParameterizedAttributeNames(web, &names); print("the page answers", names ?? [] as CFArray)
for words in ["blue elephants dance", "Part 60 of"] {
  print("====", words)
  guard let one = find(web, 0, { get($0, "AXRole") as? String == "AXStaticText" && (get($0, "AXValue") as? String ?? "").contains(words) }) else { print("no such text"); continue }
  let text = get(one, "AXValue") as! NSString, at = text.range(of: words)
  var r = CFRange(location: at.location, length: at.length)
  print("1 range on the text itself:", AXUIElementSetAttributeValue(one, "AXSelectedTextRange" as CFString, AXValueCreate(.cfRange, &r)!).rawValue); usleep(500_000); print("  ", header())
  if let whole = ask(web, "AXTextMarkerRangeForUIElement", one), var m = ask(web, "AXStartTextMarkerForTextMarkerRange", whole) {
    for _ in 0..<at.location { if let n = ask(web, "AXNextTextMarkerForTextMarker", m) { m = n } }
    var end = m; for _ in 0..<at.length { if let n = ask(web, "AXNextTextMarkerForTextMarker", end) { end = n } }
    if let part = ask(web, "AXTextMarkerRangeForUnorderedTextMarkers", [m, end] as CFArray) {
      print("2 markers:", ask(web, "AXStringForTextMarkerRange", part) ?? "nothing" as CFString, AXUIElementSetAttributeValue(web, "AXSelectedTextMarkerRange" as CFString, part).rawValue); usleep(500_000); print("  ", header())
      if let now = get(web, "AXSelectedTextMarkerRange") { print("   reads back:", ask(web, "AXStringForTextMarkerRange", now) ?? "nothing" as CFString) }
    }
  }
}
