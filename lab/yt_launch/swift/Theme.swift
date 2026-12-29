import AppKit
import CoreGraphics
import Foundation

var W = 1920
var H = 1080
var isPortrait = false
let FPS = 30

func col(_ hex: UInt32, _ a: CGFloat = 1.0) -> NSColor {
    NSColor(
        calibratedRed: CGFloat((hex >> 16) & 0xFF) / 255.0,
        green: CGFloat((hex >> 8) & 0xFF) / 255.0,
        blue: CGFloat(hex & 0xFF) / 255.0,
        alpha: a
    )
}

// Canonical palette from docs/assets/parabok-logo.svg and parabok-banner.svg
let BG         = col(0x0A1424)
let HEADER     = col(0x0D182B)
let CARD       = col(0x0E1B31)
let PANEL      = col(0x13233E)
let BORDER     = col(0x1E2E4A)
let BORDER_SUB = col(0x1E3354)
let FG         = col(0xF8FAFC)
let FG_SEC     = col(0xCBD5E1)
let MUTED      = col(0x94A3B8)
let SLATE      = col(0x334155)
let INDIGO     = col(0x1B3B6F)
let CYAN       = col(0x0EA5E9)
let EMERALD    = col(0x10B981)
let GOLD       = col(0xF5B041)
let STRAW      = col(0xFDE68A)
let PINK       = col(0xF472B6)
let CRIMSON    = col(0xE11D48)

let RIBBON_SEGMENTS: [(CGFloat, NSColor)] = [
    (0.30, INDIGO), (0.20, CYAN), (0.18, EMERALD),
    (0.15, GOLD), (0.09, PINK), (0.08, CRIMSON),
]

struct BeatInfo {
    let id: String
    let chapter: Int
    let chapterTitle: String
    let beatTitle: String
    let captionText: String
    let start: Double
    let speechEnd: Double
    let end: Double
}

struct ChapterInfo {
    let chapter: Int
    let title: String
    let start: Double
}

func font(_ size: CGFloat, _ weight: NSFont.Weight = .regular, mono: Bool = false) -> NSFont {
    mono ? NSFont.monospacedSystemFont(ofSize: size, weight: weight)
         : NSFont.systemFont(ofSize: size, weight: weight)
}

func italicFont(_ size: CGFloat) -> NSFont {
    NSFontManager.shared.convert(font(size, .regular), toHaveTrait: .italicFontMask)
}

func clamp01(_ x: Double) -> Double { max(0.0, min(1.0, x)) }
func easeOut(_ x: Double) -> Double {
    let c = clamp01(x)
    return 1.0 - pow(1.0 - c, 3.0)
}
func easeInOut(_ x: Double) -> Double {
    let c = clamp01(x)
    return c * c * (3.0 - 2.0 * c)
}
func lerp(_ a: CGFloat, _ b: CGFloat, _ t: Double) -> CGFloat {
    a + (b - a) * CGFloat(clamp01(t))
}

func fillRect(_ r: NSRect, _ c: NSColor, radius: CGFloat = 14, stroke: NSColor? = nil, lw: CGFloat = 1.5, dashed: Bool = false) {
    let p = NSBezierPath(roundedRect: r, xRadius: radius, yRadius: radius)
    if dashed { p.setLineDash([10, 7], count: 2, phase: 0) }
    c.setFill()
    p.fill()
    if let s = stroke { s.setStroke(); p.lineWidth = lw; p.stroke() }
}

func fillCircle(_ cx: CGFloat, _ cy: CGFloat, _ r: CGFloat, _ c: NSColor, stroke: NSColor? = nil, lw: CGFloat = 1.5) {
    let p = NSBezierPath(ovalIn: NSRect(x: cx - r, y: cy - r, width: r * 2, height: r * 2))
    c.setFill()
    p.fill()
    if let s = stroke { s.setStroke(); p.lineWidth = lw; p.stroke() }
}

func line(_ p1: NSPoint, _ p2: NSPoint, _ c: NSColor, lw: CGFloat = 2.0, dashed: Bool = false) {
    let p = NSBezierPath()
    p.move(to: p1); p.line(to: p2)
    if dashed { p.setLineDash([8, 6], count: 2, phase: 0) }
    p.lineCapStyle = .round
    c.setStroke(); p.lineWidth = lw; p.stroke()
}

