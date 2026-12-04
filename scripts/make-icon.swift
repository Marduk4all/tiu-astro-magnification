// Programm-Icon von TIU Astro Magnification: Sensorrahmen mit Mondscheibe auf
// violett-magentafarbenem Verlauf.
//   swift scripts/make-icon.swift --assets   → assets/icon.png (1024) und icon-256.png
import AppKit

let root = URL(fileURLWithPath: #filePath).deletingLastPathComponent().deletingLastPathComponent()
func rgb(_ r: Int, _ g: Int, _ b: Int) -> NSColor {
    NSColor(srgbRed: CGFloat(r) / 255, green: CGFloat(g) / 255, blue: CGFloat(b) / 255, alpha: 1)
}
let top = rgb(0x6D, 0x28, 0xA8), bottom = rgb(0xB8, 0x32, 0x80)

func render(_ px: Int) -> NSBitmapImageRep {
    let rep = NSBitmapImageRep(bitmapDataPlanes: nil, pixelsWide: px, pixelsHigh: px, bitsPerSample: 8,
        samplesPerPixel: 4, hasAlpha: true, isPlanar: false, colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0)!
    NSGraphicsContext.saveGraphicsState()
    NSGraphicsContext.current = NSGraphicsContext(bitmapImageRep: rep)
    let t = NSAffineTransform(); t.scale(by: CGFloat(px) / 1024); t.concat()
    let body = NSBezierPath(roundedRect: NSRect(x: 100, y: 100, width: 824, height: 824), xRadius: 185, yRadius: 185)
    NSGradient(colors: [bottom, top])!.draw(in: body, angle: 90)
    // Mond mit Kratern
    NSColor.white.setFill()
    NSBezierPath(ovalIn: NSRect(x: 342, y: 342, width: 340, height: 340)).fill()
    rgb(0xD9, 0xC4, 0xF2).setFill()
    for r in [NSRect(x: 410, y: 540, width: 80, height: 80), NSRect(x: 535, y: 430, width: 106, height: 106),
              NSRect(x: 425, y: 405, width: 52, height: 52)] { NSBezierPath(ovalIn: r).fill() }
    // Ecken des Sensorrahmens
    NSColor.white.setStroke()
    let f = NSBezierPath(); f.lineWidth = 46; f.lineCapStyle = .round; f.lineJoinStyle = .round
    for (x, y, dx, dy) in [(220, 300, 1, 1), (804, 300, -1, 1), (220, 724, 1, -1), (804, 724, -1, -1)] {
        f.move(to: NSPoint(x: x + dx * 120, y: y))
        f.line(to: NSPoint(x: x, y: y))
        f.line(to: NSPoint(x: x, y: y + dy * 100))
    }
    f.stroke()
    NSGraphicsContext.restoreGraphicsState()
    return rep
}

let assets = root.appendingPathComponent("assets")
try! FileManager.default.createDirectory(at: assets, withIntermediateDirectories: true)
for (px, name) in [(1024, "icon.png"), (256, "icon-256.png")] {
    try! render(px).representation(using: .png, properties: [:])!.write(to: assets.appendingPathComponent(name))
}
