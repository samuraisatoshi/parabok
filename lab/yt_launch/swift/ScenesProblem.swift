import AppKit
import CoreGraphics
import Foundation

// Chapter 1 — The Real Problem (+ X and Reels vertical hooks)

func drawGitPollution(lt: Double, p: Double) {
    let shatter = clamp01((p - 0.72) / 0.18)
    if isPortrait {
        drawText("Dozens of branches.\nOne poisoned context.", rect: NSRect(x: 64, y: 185, width: 952, height: 140), f: font(56, .heavy), c: FG, align: .center, lineSpacing: 6)
        fillRect(NSRect(x: 64, y: 350, width: 952, height: 420), CARD, radius: 22, stroke: CRIMSON.withAlphaComponent(0.55), lw: 2.0)
        badge("POLLUTED git log", x: 96, y: 378, w: 250, h: 36, color: CRIMSON, size: 15)
        drawChaoticDag(x: 96, y: 440, w: 888, h: 300, lt: lt, p: p, shatter: shatter)

        fillRect(NSRect(x: 64, y: 805, width: 952, height: 300), CARD, radius: 22, stroke: CRIMSON.withAlphaComponent(0.55), lw: 2.0)
        drawContextNoiseMeter(x: 110, y: 840, w: 860, h: 230, p: p, horizontal: true)
        return
    }

    drawText("What happens when coding agents commit every trial?",
             rect: NSRect(x: 64, y: 108, width: 1792, height: 64), f: font(46, .heavy), c: FG)
    drawText("Zombie branches pollute git log and poison the next LLM's context window.",
             rect: NSRect(x: 64, y: 174, width: 1792, height: 36), f: font(24, .medium), c: MUTED)

    // Left: Chaotic Git DAG
    fillRect(NSRect(x: 64, y: 240, width: 1100, height: 660), CARD, radius: 22, stroke: CRIMSON.withAlphaComponent(0.50), lw: 1.8)
    badge("git log --graph --all  (unbounded agent trials)", x: 96, y: 270, w: 480, h: 36, color: CRIMSON, size: 14)
    drawChaoticDag(x: 96, y: 340, w: 1036, h: 520, lt: lt, p: p, shatter: shatter)

    if shatter > 0.1 {
        let qa = CGFloat(shatter)
        fillRect(NSRect(x: 660, y: 540, width: 220, height: 66), CARD.withAlphaComponent(qa), radius: 14, stroke: GOLD.withAlphaComponent(qa), lw: 2.2)
        drawText("?  WHY", rect: NSRect(x: 660, y: 556, width: 220, height: 36), f: font(28, .heavy, mono: true), c: GOLD.withAlphaComponent(qa), align: .center)
    }

    // Right: LLM Context Window meter filling with noise
    fillRect(NSRect(x: 1200, y: 240, width: 656, height: 660), CARD, radius: 22, stroke: CRIMSON.withAlphaComponent(0.50), lw: 1.8)
    drawContextNoiseMeter(x: 1244, y: 280, w: 568, h: 580, p: p, horizontal: false)
}

