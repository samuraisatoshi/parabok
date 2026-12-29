import AppKit
import CoreGraphics
import Foundation

// Chapters 4 & 5 — In Practice, Software Factory Stage 2, MCP, Rust Headless & CTA

func drawTerminalPromote(lt: Double, p: Double) {
    let cmds: [(String, NSColor)] = [
        ("$ parabok score --variant <pg> \\", CYAN),
        ("    --metric p95_ms=48 --metric lost_writes=0 \\", FG_SEC),
        ("    --metric monthly_usd=220", FG_SEC),
        ("  -> status: on_frontier", EMERALD),
        ("$ parabok score --variant <doc> \\", CYAN),
        ("    --metric p95_ms=19 --metric lost_writes=3 \\", FG_SEC),
        ("    --metric monthly_usd=90", FG_SEC),
        ("$ parabok reject --variant <doc> \\", CRIMSON),
        ("    --reason \"lost order is unacceptable\"", GOLD),
        ("  -> status: rejected", CRIMSON),
        ("$ parabok promote --variant <pg> --git .", EMERALD),
        ("  -> 1 clean commit on main (a4f9c2e)", EMERALD),
    ]
    if isPortrait {
        drawText("Many Attempts.\nOne Clean Commit.", rect: NSRect(x: 64, y: 168, width: 952, height: 170), f: font(52, .heavy), c: FG, align: .center, lineSpacing: 4)
        drawTerminal(x: 56, y: 334, w: 968, h: 576, title: "example campaign — illustrative metrics", lines: cmds, reveal: clamp01(p * 1.35))
        kpiCard(56, 926, 468, 160, title: "EXPLORED (.parabok/)", value: "All trials", sub: "Discarded attempts stay auditable", accent: CYAN)
        kpiCard(556, 926, 468, 160, title: "GIT HISTORY (main)", value: "1 commit", sub: "MCP has no --force override", accent: EMERALD)
        return
    }

    drawText("Example Workflow: Many Attempts → 1 Clean Commit",
             rect: NSRect(x: 64, y: 108, width: 1792, height: 60), f: font(46, .heavy), c: FG)
    drawTerminal(x: 64, y: 210, w: 1120, h: 660, title: "example campaign — illustrative metrics (not a benchmark)", lines: cmds, reveal: clamp01(p * 1.35))

    // Right: Funnel
    fillRect(NSRect(x: 1226, y: 210, width: 630, height: 660), CARD, radius: 24, stroke: EMERALD.withAlphaComponent(0.65), lw: 2.0)
    kpiCard(1268, 252, 546, 168, title: "KEPT IN .parabok/", value: "All trials", sub: "Discarded attempts stay auditable", accent: CYAN)
    badge("▼   on_frontier gate (no MCP --force)   ▼", x: 1268, y: 460, w: 546, h: 54, color: GOLD, size: 17)
    kpiCard(1268, 554, 546, 174, title: "COMMITTED TO GIT main", value: "1 commit", sub: "✓ approved frontier tree only", accent: EMERALD)
    drawText("Off-frontier promotion returns `not_on_frontier`.", rect: NSRect(x: 1268, y: 774, width: 546, height: 34), f: font(18, .semibold, mono: true), c: MUTED, align: .center)
}

