import AppKit
import CoreGraphics
import Foundation

func argValue(_ flag: String) -> String? {
    let args = CommandLine.arguments
    if let i = args.firstIndex(of: flag), i + 1 < args.count { return args[i + 1] }
    return nil
}

func loadTimeline(_ path: String) -> (Double, [ChapterInfo], [BeatInfo]) {
    let data = try! Data(contentsOf: URL(fileURLWithPath: path))
    let obj = try! JSONSerialization.jsonObject(with: data) as! [String: Any]
    let total = (obj["total_duration"] as! NSNumber).doubleValue
    let rawCh = obj["chapters"] as! [[String: Any]]
    let chs = rawCh.map {
        ChapterInfo(
            chapter: ($0["chapter"] as! NSNumber).intValue,
            title: $0["title"] as! String,
            start: ($0["start"] as! NSNumber).doubleValue
        )
    }
    let rawB = obj["beats"] as! [[String: Any]]
    let beats = rawB.map {
        BeatInfo(
            id: $0["id"] as! String,
            chapter: ($0["chapter"] as! NSNumber).intValue,
            chapterTitle: $0["chapter_title"] as! String,
            beatTitle: $0["beat_title"] as! String,
            captionText: $0["caption_text"] as! String,
            start: ($0["start"] as! NSNumber).doubleValue,
            speechEnd: ($0["speech_end"] as! NSNumber).doubleValue,
            end: ($0["end"] as! NSNumber).doubleValue
        )
    }
    return (total, chs, beats)
}

func drawBeat(beat: BeatInfo, t: Double, chapters: [ChapterInfo], totalDuration: Double) {
    let lt = max(0.0, t - beat.start)
    let dur = max(0.1, beat.end - beat.start)
    let p = clamp01(lt / dur)

    if beat.id == "00_00_cold_open" {
        drawColdOpen(lt: lt, p: p)
        return
    }

    drawBackgroundGrid()

    if isPortrait {
        drawChrome9x16(t: t, beat: beat, totalDuration: totalDuration)
    } else {
        drawChrome16x9(t: t, beat: beat, chapters: chapters, totalDuration: totalDuration)
    }

    switch beat.id {
    case "01_01_git_pollution": drawGitPollution(lt: lt, p: p)
    case "01_02_anthropic_scion": drawAnthropicScion(lt: lt, p: p)
    case "01_03_missing_layer": drawMissingLayer(lt: lt, p: p)
    case "02_01_etymology_planes": drawEtymologyPlanes(lt: lt, p: p)
    case "02_02_merkle_graph": drawMerkleGraph(lt: lt, p: p)
    case "03_01_campaign_loop": drawCampaignLoop(lt: lt, p: p)
    case "03_02_tlc_verified": drawTlcVerified(lt: lt, p: p)
    case "03_03_context_window": drawContextWindow(lt: lt, p: p)
    case "04_01_terminal_promote": drawTerminalPromote(lt: lt, p: p)
    case "04_02_software_factory": drawSoftwareFactory(lt: lt, p: p)
    case "04_03_mcp_harnesses": drawMcpHarnesses(lt: lt, p: p)
    case "04_04_rust_headless": drawRustHeadless(lt: lt, p: p)
    case "05_01_cta_opensource": drawCtaEndScreen(lt: lt, p: p)
    case "cut1_hook_x": drawCut1HookX(lt: lt, p: p)
    case "cut2_hook_reels": drawCut2HookReels(lt: lt, p: p)
    case "cut3_hook_tiktok": drawCut3HookTikTok(lt: lt, p: p)
    case "cut1_outro_x":
        drawVerticalOutro(headline: "Hypothesis memory\noutside Git.", sub: "AGPL-3.0 + Commercial · Pure Rust", cmd: "github.com/samuraisatoshi/parabok", accent: GOLD)
    case "cut2_outro_reels":
        drawVerticalOutro(headline: "Protect your agent's\ncontext window.", sub: "Bounded summary · TLA+ frontier spec", cmd: "brew install samuraisatoshi/tap/parabok", accent: EMERALD)
    case "cut3_outro_tiktok":
        drawVerticalOutro(headline: "Open source in Rust.\nLink in bio.", sub: "AGPL-3.0 + Commercial · Zero runtime deps", cmd: "samuraisatoshi/parabok", accent: CYAN)
    default: drawEtymologyPlanes(lt: lt, p: p)
    }

    // Smooth entry fade after the silent cold-open dissolve
    if beat.start > 0.5 && (beat.id == "01_01_git_pollution" || beat.id.hasPrefix("cut1_hook") || beat.id.hasPrefix("cut2_hook") || beat.id.hasPrefix("cut3_hook")) && lt < 0.35 {
        let fadeA = CGFloat(1.0 - easeOut(lt / 0.35))
        BG.withAlphaComponent(fadeA).setFill()
        NSRect(x: 0, y: 0, width: CGFloat(W), height: CGFloat(H)).fill()
    }
}