private func drawChaoticDag(x: CGFloat, y: CGFloat, w: CGFloat, h: CGFloat, lt: Double, p: Double, shatter: Double) {
    let mainY = y + h * 0.50
    let count = 18
    let visible = max(2, Int(ceil(Double(count) * clamp01(p / 0.65))))
    let labels = ["try-01", "wip-fix", "agent-04", "revert-2", "retry-09", "hotfix-b", "tmp-14", "try-18", "revert-v3", "agent-22", "patch-27", "wip-29"]

    line(NSPoint(x: x + 20, y: mainY), NSPoint(x: x + w - 40, y: mainY), FG_SEC.withAlphaComponent(0.45), lw: 4)
    for i in 0..<visible {
        let frac = CGFloat(i) / CGFloat(max(1, count - 1))
        let bx = x + 36 + frac * (w - 96)
        let dir: CGFloat = (i % 2 == 0) ? -1.0 : 1.0
        let amp = h * (0.16 + CGFloat((i * 37) % 25) / 100.0)
        let by = mainY + dir * amp
        let isWinner = (i == count - 1)
        let alpha = isWinner ? 1.0 : CGFloat(1.0 - shatter * 0.85)
        let c = isWinner ? FG : ((i % 3 == 0) ? CRIMSON : SLATE)
        let path = NSBezierPath()
        path.move(to: NSPoint(x: bx - 30, y: mainY))
        path.curve(to: NSPoint(x: bx, y: by), controlPoint1: NSPoint(x: bx - 10, y: mainY), controlPoint2: NSPoint(x: bx - 16, y: by))
        path.line(to: NSPoint(x: bx + 28, y: by))
        c.withAlphaComponent(alpha * 0.85).setStroke()
        path.lineWidth = isWinner ? 3.5 : 2.2
        path.stroke()
        fillCircle(bx, by, isWinner ? 10 : 7, c.withAlphaComponent(alpha), stroke: BG.withAlphaComponent(alpha), lw: 1.5)
        if i % 2 == 0 && !isWinner {
            let lbl = labels[(i / 2) % labels.count]
            drawText(lbl, rect: NSRect(x: bx - 32, y: by + (dir < 0 ? -24 : 10), width: 90, height: 18), f: font(12, .medium, mono: true), c: (i % 3 == 0 ? CRIMSON : MUTED).withAlphaComponent(alpha))
        }
    }
    fillCircle(x + w - 58, mainY, 13, FG, stroke: EMERALD, lw: 3.0)
    drawText("main", rect: NSRect(x: x + w - 108, y: mainY + 20, width: 100, height: 22), f: font(14, .bold, mono: true), c: EMERALD, align: .center)
}

private func drawContextNoiseMeter(x: CGFloat, y: CGFloat, w: CGFloat, h: CGFloat, p: Double, horizontal: Bool) {
    let pct = 18.0 + 76.0 * easeOut(p / 0.62)
    drawText("NEXT LLM CONTEXT WINDOW", rect: NSRect(x: x, y: y, width: w, height: 28), f: font(18, .bold, mono: true), c: FG_SEC)
    drawText("UNBOUNDED NOISE", rect: NSRect(x: x, y: y + 32, width: w, height: 50), f: font(38, .heavy, mono: true), c: CRIMSON)
    if horizontal {
        let bx = x, by = y + 96, bw = w, bh: CGFloat = 52
        fillRect(NSRect(x: bx, y: by, width: bw, height: bh), PANEL, radius: 12, stroke: BORDER, lw: 1.5)
        fillRect(NSRect(x: bx + 4, y: by + 4, width: (bw - 8) * CGFloat(pct / 100.0), height: bh - 8), CRIMSON.withAlphaComponent(0.82), radius: 9)
        let tags = ["broken assumptions", "stale diffs", "zombie refs"]
        var tx = x
        for tag in tags {
            badge(tag, x: tx, y: y + 170, w: 265, h: 42, color: CRIMSON, size: 16)
            tx += 292
        }
    } else {
        let meterX = x + 36, meterY = y + 112, meterW: CGFloat = 130, meterH = h - 140
        fillRect(NSRect(x: meterX, y: meterY, width: meterW, height: meterH), PANEL, radius: 14, stroke: BORDER, lw: 1.5)
        let fillH = (meterH - 12) * CGFloat(pct / 100.0)
        fillRect(NSRect(x: meterX + 6, y: meterY + meterH - 6 - fillH, width: meterW - 12, height: fillH), CRIMSON.withAlphaComponent(0.85), radius: 10)
        let items = [("broken assumptions", CRIMSON), ("stale diffs", CRIMSON), ("dead branches", GOLD), ("repeated errors", PINK), ("lost rationale", MUTED)]
        var iy = meterY + 18
        for (label, c) in items {
            let a = CGFloat(clamp01((p - Double(items.firstIndex { $0.0 == label }!) * 0.1) * 3.0))
            fillRect(NSRect(x: meterX + meterW + 30, y: iy, width: w - meterW - 44, height: 60), PANEL.withAlphaComponent(a), radius: 12, stroke: c.withAlphaComponent(0.55 * a), lw: 1.4)
            drawText("×  " + label, rect: NSRect(x: meterX + meterW + 52, y: iy + 18, width: w - meterW - 76, height: 28), f: font(20, .semibold, mono: true), c: c.withAlphaComponent(a))
            iy += 78
        }
    }
}