func drawSoftwareFactory(lt: Double, p: Double) {
    let stages: [(String, String, String, NSColor)] = [
        ("STAGE 1", "Roadmap &\nCardTasks", "Demand", CYAN),
        ("STAGE 2", "Parabok\nMeasured R&D", "Hypotheses\n& Pareto", GOLD),
        ("STAGE 3", "Isolated\nWorktrees", "Parallel\nworktree tasks", CYAN),
        ("STAGE 4", "Agent Swarm\nFleet", "Local LLM &\nGrok Bots", PINK),
        ("STAGE 5", "Quality Gates\n& Merge", "Author != Judge", EMERALD),
    ]
    if isPortrait {
        badge("UKAR SOFTWARE FACTORY SWARM", x: 240, y: 176, w: 600, h: 46, color: GOLD, size: 18)
        drawText("Stage 2: Measured R&D\nBefore Locking Design", rect: NSRect(x: 64, y: 238, width: 952, height: 155), f: font(48, .heavy), c: FG, align: .center, lineSpacing: 4)
        var sy: CGFloat = 398
        for (idx, (tag, title, sub, c)) in stages.enumerated() {
            let isHero = (idx == 1)
            let h: CGFloat = isHero ? 148 : 98
            fillRect(NSRect(x: isHero ? 64 : 104, y: sy, width: isHero ? 952 : 872, height: h), isHero ? GOLD.withAlphaComponent(0.14) : CARD, radius: 18, stroke: isHero ? GOLD : c.withAlphaComponent(0.55), lw: isHero ? 3.2 : 1.6)
            badge(tag, x: isHero ? 96 : 132, y: sy + (h - 38) / 2, w: 140, h: 38, color: isHero ? GOLD : c, size: 15)
            drawText(title.replacingOccurrences(of: "\n", with: " "), rect: NSRect(x: 294, y: sy + (isHero ? 26 : 24), width: 640, height: 42), f: font(isHero ? 30 : 25, .heavy), c: FG)
            drawText(sub.replacingOccurrences(of: "\n", with: " "), rect: NSRect(x: 294, y: sy + (isHero ? 74 : 58), width: 650, height: 32), f: font(isHero ? 22 : 17, .semibold, mono: true), c: isHero ? GOLD : MUTED)
            sy += h + 16
        }
        badge("↺  export --ref: rejections & spend sync back to swarm", x: 110, y: 1054, w: 860, h: 48, color: EMERALD, size: 17)
        return
    }

    badge("REAL-WORLD WORKFLOW · UKAR SOFTWARE FACTORY SWARM", x: 64, y: 106, w: 690, h: 40, color: GOLD, size: 15)
    drawText("Stage 2: Measured R&D With Parabok Before Locking a Design",
             rect: NSRect(x: 64, y: 158, width: 1792, height: 60), f: font(46, .heavy), c: FG)
    drawText("Parallel worktree bots never waste tokens repeating an experiment that already failed.",
             rect: NSRect(x: 64, y: 222, width: 1792, height: 32), f: font(23, .medium), c: MUTED)

    let cw: CGFloat = 310
    let gap: CGFloat = 58
    let startX: CGFloat = 64
    let baseY: CGFloat = 330
    for (i, (tag, title, sub, c)) in stages.enumerated() {
        let isHero = (i == 1)
        let x = startX + CGFloat(i) * (cw + gap)
        let y = isHero ? baseY - 30 : baseY + 12
        let h: CGFloat = isHero ? 420 : 340
        if isHero {
            radialGlow(cx: x + cw / 2, cy: y + h / 2, r: 290, color: GOLD, alpha: 0.22)
        }
        fillRect(NSRect(x: x, y: y, width: cw, height: h), isHero ? PANEL : CARD, radius: 22, stroke: isHero ? GOLD : c.withAlphaComponent(0.65), lw: isHero ? 3.5 : 1.8)
        badge(tag, x: x + 26, y: y + 26, w: 136, h: 36, color: isHero ? GOLD : (c == INDIGO ? CYAN : c), size: 14)
        drawText(title, rect: NSRect(x: x + 26, y: y + 88, width: cw - 52, height: 96), f: font(isHero ? 34 : 28, .heavy), c: FG, lineSpacing: 4)
        drawText(sub, rect: NSRect(x: x + 26, y: y + h - 104, width: cw - 52, height: 74), f: font(19, .semibold, mono: true), c: isHero ? GOLD : MUTED)
        if i < stages.count - 1 {
            drawText("→", rect: NSRect(x: x + cw + 8, y: baseY + 150, width: 42, height: 48), f: font(38, .bold), c: BORDER_SUB, align: .center)
        }
    }

    // Export feedback arc from Stage 2 to Stage 4/5
    let arcY: CGFloat = 800
    let s2x = startX + 1 * (cw + gap) + cw / 2
    let s4x = startX + 3 * (cw + gap) + cw / 2
    line(NSPoint(x: s2x, y: baseY + 392), NSPoint(x: s2x, y: arcY), EMERALD, lw: 3.5)
    line(NSPoint(x: s2x, y: arcY), NSPoint(x: s4x, y: arcY), EMERALD, lw: 3.5)
    line(NSPoint(x: s4x, y: arcY), NSPoint(x: s4x, y: baseY + 354), EMERALD, lw: 3.5)
    fillRect(NSRect(x: s2x + 70, y: arcY - 28, width: 590, height: 54), HEADER, radius: 27, stroke: EMERALD, lw: 2.2)
    drawText("parabok export --ref  ·  rejections & token spend synced", rect: NSRect(x: s2x + 86, y: arcY - 12, width: 558, height: 28), f: font(17, .bold, mono: true), c: EMERALD, align: .center)
}