func radialGlow(cx: CGFloat, cy: CGFloat, r: CGFloat, color: NSColor, alpha: CGFloat = 0.16) {
    guard let ctx = NSGraphicsContext.current?.cgContext else { return }
    let colors = [color.withAlphaComponent(alpha).cgColor, BG.withAlphaComponent(0.0).cgColor] as CFArray
    guard let g = CGGradient(colorsSpace: CGColorSpaceCreateDeviceRGB(), colors: colors, locations: [0, 1]) else { return }
    ctx.drawRadialGradient(g, startCenter: NSPoint(x: cx, y: cy), startRadius: 0, endCenter: NSPoint(x: cx, y: cy), endRadius: r, options: [])
}

func drawText(_ s: String, rect: NSRect, f: NSFont, c: NSColor, align: NSTextAlignment = .left, tracking: CGFloat = 0, lineSpacing: CGFloat = 4) {
    let ps = NSMutableParagraphStyle()
    ps.alignment = align
    ps.lineBreakMode = .byWordWrapping
    ps.lineSpacing = lineSpacing
    var attrs: [NSAttributedString.Key: Any] = [.font: f, .foregroundColor: c, .paragraphStyle: ps]
    if tracking != 0 { attrs[.kern] = tracking }
    (s as NSString).draw(in: rect, withAttributes: attrs)
}

func badge(_ s: String, x: CGFloat, y: CGFloat, w: CGFloat, h: CGFloat = 36, color: NSColor, size: CGFloat = 14, mono: Bool = true) {
    fillRect(NSRect(x: x, y: y, width: w, height: h), color.withAlphaComponent(0.14), radius: h / 2, stroke: color.withAlphaComponent(0.72), lw: 1.4)
    drawText(s, rect: NSRect(x: x + 8, y: y + (h - size - 6) / 2, width: w - 16, height: size + 8), f: font(size, .semibold, mono: mono), c: color, align: .center)
}

func kpiCard(_ x: CGFloat, _ y: CGFloat, _ w: CGFloat, _ h: CGFloat, title: String, value: String, sub: String, accent: NSColor, alpha: CGFloat = 1.0) {
    let a = CGFloat(clamp01(Double(alpha)))
    let isLarge = h >= 220
    let valSize: CGFloat = isLarge ? 92 : 44
    let valH: CGFloat = isLarge ? 112 : 58
    let valY: CGFloat = isLarge ? y + (h - valH) / 2 - 4 : y + 46
    fillRect(NSRect(x: x, y: y, width: w, height: h), CARD.withAlphaComponent(a), radius: 16, stroke: accent.withAlphaComponent(0.55 * a), lw: 1.6)
    fillRect(NSRect(x: x, y: y, width: 7, height: h), accent.withAlphaComponent(a), radius: 3)
    drawText(title, rect: NSRect(x: x + 24, y: y + 16, width: w - 36, height: 24), f: font(isLarge ? 19 : 15, .semibold, mono: true), c: MUTED.withAlphaComponent(a))
    drawText(value, rect: NSRect(x: x + 24, y: valY, width: w - 36, height: valH), f: font(valSize, .heavy, mono: true), c: FG.withAlphaComponent(a), align: isLarge ? .center : .left)
    drawText(sub, rect: NSRect(x: x + 24, y: y + h - (isLarge ? 44 : 38), width: w - 36, height: 28), f: font(isLarge ? 20 : 16, .medium), c: accent.withAlphaComponent(a), align: isLarge ? .center : .left)
}

func drawTopRibbon(x: CGFloat, y: CGFloat, width: CGFloat, height: CGFloat, progress: Double = 1.0) {
    let drawW = width * CGFloat(clamp01(progress))
    var curX = x
    for (frac, color) in RIBBON_SEGMENTS {
        let segW = drawW * frac
        color.setFill()
        NSRect(x: curX, y: y, width: segW + 0.5, height: height).fill()
        curX += segW
    }
}