func drawAnthropicScion(lt: Double, p: Double) {
    let e = easeOut(p / 0.45)
    if isPortrait {
        badge("ANTHROPIC ENGINEERING · OCT 13, 2026", x: 140, y: 185, w: 800, h: 46, color: GOLD, size: 19)
        drawText("When Coding Agents\nBroke Classic Git", rect: NSRect(x: 64, y: 256, width: 952, height: 140), f: font(56, .heavy), c: FG, align: .center, lineSpacing: 4)
        fillRect(NSRect(x: 64, y: 422, width: 952, height: 390), CARD, radius: 22, stroke: BORDER, lw: 1.8)
        drawScionChart(x: 112, y: 462, w: 856, h: 310, p: p)
        kpiCard(64, 845, 300, 175, title: "MERGES/DAY", value: "30,401", sub: "12× surge (Scion)", accent: GOLD, alpha: CGFloat(e))
        kpiCard(390, 845, 300, 175, title: "HISTORY", value: "~100 GB", sub: "Monorepo", accent: PINK, alpha: CGFloat(e))
        kpiCard(716, 845, 300, 175, title: "CHECKOUTS", value: "25M", sub: "Per day in CI", accent: CYAN, alpha: CGFloat(e))
        drawText("Source: Anthropic Engineering report (not measured by Parabok).", rect: NSRect(x: 64, y: 1044, width: 952, height: 28), f: font(16, .medium, mono: true), c: MUTED, align: .center)
        return
    }

    badge("ANTHROPIC ENGINEERING · OCT 13, 2026 · \"Redesigning source control at Anthropic\"", x: 64, y: 104, w: 1080, h: 40, color: GOLD, size: 15)
    drawText("When Coding Agents Outgrew Classic Git — Enter Scion",
             rect: NSRect(x: 64, y: 158, width: 1792, height: 60), f: font(46, .heavy), c: FG)

    fillRect(NSRect(x: 64, y: 248, width: 1160, height: 610), CARD, radius: 22, stroke: BORDER, lw: 1.8)
    drawScionChart(x: 120, y: 300, w: 1048, h: 500, p: p)

    let merges = Int(2500.0 + (30401.0 - 2500.0) * easeOut(p / 0.55))
    let nf = NumberFormatter(); nf.locale = Locale(identifier: "en_US"); nf.numberStyle = .decimal
    let mStr = nf.string(from: NSNumber(value: merges)) ?? "30,401"
    kpiCard(1268, 248, 588, 185, title: "DAILY MONOREPO MERGES (SEP 9, 2026)", value: mStr, sub: "Up 12× from ~2,500 merges/day", accent: GOLD, alpha: CGFloat(e))
    kpiCard(1268, 460, 588, 185, title: "MAIN BRANCH HISTORY", value: "~100 GB", sub: "Internal closed-source Scion replacement", accent: PINK, alpha: CGFloat(e))
    kpiCard(1268, 672, 588, 185, title: "DAILY CI CHECKOUTS", value: "25M / day", sub: "Anthropic report — not measured by Parabok", accent: CYAN, alpha: CGFloat(e))
    drawText("Source: anthropic.com/engineering/redesigning-source-control (Oct 13, 2026)", rect: NSRect(x: 64, y: 882, width: 1792, height: 26), f: font(16, .medium, mono: true), c: MUTED)
}