func drawMcpHarnesses(lt: Double, p: Double) {
    let harnesses = ["Claude Code", "OpenCode", "Antigravity", "Cursor", "Grok", "Codex"]
    if isPortrait {
        drawText("1 Setup Command.\n6 Agent Harnesses.", rect: NSRect(x: 64, y: 185, width: 952, height: 135), f: font(54, .heavy), c: FG, align: .center, lineSpacing: 4)
        badge("$ parabok setup all", x: 290, y: 342, w: 500, h: 48, color: EMERALD, size: 22)
        drawParabokLogo(cx: 540, cy: 520, size: 150, progress: 1.0)
        badge("stdio  ·  Streamable HTTP :6589", x: 230, y: 620, w: 620, h: 44, color: CYAN, size: 18)
        let positions: [(CGFloat, CGFloat)] = [
            (72, 706), (558, 706), (72, 816), (558, 816), (72, 926), (558, 926),
        ]
        for (i, name) in harnesses.enumerated() {
            let (hx, hy) = positions[i]
            fillRect(NSRect(x: hx, y: hy, width: 450, height: 84), CARD, radius: 16, stroke: CYAN.withAlphaComponent(0.7), lw: 2.0)
            drawText("✓  " + name, rect: NSRect(x: hx + 28, y: hy + 25, width: 400, height: 34), f: font(28, .bold), c: FG)
        }
        return
    }

    drawText("Native MCP Server — Wired Across 6 Agent Harnesses",
             rect: NSRect(x: 64, y: 108, width: 1792, height: 60), f: font(46, .heavy), c: FG)
    badge("$ parabok setup all   (preserves existing MCP entries)", x: 64, y: 178, w: 720, h: 40, color: EMERALD, size: 16)

    // Hub center
    let cx: CGFloat = 960, cy: CGFloat = 510
    radialGlow(cx: cx, cy: cy, r: 280, color: CYAN, alpha: 0.16)
    let pulse = CGFloat(sin(lt * 3.0) * 14)
    fillCircle(cx, cy, 138 + pulse, CYAN.withAlphaComponent(0.06), stroke: CYAN.withAlphaComponent(0.35), lw: 1.8)

    let spokes: [(CGFloat, CGFloat)] = [
        (290, 340), (290, 510), (290, 680),
        (1630, 340), (1630, 510), (1630, 680),
    ]
    for (i, (sx, sy)) in spokes.enumerated() {
        let a = CGFloat(clamp01((p - Double(i) * 0.08) * 3.0))
        line(NSPoint(x: cx, y: cy), NSPoint(x: sx, y: sy), CYAN.withAlphaComponent(0.65 * a), lw: 3.0)
        fillRect(NSRect(x: sx - 190, y: sy - 46, width: 380, height: 92), CARD.withAlphaComponent(a), radius: 18, stroke: EMERALD.withAlphaComponent(0.75 * a), lw: 2.0)
        drawText(harnesses[i], rect: NSRect(x: sx - 170, y: sy - 18, width: 340, height: 36), f: font(28, .bold), c: FG.withAlphaComponent(a), align: .center)
    }

    drawParabokLogo(cx: cx, cy: cy - 22, size: 156, progress: 1.0)
    badge("parabok mcp · stdio | HTTP :6589", x: cx - 220, y: cy + 78, w: 440, h: 42, color: GOLD, size: 15)

    fillRect(NSRect(x: 64, y: 816, width: 868, height: 84), CARD, radius: 16, stroke: BORDER, lw: 1.6)
    drawText("parabok tui   ·   Terminal frontier & diff explorer for humans", rect: NSRect(x: 100, y: 844, width: 800, height: 30), f: font(20, .semibold, mono: true), c: FG_SEC)
    fillRect(NSRect(x: 988, y: 816, width: 868, height: 84), CARD, radius: 16, stroke: BORDER, lw: 1.6)
    drawText("parabok web   ·   Read-only browser UI at 127.0.0.1:9420", rect: NSRect(x: 1024, y: 844, width: 800, height: 30), f: font(20, .semibold, mono: true), c: FG_SEC)
}

