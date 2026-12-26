// Draws every Kaleido brand asset from one set of numbers. Run: swift brand/scripts/render.swift
import AppKit
import CoreText

let ink = "#0B0B0C", white = "#FFFFFF", ember = "#FF5B2E", sky = "#4CB4FF"
let brand = URL(fileURLWithPath: #filePath).deletingLastPathComponent().deletingLastPathComponent()
let root = CommandLine.arguments.count > 1 ? URL(fileURLWithPath: CommandLine.arguments[1]) : brand.appending(path: "out")
let fontURL = brand.appending(path: "fonts/HostGrotesk[wght].ttf")
try FileManager.default.createDirectory(at: root, withIntermediateDirectories: true)

func n(_ v: CGFloat) -> String { String(format: "%.2f", v) }

let upperLeaf = "M86 8C86 29 69 46 48 46H40C40 25 57 8 78 8Z"
let lowerLeaf = "M86 88C86 67 69 50 48 50H40C40 71 57 88 78 88Z"

/// The K on a 96×96 grid: a stem and two mirrored leaves. KaleidoMark.swift draws the same numbers.
func mark(stem: String, upper: String = ember, lower: String = sky) -> String {
    """
    <rect x="10" y="8" width="24" height="80" rx="12" fill="\(stem)"/>
    <path d="\(upperLeaf)" fill="\(upper)"/><path d="\(lowerLeaf)" fill="\(lower)"/>
    """
}

func svg(_ box: String, _ body: String) -> String {
    "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"\(box)\">\n\(body)\n</svg>\n"
}

func write(_ name: String, _ text: String) throws { try text.write(to: root.appending(path: name), atomically: true, encoding: .utf8) }

/// The name in Host Grotesk SemiBold; the dot of the i has the color of the arm.
func wordmark(text: String) -> (body: String, width: CGFloat, height: CGFloat) {
    CTFontManagerRegisterFontsForURL(fontURL as CFURL, .process, nil)
    let descriptor = CTFontDescriptorCreateWithAttributes([
        kCTFontFamilyNameAttribute: "Host Grotesk", kCTFontVariationAttribute: [0x77676874: 600],
    ] as CFDictionary)
    let font = CTFontCreateWithFontDescriptor(descriptor, 100, nil)
    precondition(CTFontCopyFamilyName(font) as String == "Host Grotesk", "Host Grotesk did not load")
    let ascender = CTFontGetBoundingRectsForGlyphs(font, .horizontal, [CTFontGetGlyphWithName(font, "l" as CFString)], nil, 1).height
    var x: CGFloat = 0, body = ""
    for scalar in "kale\u{131}do".utf16 {
        var char = scalar, glyph = CGGlyph(0), advance = CGSize.zero
        CTFontGetGlyphsForCharacters(font, &char, &glyph, 1)
        CTFontGetAdvancesForGlyphs(font, .horizontal, &glyph, &advance, 1)
        guard let path = CTFontCreatePathForGlyph(font, glyph, nil) else { continue }
        var d = ""
        path.applyWithBlock { element in
            let p = element.pointee.points
            func pt(_ i: Int) -> String { "\(n(p[i].x + x)) \(n(ascender - p[i].y))" }
            switch element.pointee.type {
            case .moveToPoint: d += "M\(pt(0))"
            case .addLineToPoint: d += "L\(pt(0))"
            case .addQuadCurveToPoint: d += "Q\(pt(0)) \(pt(1))"
            case .addCurveToPoint: d += "C\(pt(0)) \(pt(1)) \(pt(2))"
            case .closeSubpath: d += "Z"
            @unknown default: break
            }
        }
        body += "<path fill=\"\(text)\" d=\"\(d)\"/>\n"
        if scalar == 0x131 {
            // A slanted leaf would read as an accent, so the dot stays round.
            let radius: CGFloat = 8.5
            body += "<circle cx=\"\(n(x + path.boundingBoxOfPath.midX))\" cy=\"\(n(radius))\" r=\"\(n(radius))\" fill=\"\(ember)\"/>\n"
        }
        // Tight tracking, as the type is set everywhere else.
        x += advance.width - 3.5
    }
    return (body, x + 3.5, ascender)
}

for (name, tone) in [("light", ink), ("dark", white)] {
    let word = wordmark(text: tone)
    try write("mark-on-\(name).svg", svg("0 0 96 96", mark(stem: tone)))
    try write("wordmark-on-\(name).svg", svg("0 -2 \(n(word.width)) \(n(word.height + 6))", word.body))
    let lockup = "<g transform=\"scale(1.08) translate(-10 -8)\">\(mark(stem: tone))</g><g transform=\"translate(108 7)\">\(word.body)</g>"
    try write("lockup-on-\(name).svg", svg("0 0 \(n(word.width + 110)) 88", lockup))
}
try write("mark-mono.svg", svg("0 0 96 96", mark(stem: ink, upper: ink, lower: ink)))
let favicon = "<style>.stem{fill:\(ink)}@media(prefers-color-scheme:dark){.stem{fill:\(white)}}</style>"
    + mark(stem: ink).replacingOccurrences(of: "<rect ", with: "<rect class=\"stem\" ")
try write("favicon.svg", svg("4 4 88 88", favicon))
let iconArt = "<g transform=\"translate(248 236) scale(5.75)\">\(mark(stem: white))</g>"
try write("app-icon.svg", svg("0 0 1024 1024", "<rect x=\"100\" y=\"100\" width=\"824\" height=\"824\" rx=\"186\" fill=\"#000\"/>\n\(iconArt)"))
try write("app-icon-square.svg", svg("0 0 1024 1024", "<rect width=\"1024\" height=\"1024\" fill=\"#000\"/>\n\(iconArt)"))

func png(_ source: String, width: Int, height: Int? = nil, background: NSColor? = nil) throws -> Data {
    let image = NSImage(contentsOf: root.appending(path: source))!
    let h = height ?? width
    let rep = NSBitmapImageRep(bitmapDataPlanes: nil, pixelsWide: width, pixelsHigh: h, bitsPerSample: 8, samplesPerPixel: 4, hasAlpha: true, isPlanar: false, colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0)!
    NSGraphicsContext.saveGraphicsState()
    NSGraphicsContext.current = NSGraphicsContext(bitmapImageRep: rep)
    let canvas = NSRect(x: 0, y: 0, width: width, height: h)
    background?.setFill()
    if background != nil { canvas.fill() }
    let scale = min(CGFloat(width) / image.size.width, CGFloat(h) / image.size.height) * (background == nil ? 1 : 0.6)
    let size = NSSize(width: image.size.width * scale, height: image.size.height * scale)
    image.draw(in: NSRect(x: (CGFloat(width) - size.width) / 2, y: (CGFloat(h) - size.height) / 2, width: size.width, height: size.height))
    NSGraphicsContext.restoreGraphicsState()
    return rep.representation(using: .png, properties: [:])!
}

let iconset = root.appending(path: "AppIcon.iconset")
try FileManager.default.createDirectory(at: iconset, withIntermediateDirectories: true)
for size in [16, 32, 128, 256, 512] {
    try png("app-icon.svg", width: size).write(to: iconset.appending(path: "icon_\(size)x\(size).png"))
    try png("app-icon.svg", width: size * 2).write(to: iconset.appending(path: "icon_\(size)x\(size)@2x.png"))
}
let iconutil = Process()
iconutil.executableURL = URL(fileURLWithPath: "/usr/bin/iconutil")
iconutil.arguments = ["-c", "icns", iconset.path, "-o", root.appending(path: "AppIcon.icns").path]
try iconutil.run(); iconutil.waitUntilExit()
precondition(iconutil.terminationStatus == 0, "iconutil failed")
try FileManager.default.removeItem(at: iconset)

try png("app-icon-square.svg", width: 180).write(to: root.appending(path: "apple-touch-icon.png"))
try png("app-icon-square.svg", width: 512).write(to: root.appending(path: "icon-512.png"))
try png("lockup-on-dark.svg", width: 1200, height: 630, background: .black).write(to: root.appending(path: "og-image.png"))

// ICO is a tiny header followed by PNG payloads.
let entries = try [16, 32, 48].map { ($0, try png("favicon.svg", width: $0)) }
var ico = Data([0, 0, 1, 0, UInt8(entries.count), 0])
func le(_ v: Int) -> [UInt8] { (0..<4).map { UInt8((v >> ($0 * 8)) & 0xFF) } }
var offset = 6 + entries.count * 16
for (size, data) in entries {
    ico += [UInt8(size), UInt8(size), 0, 0, 1, 0, 32, 0] + le(data.count) + le(offset)
    offset += data.count
}
for (_, data) in entries { ico += data }
try ico.write(to: root.appending(path: "favicon.ico"))
print("Brand assets written to \(root.path)")