func drawBackgroundGrid(alpha: CGFloat = 0.22) {
    BG.setFill()
    NSRect(x: 0, y: 0, width: CGFloat(W), height: CGFloat(H)).fill()
    radialGlow(cx: CGFloat(W) * 0.25, cy: CGFloat(H) * 0.22, r: CGFloat(W) * 0.45, color: CYAN, alpha: 0.07)
    radialGlow(cx: CGFloat(W) * 0.80, cy: CGFloat(H) * 0.65, r: CGFloat(W) * 0.40, color: EMERALD, alpha: 0.06)
    BORDER.withAlphaComponent(alpha).setFill()
    let step: CGFloat = isPortrait ? 52 : 48
    var gy: CGFloat = 24
    while gy < CGFloat(H) {
        var gx: CGFloat = 24
        while gx < CGFloat(W) {
            NSRect(x: gx, y: gy, width: 2, height: 2).fill()
            gx += step
        }
        gy += step
    }
}

// Canonical vector drawing of docs/assets/parabok-logo.svg
func drawParabokLogo(cx: CGFloat, cy: CGFloat, size: CGFloat, progress: Double = 1.0) {
    guard let ctx = NSGraphicsContext.current?.cgContext else { return }
    let s = size / 128.0
    let p = CGFloat(clamp01(progress))
    ctx.saveGState()
    ctx.translateBy(x: cx - size / 2, y: cy - size / 2)
    ctx.scaleBy(x: s, y: s)

    let outer = NSBezierPath()
    outer.move(to: NSPoint(x: 64, y: 6))
    outer.line(to: NSPoint(x: 114, y: 35))
    outer.line(to: NSPoint(x: 114, y: 93))
    outer.line(to: NSPoint(x: 64, y: 122))
    outer.line(to: NSPoint(x: 14, y: 93))
    outer.line(to: NSPoint(x: 14, y: 35))
    outer.close()
    BG.withAlphaComponent(p).setFill()
    outer.fill()

    // Gradient hex edge
    ctx.saveGState()
    ctx.addPath(outer.cgPath)
    ctx.setLineWidth(4.2)
    ctx.setLineJoin(.round)
    ctx.replacePathWithStrokedPath()
    ctx.clip()
    let colors = [CYAN.withAlphaComponent(p).cgColor, EMERALD.withAlphaComponent(p).cgColor, GOLD.withAlphaComponent(p).cgColor] as CFArray
    if let grad = CGGradient(colorsSpace: CGColorSpaceCreateDeviceRGB(), colors: colors, locations: [0, 0.5, 1]) {
        ctx.drawLinearGradient(grad, start: NSPoint(x: 16, y: 12), end: NSPoint(x: 112, y: 116), options: [])
    }
    ctx.restoreGState()

    let inner = NSBezierPath()
    inner.move(to: NSPoint(x: 64, y: 22))
    inner.line(to: NSPoint(x: 98, y: 42))
    inner.line(to: NSPoint(x: 98, y: 86))
    inner.line(to: NSPoint(x: 64, y: 106))
    inner.line(to: NSPoint(x: 30, y: 86))
    inner.line(to: NSPoint(x: 30, y: 42))
    inner.close()
    CARD.withAlphaComponent(p).setFill()
    inner.fill()
    BORDER_SUB.withAlphaComponent(p).setStroke()
    inner.lineWidth = 1.6
    inner.stroke()

    // Lineage & dominated/rejected nodes
    line(NSPoint(x: 30, y: 86), NSPoint(x: 46, y: 76), BORDER_SUB.withAlphaComponent(p), lw: 1.8)
    line(NSPoint(x: 46, y: 76), NSPoint(x: 62, y: 84), BORDER_SUB.withAlphaComponent(p), lw: 1.8)
    line(NSPoint(x: 46, y: 76), NSPoint(x: 64, y: 22), BORDER_SUB.withAlphaComponent(p), lw: 1.8)
    line(NSPoint(x: 30, y: 86), NSPoint(x: 82, y: 90), BORDER_SUB.withAlphaComponent(p), lw: 1.8)
    fillCircle(46, 76, 3.0, SLATE.withAlphaComponent(p))
    fillCircle(62, 84, 3.0, SLATE.withAlphaComponent(p))
    fillCircle(82, 90, 3.8, CRIMSON.withAlphaComponent(p), stroke: BG.withAlphaComponent(p), lw: 1.5)

    // Glowing Pareto frontier arc
    let arc = NSBezierPath()
    arc.move(to: NSPoint(x: 64, y: 22))
    arc.curve(to: NSPoint(x: 98, y: 42), controlPoint1: NSPoint(x: 84, y: 26), controlPoint2: NSPoint(x: 94, y: 34))
    arc.curve(to: NSPoint(x: 98, y: 86), controlPoint1: NSPoint(x: 99, y: 60), controlPoint2: NSPoint(x: 98, y: 72))
    arc.lineWidth = 3.2
    arc.lineCapStyle = .round
    CYAN.withAlphaComponent(0.95 * p).setStroke()
    arc.stroke()

    // Bold P monogram
    let pPath = NSBezierPath()
    pPath.move(to: NSPoint(x: 46, y: 90))
    pPath.line(to: NSPoint(x: 46, y: 42))
    pPath.line(to: NSPoint(x: 67, y: 42))
    pPath.curve(to: NSPoint(x: 84, y: 57.5), controlPoint1: NSPoint(x: 77, y: 42), controlPoint2: NSPoint(x: 84, y: 48.5))
    pPath.curve(to: NSPoint(x: 67, y: 73), controlPoint1: NSPoint(x: 84, y: 66.5), controlPoint2: NSPoint(x: 77, y: 73))
    pPath.line(to: NSPoint(x: 46, y: 73))
    pPath.lineWidth = 9.0
    pPath.lineCapStyle = .round
    pPath.lineJoinStyle = .round
    FG.withAlphaComponent(p).setStroke()
    pPath.stroke()

    // Frontier & seed nodes
    fillCircle(30, 86, 5.2, INDIGO.withAlphaComponent(p), stroke: CYAN.withAlphaComponent(p), lw: 2.0)
    fillCircle(64, 22, 5.6, EMERALD.withAlphaComponent(p), stroke: BG.withAlphaComponent(p), lw: 2.0)
    fillCircle(98, 42, 5.6, CYAN.withAlphaComponent(p), stroke: BG.withAlphaComponent(p), lw: 2.0)
    fillCircle(98, 86, 5.6, GOLD.withAlphaComponent(p), stroke: BG.withAlphaComponent(p), lw: 2.0)
    ctx.restoreGState()
}