private func drawScionChart(x: CGFloat, y: CGFloat, w: CGFloat, h: CGFloat, p: Double) {
    let baseY = y + h - 56
    let topY = y + 48
    let plotH = baseY - topY
    line(NSPoint(x: x, y: baseY), NSPoint(x: x + w, y: baseY), BORDER, lw: 2)
    // Classic Git ceiling dashed line
    let ceilY = baseY - plotH * 0.28
    line(NSPoint(x: x, y: ceilY), NSPoint(x: x + w, y: ceilY), CRIMSON.withAlphaComponent(0.75), lw: 2.0, dashed: true)
    drawText("Classic Git scale ceiling (~2,500 merges/day)", rect: NSRect(x: x + 12, y: ceilY - 30, width: 520, height: 24), f: font(16, .semibold, mono: true), c: CRIMSON)

    let prog = clamp01(p / 0.58)
    let pts: [Double] = [0.08, 0.09, 0.11, 0.14, 0.20, 0.28, 0.42, 0.58, 0.74, 0.96]
    let path = NSBezierPath()
    let area = NSBezierPath()
    area.move(to: NSPoint(x: x, y: baseY))
    for (i, v) in pts.enumerated() {
        let fx = Double(i) / Double(pts.count - 1)
        if fx > prog && i > 0 { break }
        let px = x + CGFloat(fx) * w
        let py = baseY - CGFloat(v) * plotH
        if i == 0 { path.move(to: NSPoint(x: px, y: py)) } else { path.line(to: NSPoint(x: px, y: py)) }
        area.line(to: NSPoint(x: px, y: py))
    }
    let endX = x + CGFloat(prog) * w
    area.line(to: NSPoint(x: endX, y: baseY))
    area.close()
    GOLD.withAlphaComponent(0.18).setFill()
    area.fill()
    path.lineWidth = 5.0
    path.lineCapStyle = .round
    path.lineJoinStyle = .round
    GOLD.setStroke()
    path.stroke()
    drawText("May 2026", rect: NSRect(x: x, y: baseY + 12, width: 160, height: 24), f: font(16, .medium, mono: true), c: MUTED)
    drawText("Sep 9, 2026", rect: NSRect(x: x + w - 160, y: baseY + 12, width: 160, height: 24), f: font(16, .medium, mono: true), c: GOLD, align: .right)
}

func drawMissingLayer(lt: Double, p: Double) {
    let qs = [
        ("1", "Which hypotheses still compete?"),
        ("2", "What metrics did each attempt score?"),
        ("3", "Why was that dead end rejected?"),
    ]
    if isPortrait {
        drawText("Scion fixes scale.\nNot exploration.", rect: NSRect(x: 64, y: 185, width: 952, height: 135), f: font(56, .heavy), c: FG, align: .center, lineSpacing: 4)
        fillRect(NSRect(x: 64, y: 345, width: 952, height: 230), CARD, radius: 22, stroke: CYAN.withAlphaComponent(0.65), lw: 2.0)
        badge("GIT / SCION  ·  INTEGRATION PLANE", x: 98, y: 374, w: 460, h: 38, color: CYAN, size: 15)
        drawText("✓  Changesets & blame\n✓  Sparse checkouts\n✓  19 ms status (Anthropic report)", rect: NSRect(x: 100, y: 428, width: 880, height: 120), f: font(28, .semibold), c: EMERALD, lineSpacing: 10)

        fillRect(NSRect(x: 64, y: 615, width: 952, height: 485), CARD.withAlphaComponent(0.7), radius: 22, stroke: GOLD, lw: 3.0, dashed: true)
        badge("???  MISSING LAYER BEFORE HISTORY", x: 98, y: 648, w: 480, h: 40, color: GOLD, size: 16)
        var qy: CGFloat = 716
        for (idx, (num, text)) in qs.enumerated() {
            let a = CGFloat(clamp01((p - Double(idx) * 0.16) * 3.0))
            fillRect(NSRect(x: 100, y: qy, width: 880, height: 96), PANEL.withAlphaComponent(a), radius: 16, stroke: GOLD.withAlphaComponent(0.55 * a), lw: 1.6)
            drawText("\(num).  \(text)", rect: NSRect(x: 130, y: qy + 28, width: 820, height: 44), f: font(30, .bold), c: FG.withAlphaComponent(a))
            qy += 118
        }
        return
    }

    drawText("Even Scion Leaves a Missing Layer Before History",
             rect: NSRect(x: 64, y: 112, width: 1792, height: 64), f: font(46, .heavy), c: FG)
    drawText("Integration systems track what landed—not what competed or why dead ends died.",
             rect: NSRect(x: 64, y: 178, width: 1792, height: 34), f: font(24, .medium), c: MUTED)

    // Left: Missing Layer dashed slot
    fillRect(NSRect(x: 64, y: 256, width: 930, height: 610), CARD.withAlphaComponent(0.75), radius: 24, stroke: GOLD, lw: 3.0, dashed: true)
    badge("???  MISSING LAYER BEFORE HISTORY", x: 104, y: 294, w: 460, h: 42, color: GOLD, size: 16)
    var qy: CGFloat = 376
    for (idx, (num, text)) in qs.enumerated() {
        let a = CGFloat(clamp01((p - Double(idx) * 0.18) * 2.8))
        fillRect(NSRect(x: 104, y: qy, width: 850, height: 124), PANEL.withAlphaComponent(a), radius: 18, stroke: GOLD.withAlphaComponent(0.55 * a), lw: 1.6)
        badge(num, x: 132, y: qy + 40, w: 44, h: 44, color: GOLD, size: 22)
        drawText(text, rect: NSRect(x: 198, y: qy + 40, width: 730, height: 46), f: font(30, .bold), c: FG.withAlphaComponent(a))
        qy += 154
    }

    // Arrow pointing right
    line(NSPoint(x: 1018, y: 560), NSPoint(x: 1084, y: 560), GOLD, lw: 5)
    drawText("→", rect: NSRect(x: 1054, y: 526, width: 50, height: 50), f: font(44, .bold), c: GOLD)

    // Right: Git / Scion
    fillRect(NSRect(x: 1120, y: 256, width: 736, height: 610), CARD, radius: 24, stroke: CYAN.withAlphaComponent(0.65), lw: 2.0)
    badge("GIT / SCION · INTEGRATION PLANE", x: 1160, y: 294, w: 420, h: 42, color: CYAN, size: 15)
    let checks = [
        ("Changesets & blame", "Who changed line 42?"),
        ("Sparse checkouts", "Fast reads at monorepo scale"),
        ("19 ms status", "Reported by Anthropic (Scion)"),
        ("Closed / internal", "Scion is not open source"),
    ]
    var cy: CGFloat = 376
    for (title, sub) in checks {
        let isWarn = title.contains("Closed")
        let c = isWarn ? PINK : EMERALD
        fillRect(NSRect(x: 1160, y: cy, width: 656, height: 96), PANEL, radius: 16, stroke: c.withAlphaComponent(0.4), lw: 1.4)
        drawText((isWarn ? "!  " : "✓  ") + title, rect: NSRect(x: 1190, y: cy + 16, width: 600, height: 34), f: font(25, .bold), c: c)
        drawText(sub, rect: NSRect(x: 1228, y: cy + 54, width: 560, height: 26), f: font(18, .medium), c: MUTED)
        cy += 118
    }
}