func makeBitmap() -> NSBitmapImageRep {
    NSBitmapImageRep(
        bitmapDataPlanes: nil, pixelsWide: W, pixelsHigh: H,
        bitsPerSample: 8, samplesPerPixel: 4, hasAlpha: true, isPlanar: false,
        colorSpaceName: .deviceRGB, bytesPerRow: W * 4, bitsPerPixel: 32
    )!
}

func renderFrame(rep: NSBitmapImageRep, draw: () -> Void) {
    let ctx = NSGraphicsContext(bitmapImageRep: rep)!
    let cg = ctx.cgContext
    cg.saveGState()
    cg.translateBy(x: 0, y: CGFloat(H))
    cg.scaleBy(x: 1, y: -1)
    let flipped = NSGraphicsContext(cgContext: cg, flipped: true)
    NSGraphicsContext.saveGraphicsState()
    NSGraphicsContext.current = flipped
    draw()
    NSGraphicsContext.restoreGraphicsState()
    cg.restoreGState()
}

func savePNG(_ rep: NSBitmapImageRep, path: String) {
    let data = rep.representation(using: .png, properties: [:])!
    try! data.write(to: URL(fileURLWithPath: path))
}

func drawThumbnail() {
    W = 1920; H = 1080; isPortrait = false
    BG.setFill()
    NSRect(x: 0, y: 0, width: 1920, height: 1080).fill()

    // Left 42%: Dark crimson haze (polluted Git chaos)
    let leftPoly = NSBezierPath()
    leftPoly.move(to: NSPoint(x: 0, y: 0))
    leftPoly.line(to: NSPoint(x: 840, y: 0))
    leftPoly.line(to: NSPoint(x: 680, y: 1080))
    leftPoly.line(to: NSPoint(x: 0, y: 1080))
    leftPoly.close()
    col(0x160914).setFill()
    leftPoly.fill()

    // Subtle tangled background branches on left
    for i in 0..<10 {
        let sy = CGFloat(120 + i * 95)
        let p = NSBezierPath()
        p.move(to: NSPoint(x: 0, y: sy))
        p.curve(to: NSPoint(x: 690 - CGFloat(i) * 14, y: sy + CGFloat((i % 2 == 0) ? 70 : -65)),
                controlPoint1: NSPoint(x: 240, y: sy - 50), controlPoint2: NSPoint(x: 420, y: sy + 90))
        p.lineWidth = 4.0
        (i % 3 == 0 ? CRIMSON : SLATE).withAlphaComponent(0.32).setStroke()
        p.stroke()
    }
    line(NSPoint(x: 840, y: 0), NSPoint(x: 680, y: 1080), GOLD.withAlphaComponent(0.55), lw: 4.5)

    // Right 58%: Clean navy + glowing Parabok bloom
    radialGlow(cx: 1520, cy: 460, r: 540, color: CYAN, alpha: 0.24)
    radialGlow(cx: 1520, cy: 460, r: 340, color: EMERALD, alpha: 0.16)
    drawTopRibbon(x: 0, y: 0, width: 1920, height: 14, progress: 1.0)

    badge("POLLUTED git log", x: 96, y: 108, w: 320, h: 54, color: CRIMSON, size: 22)
    drawParabokLogo(cx: 1545, cy: 445, size: 460, progress: 1.0)
    fillRect(NSRect(x: 1350, y: 720, width: 390, height: 68), EMERALD, radius: 34)
    drawText("1 CLEAN COMMIT", rect: NSRect(x: 1350, y: 736, width: 390, height: 38), f: font(28, .heavy, mono: true), c: BG, align: .center)

    // Big bold headline (safe from bottom-right YouTube timestamp x:1680..1920, y:950..1080)
    drawText("MANY ATTEMPTS.", rect: NSRect(x: 92, y: 270, width: 1180, height: 165), f: font(118, .heavy), c: FG, tracking: -2.0)
    drawText("1 COMMIT.", rect: NSRect(x: 92, y: 445, width: 1180, height: 165), f: font(132, .heavy), c: EMERALD, tracking: -2.0)
    fillRect(NSRect(x: 96, y: 690, width: 920, height: 74), CARD, radius: 18, stroke: GOLD, lw: 2.8)
    drawText("PARABOK  ·  HYPOTHESIS GRAPH OUTSIDE GIT", rect: NSRect(x: 112, y: 710, width: 888, height: 36), f: font(28, .heavy, mono: true), c: GOLD, align: .center)
    drawText("Anthropic Scion Context · Rust · TLA+ · MCP", rect: NSRect(x: 100, y: 806, width: 960, height: 40), f: font(26, .semibold), c: FG_SEC)
    drawTopRibbon(x: 0, y: 1066, width: 1920, height: 14, progress: 1.0)
}