func drawRustHeadless(lt: Double, p: Double) {
    let targets: [(String, String, NSColor)] = [
        ("Linux x86_64", "gnu (glibc ≥ 2.35)", CYAN),
        ("Linux arm64", "gnu (glibc ≥ 2.35)", CYAN),
        ("Linux x86_64", "static musl", EMERALD),
        ("Linux arm64", "static musl", EMERALD),
        ("RPi armv7", "32-bit static musl", GOLD),
        ("macOS arm64", "Apple Silicon", FG),
        ("macOS x86_64", "Intel", FG),
        ("Windows x86_64", "MSVC + Scoop", PINK),
        ("Windows arm64", "native windows-11-arm", PINK),
    ]
    if isPortrait {
        drawText("Pure Rust.\nRuns Everywhere.", rect: NSRect(x: 64, y: 185, width: 952, height: 135), f: font(56, .heavy), c: FG, align: .center, lineSpacing: 4)
        var r = 0
        for i in 0..<9 {
            let colIdx = i % 3
            let rowIdx = i / 3
            let bx = 64 + CGFloat(colIdx) * 326
            let by = 356 + CGFloat(rowIdx) * 126
            let (t, s, c) = targets[i]
            fillRect(NSRect(x: bx, y: by, width: 300, height: 106), CARD, radius: 14, stroke: c.withAlphaComponent(0.65), lw: 1.6)
            drawText(t, rect: NSRect(x: bx + 16, y: by + 22, width: 268, height: 28), f: font(20, .bold), c: FG)
            drawText(s, rect: NSRect(x: bx + 16, y: by + 58, width: 268, height: 24), f: font(14, .semibold, mono: true), c: c)
            r += 1
        }
        fillRect(NSRect(x: 64, y: 760, width: 952, height: 320), CARD, radius: 22, stroke: GOLD, lw: 2.5)
        badge("3 -HEADLESS STATIC MUSL BUILDS", x: 100, y: 792, w: 500, h: 40, color: GOLD, size: 16)
        drawText("No web server · No web UI · No TUI\nBuilt for Cloud-Agent VMs, FROM scratch OCI\n(ghcr.io/samuraisatoshi/parabok) & Raspberry Pi.", rect: NSRect(x: 100, y: 860, width: 880, height: 160), f: font(28, .semibold), c: FG_SEC, lineSpacing: 10)
        return
    }

    drawText("Single Zero-Dependency Rust Binary — 9 Targets + 3 Headless",
             rect: NSRect(x: 64, y: 108, width: 1792, height: 60), f: font(44, .heavy), c: FG)

    // Left: 3x3 Target Grid
    fillRect(NSRect(x: 64, y: 204, width: 1080, height: 680), CARD, radius: 24, stroke: CYAN.withAlphaComponent(0.6), lw: 2.0)
    badge("9 BASE TARGETS  ·  SHA256SUMS VERIFIED", x: 100, y: 240, w: 470, h: 40, color: CYAN, size: 15)
    for (i, (t, s, c)) in targets.enumerated() {
        let colIdx = i % 3
        let rowIdx = i / 3
        let bx = 100 + CGFloat(colIdx) * 342
        let by = 314 + CGFloat(rowIdx) * 168
        let a = CGFloat(clamp01((p - Double(i) * 0.05) * 3.0))
        fillRect(NSRect(x: bx, y: by, width: 318, height: 138), PANEL.withAlphaComponent(a), radius: 16, stroke: c.withAlphaComponent(0.65 * a), lw: 1.8)
        drawText(t, rect: NSRect(x: bx + 22, y: by + 32, width: 274, height: 34), f: font(24, .heavy), c: FG.withAlphaComponent(a))
        drawText(s, rect: NSRect(x: bx + 22, y: by + 78, width: 274, height: 28), f: font(17, .semibold, mono: true), c: c.withAlphaComponent(a))
    }

    // Right: 3 Headless Cloud Builds
    fillRect(NSRect(x: 1184, y: 204, width: 672, height: 680), CARD, radius: 24, stroke: GOLD, lw: 2.6)
    badge("3  -HEADLESS  STATIC MUSL BUILDS", x: 1220, y: 240, w: 460, h: 40, color: GOLD, size: 15)
    drawText("Built with --no-default-features\nStrips web server, web UI, and TUI.", rect: NSRect(x: 1220, y: 306, width: 600, height: 74), f: font(24, .bold), c: FG, lineSpacing: 6)

    let cards = [
        ("Cloud-Agent VMs", "Gemini · GrokBot · Codex · Claude · Cursor", EMERALD),
        ("FROM scratch OCI", "ghcr.io/samuraisatoshi/parabok (amd64/arm64)", CYAN),
        ("Edge & Raspberry Pi", "64-bit aarch64 & 32-bit armv7 (zero glibc)", GOLD),
    ]
    var cy: CGFloat = 414
    for (title, sub, c) in cards {
        fillRect(NSRect(x: 1220, y: cy, width: 600, height: 122), PANEL, radius: 16, stroke: c.withAlphaComponent(0.65), lw: 1.8)
        drawText(title, rect: NSRect(x: 1248, y: cy + 22, width: 544, height: 34), f: font(26, .heavy), c: c)
        drawText(sub, rect: NSRect(x: 1248, y: cy + 64, width: 544, height: 30), f: font(17, .medium, mono: true), c: FG_SEC)
        cy += 146
    }
}