// Vertical 3-second scroll-stopper hooks for X and Instagram Reels
func drawCut1HookX(lt: Double, p: Double) {
    radialGlow(cx: CGFloat(W) / 2, cy: 620, r: 520, color: GOLD, alpha: 0.16)
    badge("ANTHROPIC ENGINEERING · OCT 2026", x: 240, y: 280, w: 600, h: 52, color: GOLD, size: 20)
    kpiCard(110, 390, 860, 260, title: "DAILY MONOREPO MERGES", value: "30,401", sub: "Reported by Anthropic (Oct 2026) — Scion", accent: GOLD)
    drawText("EVEN SCION\nDOESN'T\nSOLVE THIS.", rect: NSRect(x: 70, y: 740, width: 940, height: 420), f: font(102, .heavy), c: FG, align: .center, lineSpacing: 8)
    drawText("Watch the missing layer before git commit →", rect: NSRect(x: 90, y: 1220, width: 900, height: 50), f: font(30, .semibold), c: CYAN, align: .center)
}

func drawCut2HookReels(lt: Double, p: Double) {
    radialGlow(cx: CGFloat(W) / 2, cy: 620, r: 520, color: CRIMSON, alpha: 0.18)
    badge("CONTEXT WINDOW ALERT", x: 300, y: 260, w: 480, h: 52, color: CRIMSON, size: 22)
    fillRect(NSRect(x: 110, y: 360, width: 860, height: 150), CARD, radius: 22, stroke: CRIMSON, lw: 3.0)
    fillRect(NSRect(x: 124, y: 374, width: 780, height: 122), CRIMSON.withAlphaComponent(0.85), radius: 16)
    drawText("CONTEXT OVERFLOW", rect: NSRect(x: 124, y: 404, width: 780, height: 64), f: font(50, .heavy, mono: true), c: FG, align: .center)
    drawText("YOUR git log\nIS POISONING\nYOUR AGENT.", rect: NSRect(x: 70, y: 610, width: 940, height: 420), f: font(96, .heavy), c: FG, align: .center, lineSpacing: 10)
    drawText("Keep only signal, not failed diffs ↓", rect: NSRect(x: 120, y: 1120, width: 840, height: 52), f: font(32, .bold), c: EMERALD, align: .center)
}