@main
struct App {
    static func main() {
        if argValue("--mode") == "portrait" {
            W = 1080; H = 1920; isPortrait = true
        } else {
            W = 1920; H = 1080; isPortrait = false
        }

        if let thumbPath = argValue("--thumbnail") {
            let tRep = makeBitmap()
            renderFrame(rep: tRep) { drawThumbnail() }
            savePNG(tRep, path: thumbPath)
            fputs("Saved thumbnail: \(thumbPath)\n", stderr)
            if argValue("--mode") == "portrait" { W = 1080; H = 1920; isPortrait = true }
            if argValue("--timeline") == nil { return }
        }

        guard let tlPath = argValue("--timeline") else {
            fputs("Missing --timeline\n", stderr); exit(2)
        }
        let rep = makeBitmap()
        let (totalDuration, chapters, beats) = loadTimeline(tlPath)
        if let qaDir = argValue("--qa-dir") {
            try? FileManager.default.createDirectory(atPath: qaDir, withIntermediateDirectories: true)
            var saved = 0
            for b in beats {
                if b.id == "00_00_cold_open" {
                    let stages: [(String, Double)] = [
                        ("01_problem", 0.30),
                        ("02_morph", 0.58),
                        ("03_resolved", 0.84),
                    ]
                    for (suffix, frac) in stages {
                        let t = b.start + (b.end - b.start) * frac
                        renderFrame(rep: rep) { drawBeat(beat: b, t: t, chapters: chapters, totalDuration: totalDuration) }
                        savePNG(rep, path: "\(qaDir)/\(b.id)_\(suffix).png")
                        saved += 1
                    }
                    continue
                }
                let frac = (b.id == "02_01_etymology_planes") ? 0.72 : 0.65
                let t = b.start + (b.end - b.start) * frac
                renderFrame(rep: rep) { drawBeat(beat: b, t: t, chapters: chapters, totalDuration: totalDuration) }
                savePNG(rep, path: "\(qaDir)/\(b.id).png")
                saved += 1
            }
            fputs("Saved \(saved) QA frames to \(qaDir)\n", stderr)
            return
        }

        let totalFrames = Int(ceil(totalDuration * Double(FPS)))
        let outHandle = FileHandle.standardOutput
        let byteCount = W * H * 4
        var bi = 0
        for f in 0..<totalFrames {
            let t = Double(f) / Double(FPS)
            while bi + 1 < beats.count && t >= beats[bi + 1].start { bi += 1 }
            let beat = beats[bi]
            autoreleasepool {
                renderFrame(rep: rep) {
                    drawBeat(beat: beat, t: t, chapters: chapters, totalDuration: totalDuration)
                }
                if let ptr = rep.bitmapData {
                    outHandle.write(Data(bytesNoCopy: ptr, count: byteCount, deallocator: .none))
                }
            }
            if f % 900 == 0 {
                let pct = Double(f) / Double(max(1, totalFrames)) * 100.0
                fputs(String(format: "Rendered %d/%d (%.1f%%)\n", f, totalFrames, pct), stderr)
            }
        }
    }
}