func activeCaptionChunk(text: String, t: Double, beat: BeatInfo, maxWords: Int = 8) -> String {
    let words = text.split(separator: " ").map(String.init)
    guard !words.isEmpty else { return "" }
    var chunks: [String] = []
    var i = 0
    while i < words.count {
        let end = min(words.count, i + maxWords)
        chunks.append(words[i..<end].joined(separator: " "))
        i = end
    }
    let dur = max(0.2, beat.speechEnd - beat.start)
    let frac = clamp01((t - beat.start) / dur)
    let idx = min(chunks.count - 1, Int(frac * Double(chunks.count)))
    return chunks[idx]
}

func drawChrome16x9(t: Double, beat: BeatInfo, chapters: [ChapterInfo], totalDuration: Double) {
    drawTopRibbon(x: 0, y: 0, width: CGFloat(W), height: 7, progress: 1.0)
    let pill = String(format: "%02d · %@", beat.chapter, beat.chapterTitle.uppercased())
    let pillW = max(250, CGFloat(pill.count) * 10.2 + 44)
    badge(pill, x: 64, y: 28, w: pillW, h: 36, color: CYAN, size: 13)
    drawText(beat.beatTitle, rect: NSRect(x: 64 + pillW + 22, y: 34, width: 1050, height: 28), f: font(18, .semibold), c: FG_SEC)
    drawParabokLogo(cx: 1824, cy: 46, size: 46, progress: 1.0)
    drawText("PARABOK", rect: NSRect(x: 1680, y: 34, width: 112, height: 26), f: font(14, .bold, mono: true), c: MUTED, align: .right, tracking: 2.0)

    // Subtle bottom timeline progress line above subtitle safe band
    let barY: CGFloat = 1066
    BORDER.setFill()
    NSRect(x: 64, y: barY, width: CGFloat(W) - 128, height: 4).fill()
    let prog = clamp01(t / max(1.0, totalDuration))
    drawTopRibbon(x: 64, y: barY, width: CGFloat(W) - 128, height: 4, progress: prog)
}