func drawCtaEndScreen(lt: Double, p: Double) {
    radialGlow(cx: CGFloat(W) / 2, cy: 380, r: 620, color: EMERALD, alpha: 0.14)
    drawParabokLogo(cx: CGFloat(W) / 2, cy: 256, size: 190, progress: 1.0)
    drawText("Explore Fearlessly.\nPromote Only the Best.", rect: NSRect(x: 180, y: 368, width: 1560, height: 192), f: font(60, .heavy), c: FG, align: .center, lineSpacing: 6)

    let installs = [
        ("macOS / Linux", "brew install samuraisatoshi/tap/parabok", CYAN),
        ("Windows x64 / ARM64", "scoop install samuraisatoshi/parabok", PINK),
        ("Cloud VMs / RPi", "curl -fsSL .../releases/latest/download/install.sh | bash", EMERALD),
        ("OCI (FROM scratch)", "ghcr.io/samuraisatoshi/parabok:latest", GOLD),
    ]
    for (i, (label, cmd, c)) in installs.enumerated() {
        let colIdx = i % 2
        let rowIdx = i / 2
        let x: CGFloat = 170 + CGFloat(colIdx) * 810
        let y: CGFloat = 574 + CGFloat(rowIdx) * 116
        fillRect(NSRect(x: x, y: y, width: 770, height: 92), CARD, radius: 16, stroke: c.withAlphaComponent(0.65), lw: 1.8)
        drawText(label, rect: NSRect(x: x + 28, y: y + 16, width: 700, height: 22), f: font(15, .bold, mono: true), c: c)
        drawText(cmd, rect: NSRect(x: x + 28, y: y + 46, width: 714, height: 28), f: font(19, .semibold, mono: true), c: FG)
    }

    fillRect(NSRect(x: 450, y: 836, width: 1020, height: 76), HEADER, radius: 38, stroke: CYAN, lw: 2.5)
    drawText("github.com/samuraisatoshi/parabok  ·  AGPL-3.0 + Commercial", rect: NSRect(x: 450, y: 856, width: 1020, height: 36), f: font(24, .heavy, mono: true), c: FG, align: .center)
    drawTopRibbon(x: 0, y: CGFloat(H) - 10, width: CGFloat(W), height: 10, progress: 1.0)
}

func drawCut3HookTikTok(lt: Double, p: Double) {
    radialGlow(cx: CGFloat(W) / 2, cy: 620, r: 540, color: EMERALD, alpha: 0.18)
    badge("PURE RUST · ZERO RUNTIME DEPS", x: 240, y: 270, w: 600, h: 52, color: GOLD, size: 21)
    drawParabokLogo(cx: 540, cy: 480, size: 210, progress: 1.0)
    drawText("MANY ATTEMPTS.\n1 COMMIT.", rect: NSRect(x: 70, y: 650, width: 940, height: 280), f: font(98, .heavy), c: FG, align: .center, lineSpacing: 8)
    badge("STAGE 2 OF A SOFTWARE FACTORY", x: 180, y: 990, w: 720, h: 56, color: EMERALD, size: 24)
    drawText("Watch the real CLI loop ↓", rect: NSRect(x: 100, y: 1120, width: 880, height: 48), f: font(32, .bold), c: CYAN, align: .center)
}

func drawVerticalOutro(headline: String, sub: String, cmd: String, accent: NSColor) {
    radialGlow(cx: CGFloat(W) / 2, cy: 640, r: 520, color: accent, alpha: 0.16)
    drawParabokLogo(cx: 540, cy: 430, size: 240, progress: 1.0)
    drawText("PARABOK", rect: NSRect(x: 120, y: 580, width: 840, height: 84), f: font(74, .heavy), c: FG, align: .center, tracking: 10)
    drawText(headline, rect: NSRect(x: 80, y: 688, width: 920, height: 110), f: font(44, .bold), c: accent, align: .center, lineSpacing: 6)
    fillRect(NSRect(x: 90, y: 860, width: 900, height: 92), CARD, radius: 20, stroke: accent, lw: 2.4)
    drawText(cmd, rect: NSRect(x: 110, y: 888, width: 860, height: 38), f: font(26, .heavy, mono: true), c: FG, align: .center)
    drawText(sub, rect: NSRect(x: 100, y: 1000, width: 880, height: 44), f: font(28, .semibold, mono: true), c: MUTED, align: .center)
}