func drawChrome9x16(t: Double, beat: BeatInfo, totalDuration: Double) {
    drawTopRibbon(x: 0, y: 0, width: CGFloat(W), height: 10, progress: 1.0)
    // Zone A: Brand & Platform Tag (y: 0..158)
    drawParabokLogo(cx: 106, cy: 84, size: 58, progress: 1.0)
    drawText("PARABOK", rect: NSRect(x: 148, y: 66, width: 220, height: 34), f: font(26, .heavy, mono: true), c: FG, tracking: 3.0)
    badge(beat.chapterTitle.uppercased(), x: 640, y: 60, w: 376, h: 46, color: GOLD, size: 17)
    line(NSPoint(x: 56, y: 142), NSPoint(x: 1024, y: 142), BORDER, lw: 1.5)

    // Zone C: Kinetic Burned-In Captions for Mute Autoplay (y: 1185..1500)
    let isHookOrOutro = beat.id.hasPrefix("cut")
    if !isHookOrOutro {
        let chunk = activeCaptionChunk(text: beat.captionText, t: t, beat: beat, maxWords: 7)
        fillRect(NSRect(x: 56, y: 1200, width: 968, height: 245), HEADER.withAlphaComponent(0.92), radius: 28, stroke: CYAN.withAlphaComponent(0.60), lw: 2.4)
        drawText(chunk, rect: NSRect(x: 92, y: 1240, width: 896, height: 175), f: font(48, .heavy), c: FG, align: .center, lineSpacing: 8)
    }

    // Subtle progress bar above Zone D platform UI safe area
    let prog = clamp01(t / max(1.0, totalDuration))
    BORDER.setFill()
    NSRect(x: 56, y: 1520, width: 968, height: 6).fill()
    drawTopRibbon(x: 56, y: 1520, width: 968, height: 6, progress: prog)
}

func drawTerminal(x: CGFloat, y: CGFloat, w: CGFloat, h: CGFloat, title: String, lines: [(String, NSColor)], reveal: Double = 1.0) {
    fillRect(NSRect(x: x, y: y, width: w, height: h), HEADER, radius: 18, stroke: BORDER, lw: 1.8)
    fillRect(NSRect(x: x, y: y, width: w, height: 46), CARD, radius: 18)
    NSRect(x: x, y: y + 28, width: w, height: 18).fill()
    fillCircle(x + 26, y + 23, 6.5, CRIMSON)
    fillCircle(x + 48, y + 23, 6.5, GOLD)
    fillCircle(x + 70, y + 23, 6.5, EMERALD)
    drawText(title, rect: NSRect(x: x + 98, y: y + 12, width: w - 120, height: 24), f: font(15, .medium, mono: true), c: MUTED)
    line(NSPoint(x: x, y: y + 46), NSPoint(x: x + w, y: y + 46), BORDER, lw: 1.2)

    let fs: CGFloat = isPortrait ? 19 : 20
    let rowH: CGFloat = isPortrait ? 35 : 38
    var curY = y + 66
    let visibleCount = max(1, Int(ceil(Double(lines.count) * clamp01(reveal))))
    for (idx, (txt, color)) in lines.enumerated() {
        if idx >= visibleCount { break }
        let a = CGFloat(clamp01((reveal * Double(lines.count) - Double(idx)) * 2.2))
        drawText(txt, rect: NSRect(x: x + 26, y: curY, width: w - 52, height: rowH + 14), f: font(fs, .medium, mono: true), c: color.withAlphaComponent(a), lineSpacing: 2)
        curY += rowH + (txt.count > (isPortrait ? 58 : 74) ? 16 : 0)
    }
}
