import AppKit
import CoreGraphics
import Foundation

// Full-bleed silent cold-open: fade from black -> polluted Git chaos -> sweep wave -> clean Pareto frontier & brand lockup

func drawColdOpen(lt: Double, p: Double) {
    let waveActive = p >= 0.44
    let waveProg = easeInOut((p - 0.44) / 0.30)
    let resolveAlpha = easeOut((p - 0.70) / 0.16)
    let ribbonProg = easeOut((p - 0.70) / 0.18)

    // 1. Background & dynamic ambient glow shifting from crimson chaos to cyan/emerald clarity
    BG.setFill()
    NSRect(x: 0, y: 0, width: CGFloat(W), height: CGFloat(H)).fill()
    radialGlow(cx: CGFloat(W) * 0.28, cy: CGFloat(H) * 0.56, r: CGFloat(W) * 0.48,
               color: CRIMSON, alpha: CGFloat(0.14 * (1.0 - waveProg)))
    radialGlow(cx: CGFloat(W) * 0.55, cy: CGFloat(H) * 0.34, r: CGFloat(W) * 0.50,
               color: CYAN, alpha: CGFloat(0.05 + 0.12 * waveProg))
    radialGlow(cx: CGFloat(W) * 0.76, cy: CGFloat(H) * 0.62, r: CGFloat(W) * 0.42,
               color: EMERALD, alpha: CGFloat(0.03 + 0.13 * waveProg))

    BORDER.withAlphaComponent(0.22).setFill()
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

    if isPortrait {
        drawColdOpenPortrait(p: p, waveActive: waveActive, waveProg: waveProg, resolveAlpha: resolveAlpha, ribbonProg: ribbonProg)
    } else {
        drawColdOpenLandscape(p: p, waveActive: waveActive, waveProg: waveProg, resolveAlpha: resolveAlpha, ribbonProg: ribbonProg)
    }

    // Smooth fade-in from pure black (0.00 -> 0.16)
    if p < 0.16 {
        let blackA = CGFloat(1.0 - easeOut(p / 0.16))
        NSColor.black.withAlphaComponent(blackA).setFill()
        NSRect(x: 0, y: 0, width: CGFloat(W), height: CGFloat(H)).fill()
    }

    // Smooth dissolve to BG right before Beat 1 (0.93 -> 1.00)
    if p > 0.93 {
        let outA = CGFloat(easeInOut((p - 0.93) / 0.07))
        BG.withAlphaComponent(outA).setFill()
        NSRect(x: 0, y: 0, width: CGFloat(W), height: CGFloat(H)).fill()
    }
}

private func drawColdOpenLandscape(p: Double, waveActive: Bool, waveProg: Double, resolveAlpha: Double, ribbonProg: Double) {
    // Layout shifts subtly down once brand lockup enters in Act 3
    let graphShiftY = CGFloat(resolveAlpha) * 145.0
    let graphX: CGFloat = 96
    let graphW: CGFloat = 1728
    let graphY: CGFloat = 176 + graphShiftY
    let graphH: CGFloat = 716 - graphShiftY

    let waveX = waveActive ? lerp(graphX - 60, graphX + graphW + 80, waveProg) : (graphX - 100)

    // Top Amazonian ribbon glides in during Act 3
    if ribbonProg > 0.01 {
        drawTopRibbon(x: 0, y: 0, width: CGFloat(W), height: 8, progress: ribbonProg)
    }

    // Status pill at top (flips from CRIMSON chaos to EMERALD clean commit)
    let pillAlpha = CGFloat(clamp01((p - 0.06) / 0.12) * (1.0 - resolveAlpha * 0.95))
    if pillAlpha > 0.02 {
        let resolved = waveProg > 0.50
        let pillText = resolved ? "PARETO FRONTIER  ·  1 CLEAN COMMIT" : "MANY AGENT ATTEMPTS  ·  POLLUTED git log"
        let pillCol = resolved ? EMERALD : CRIMSON
        let pillW: CGFloat = resolved ? 520 : 540
        let px = (CGFloat(W) - pillW) / 2
        fillRect(NSRect(x: px, y: 74, width: pillW, height: 50), pillCol.withAlphaComponent(0.14 * pillAlpha),
                 radius: 25, stroke: pillCol.withAlphaComponent(0.85 * pillAlpha), lw: 2.0)
        drawText(pillText, rect: NSRect(x: px + 16, y: 88, width: pillW - 32, height: 26),
                 f: font(19, .heavy, mono: true), c: pillCol.withAlphaComponent(pillAlpha), align: .center)
    }

    // Act 3: Brand Lockup (upper center, clean breathing room above transformed graph)
    if resolveAlpha > 0.01 {
        let ra = CGFloat(resolveAlpha)
        let lockY = lerp(42, 62, resolveAlpha)
        drawParabokLogo(cx: 650, cy: lockY + 96, size: 158, progress: resolveAlpha)
        drawText("PARABOK", rect: NSRect(x: 762, y: lockY + 12, width: 760, height: 82),
                 f: font(74, .heavy), c: FG.withAlphaComponent(ra), tracking: 9.0)
        drawText("Explore Many. Commit One.", rect: NSRect(x: 765, y: lockY + 96, width: 820, height: 48),
                 f: font(34, .heavy), c: EMERALD.withAlphaComponent(ra))
        drawText("Hypothesis Graph & Pareto Frontier Outside Git", rect: NSRect(x: 765, y: lockY + 148, width: 820, height: 34),
                 f: font(23, .medium), c: FG_SEC.withAlphaComponent(ra))
    }

    // Graph stage frame
    let stageStroke = waveProg > 0.55 ? EMERALD.withAlphaComponent(0.55) : CRIMSON.withAlphaComponent(0.45)
    fillRect(NSRect(x: graphX, y: graphY, width: graphW, height: graphH), CARD.withAlphaComponent(0.92),
             radius: 24, stroke: stageStroke, lw: 2.0)

    drawTransformationGraph(x: graphX + 36, y: graphY + 28, w: graphW - 72, h: graphH - 56,
                            p: p, waveX: waveX, waveActive: waveActive, waveProg: waveProg)

    // Transformation vertical beam
    if p >= 0.42 && p <= 0.78 {
        let beamA = CGFloat(sin(clamp01((p - 0.42) / 0.36) * Double.pi))
        let clampedX = max(graphX, min(graphX + graphW, waveX))
        radialGlow(cx: clampedX, cy: graphY + graphH * 0.48, r: 210, color: CYAN, alpha: 0.30 * beamA)
        radialGlow(cx: clampedX, cy: graphY + graphH * 0.48, r: 100, color: EMERALD, alpha: 0.35 * beamA)
        line(NSPoint(x: clampedX, y: graphY - 12), NSPoint(x: clampedX, y: graphY + graphH + 12),
             CYAN.withAlphaComponent(0.90 * beamA), lw: 4.5)
        line(NSPoint(x: clampedX, y: graphY - 12), NSPoint(x: clampedX, y: graphY + graphH + 12),
             FG.withAlphaComponent(0.95 * beamA), lw: 1.5)
    }

    // Bottom meter: raw trial noise (crimson) -> bounded summary (emerald)
    let meterY: CGFloat = 928
    let meterW: CGFloat = 1040
    let meterX = (CGFloat(W) - meterW) / 2
    let meterA = CGFloat(clamp01((p - 0.12) / 0.14))
    let cleanFrac = easeInOut((p - 0.50) / 0.24)
    let noiseFill = easeOut((p - 0.12) / 0.30) * 0.90
    let shownFrac = max(0.08, noiseFill * (1.0 - cleanFrac) + 0.16 * cleanFrac)
    let barCol = cleanFrac > 0.5 ? EMERALD : CRIMSON
    let barText = cleanFrac > 0.5 ? "BOUNDED SUMMARY  ·  CLEAN CONTEXT" : "CONTEXT POLLUTED  ·  RAW TRIAL NOISE"

    fillRect(NSRect(x: meterX, y: meterY, width: meterW, height: 64), HEADER.withAlphaComponent(meterA),
             radius: 32, stroke: barCol.withAlphaComponent(0.75 * meterA), lw: 2.0)
    fillRect(NSRect(x: meterX + 8, y: meterY + 8, width: (meterW - 16) * CGFloat(shownFrac), height: 48),
             barCol.withAlphaComponent(0.28 * meterA), radius: 24)
    fillRect(NSRect(x: meterX + 8, y: meterY + 8, width: (meterW - 16) * CGFloat(shownFrac), height: 48),
             barCol.withAlphaComponent(0.65 * meterA), radius: 24)
    drawText(barText, rect: NSRect(x: meterX + 20, y: meterY + 18, width: meterW - 40, height: 30),
             f: font(22, .heavy, mono: true), c: FG.withAlphaComponent(meterA), align: .center)
}

private func drawColdOpenPortrait(p: Double, waveActive: Bool, waveProg: Double, resolveAlpha: Double, ribbonProg: Double) {
    let graphX: CGFloat = 56
    let graphW: CGFloat = 968
    let graphY: CGFloat = 760
    let graphH: CGFloat = 740
    let waveX = waveActive ? lerp(graphX - 50, graphX + graphW + 60, waveProg) : (graphX - 80)

    if ribbonProg > 0.01 {
        drawTopRibbon(x: 0, y: 0, width: CGFloat(W), height: 10, progress: ribbonProg)
    }

    // Upper area: Problem headline -> Brand Lockup
    let headFade = CGFloat(clamp01((p - 0.06) / 0.14) * (1.0 - resolveAlpha))
    if headFade > 0.02 {
        badge("MANY AGENT ATTEMPTS  ·  POLLUTED git log", x: 150, y: 270, w: 780, h: 54,
              color: CRIMSON.withAlphaComponent(headFade), size: 22)
        drawText("Too many branches.\nPoisoned context.",
                 rect: NSRect(x: 64, y: 372, width: 952, height: 220),
                 f: font(74, .heavy), c: FG.withAlphaComponent(headFade), align: .center, lineSpacing: 8)
    }
    if resolveAlpha > 0.01 {
        let ra = CGFloat(resolveAlpha)
        drawParabokLogo(cx: 540, cy: 318, size: 196, progress: resolveAlpha)
        drawText("PARABOK", rect: NSRect(x: 120, y: 446, width: 840, height: 82),
                 f: font(74, .heavy), c: FG.withAlphaComponent(ra), align: .center, tracking: 10.0)
        drawText("Explore Many. Commit One.", rect: NSRect(x: 80, y: 544, width: 920, height: 52),
                 f: font(40, .heavy), c: EMERALD.withAlphaComponent(ra), align: .center)
        drawText("Hypothesis Graph & Pareto Frontier Outside Git", rect: NSRect(x: 80, y: 608, width: 920, height: 42),
                 f: font(26, .medium), c: FG_SEC.withAlphaComponent(ra), align: .center)
    }

    // Center graph card
    let stageStroke = waveProg > 0.55 ? EMERALD.withAlphaComponent(0.60) : CRIMSON.withAlphaComponent(0.45)
    fillRect(NSRect(x: graphX, y: graphY, width: graphW, height: graphH), CARD.withAlphaComponent(0.92),
             radius: 26, stroke: stageStroke, lw: 2.2)
    drawTransformationGraph(x: graphX + 26, y: graphY + 26, w: graphW - 52, h: graphH - 52,
                            p: p, waveX: waveX, waveActive: waveActive, waveProg: waveProg)

    if p >= 0.42 && p <= 0.78 {
        let beamA = CGFloat(sin(clamp01((p - 0.42) / 0.36) * Double.pi))
        let clampedX = max(graphX, min(graphX + graphW, waveX))
        radialGlow(cx: clampedX, cy: graphY + graphH * 0.48, r: 190, color: CYAN, alpha: 0.30 * beamA)
        line(NSPoint(x: clampedX, y: graphY - 12), NSPoint(x: clampedX, y: graphY + graphH + 12),
             CYAN.withAlphaComponent(0.90 * beamA), lw: 4.5)
        line(NSPoint(x: clampedX, y: graphY - 12), NSPoint(x: clampedX, y: graphY + graphH + 12),
             FG.withAlphaComponent(0.95 * beamA), lw: 1.5)
    }

    // Bottom meter
    let meterY: CGFloat = 1560
    let meterW: CGFloat = 920
    let meterX = (CGFloat(W) - meterW) / 2
    let meterA = CGFloat(clamp01((p - 0.12) / 0.14))
    let cleanFrac = easeInOut((p - 0.50) / 0.24)
    let noiseFill = easeOut((p - 0.12) / 0.30) * 0.90
    let shownFrac = max(0.08, noiseFill * (1.0 - cleanFrac) + 0.18 * cleanFrac)
    let barCol = cleanFrac > 0.5 ? EMERALD : CRIMSON
    let barText = cleanFrac > 0.5 ? "BOUNDED SUMMARY  ·  CLEAN CONTEXT" : "CONTEXT POLLUTED  ·  RAW TRIAL NOISE"
    fillRect(NSRect(x: meterX, y: meterY, width: meterW, height: 76), HEADER.withAlphaComponent(meterA),
             radius: 38, stroke: barCol.withAlphaComponent(0.80 * meterA), lw: 2.2)
    fillRect(NSRect(x: meterX + 8, y: meterY + 8, width: (meterW - 16) * CGFloat(shownFrac), height: 60),
             barCol.withAlphaComponent(0.72 * meterA), radius: 30)
    drawText(barText, rect: NSRect(x: meterX + 20, y: meterY + 22, width: meterW - 40, height: 34),
             f: font(24, .heavy, mono: true), c: FG.withAlphaComponent(meterA), align: .center)
}

private func drawTransformationGraph(x: CGFloat, y: CGFloat, w: CGFloat, h: CGFloat,
                                     p: Double, waveX: CGFloat, waveActive: Bool, waveProg: Double) {
    let mainY = y + h * 0.42
    let trayH: CGFloat = isPortrait ? 140 : 122
    let trayY = y + h - trayH - 4
    let count = 22
    let visible = max(3, Int(ceil(Double(count) * clamp01((p - 0.05) / 0.26))))
    let labels = ["try-01", "wip-fix", "agent-retry", "revert-2", "tmp-hack", "broken-diff", "patch-19", "retry-27", "dead-end", "hotfix-b"]

    // .parabok/ sandbox tray fades in as the wave sweeps across
    if waveProg > 0.05 {
        let ta = CGFloat(easeOut(waveProg / 0.55))
        fillRect(NSRect(x: x + 16, y: trayY, width: w - 32, height: trayH), PANEL.withAlphaComponent(0.78 * ta),
                 radius: 16, stroke: CYAN.withAlphaComponent(0.55 * ta), lw: 1.6, dashed: true)
        drawText(".parabok/  —  discarded attempts preserved offline · rejected with reasons",
                 rect: NSRect(x: x + 36, y: trayY + trayH - 36, width: w - 72, height: 24),
                 f: font(isPortrait ? 17 : 15, .semibold, mono: true), c: CYAN.withAlphaComponent(0.92 * ta), align: .center)
    }

    // Main trunk: fades from noisy slate to crisp EMERALD behind wave
    let rightEnd = x + w - 96
    line(NSPoint(x: x + 28, y: mainY), NSPoint(x: rightEnd, y: mainY), FG_SEC.withAlphaComponent(0.32), lw: 3.5)
    if waveActive {
        let cleanEnd = max(x + 28, min(rightEnd, waveX))
        line(NSPoint(x: x + 28, y: mainY), NSPoint(x: cleanEnd, y: mainY), EMERALD.withAlphaComponent(0.95), lw: 5.5)
    }

    // Collect transformed Pareto frontier points
    let frontierIndices = [5, 11, 16, 20]
    var frontierPts: [NSPoint] = []
    let frontierYs: [CGFloat] = [y + h * 0.28, y + h * 0.16, y + h * 0.22, mainY]

    for i in 0..<visible {
        let frac = CGFloat(i) / CGFloat(max(1, count - 1))
        let bx = x + 52 + frac * (w - 178)
        let dir: CGFloat = (i % 2 == 0) ? -1.0 : 1.0
        let amp = h * (0.14 + CGFloat((i * 41) % 21) / 100.0)
        let chaosY = max(y + 34, min(y + h - 52, mainY + dir * amp))
        let m = waveActive ? clamp01((waveX - bx) / 220.0) : 0.0

        let isHero = (i == count - 1)
        let fIdx = frontierIndices.firstIndex(of: i)

        if let fi = fIdx {
            let targetY = frontierYs[fi]
            let py = lerp(chaosY, targetY, easeInOut(m))
            frontierPts.append(NSPoint(x: bx, y: py))
            let nodeCol = m > 0.35 ? ([CYAN, EMERALD, GOLD, EMERALD][fi]) : CRIMSON
            let r: CGFloat = m > 0.35 ? 11.5 : 7.5
            fillCircle(bx, py, r, nodeCol, stroke: BG, lw: 2.0)
            if fi == 1 && m > 0.55 {
                let fa = CGFloat(clamp01((m - 0.55) / 0.35))
                badge("on_frontier", x: bx - 72, y: py - 50, w: 144, h: 28, color: GOLD.withAlphaComponent(fa), size: 12)
            }
            continue
        }

        if isHero {
            let py = lerp(chaosY, mainY, easeInOut(m))
            let c = m > 0.35 ? EMERALD : FG
            fillCircle(bx, py, m > 0.35 ? 15 : 10, c, stroke: FG, lw: 3.0)
            if m > 0.45 {
                let ha = CGFloat(clamp01((m - 0.45) / 0.35))
                fillRect(NSRect(x: bx - 84, y: py + 24, width: 168, height: 34), EMERALD.withAlphaComponent(0.95 * ha), radius: 17)
                drawText("1 CLEAN COMMIT", rect: NSRect(x: bx - 80, y: py + 31, width: 160, height: 22),
                         f: font(13, .heavy, mono: true), c: BG.withAlphaComponent(ha), align: .center)
            }
            continue
        }

        // Failed / zombie branch -> smoothly folds down into .parabok/ tray
        let tidyY = trayY + 34 + CGFloat((i % 2) * 26)
        let curY = lerp(chaosY, tidyY, easeInOut(m))
        let colBase: NSColor = (i % 3 == 0) ? CRIMSON : (i % 5 == 0 ? PINK : SLATE)
        let alpha = CGFloat(1.0 - m * 0.45)

        if m < 0.72 {
            let path = NSBezierPath()
            path.move(to: NSPoint(x: bx - 32, y: mainY))
            path.curve(to: NSPoint(x: bx, y: curY),
                       controlPoint1: NSPoint(x: bx - 12, y: mainY),
                       controlPoint2: NSPoint(x: bx - 18, y: curY))
            path.line(to: NSPoint(x: bx + 28, y: curY))
            colBase.withAlphaComponent(alpha * 0.85 * CGFloat(1.0 - m)).setStroke()
            path.lineWidth = 2.4
            path.stroke()
        }
        let dotCol = m > 0.55 ? SLATE : colBase
        fillCircle(bx, curY, m > 0.55 ? 6.0 : 7.5, dotCol.withAlphaComponent(alpha), stroke: BG.withAlphaComponent(alpha), lw: 1.5)

        // Show noisy git branch labels before wave hits
        if i % 2 == 0 && m < 0.48 {
            let lbl = labels[(i / 2) % labels.count]
            let la = CGFloat(1.0 - m * 2.1)
            drawText(lbl, rect: NSRect(x: bx - 44, y: curY + (dir < 0 ? -24 : 10), width: 108, height: 18),
                     f: font(12, .semibold, mono: true), c: (i % 3 == 0 ? CRIMSON : MUTED).withAlphaComponent(la), align: .center)
        }
    }

    // Draw glowing Pareto frontier curve connecting elevated contenders
    if frontierPts.count >= 2 && waveProg > 0.25 {
        let arcA = CGFloat(clamp01((waveProg - 0.25) / 0.45))
        let arc = NSBezierPath()
        arc.move(to: frontierPts[0])
        for j in 1..<frontierPts.count {
            let prev = frontierPts[j - 1]
            let curr = frontierPts[j]
            let midX = (prev.x + curr.x) / 2
            arc.curve(to: curr, controlPoint1: NSPoint(x: midX, y: prev.y), controlPoint2: NSPoint(x: midX, y: curr.y))
        }
        arc.lineWidth = 4.5
        arc.lineCapStyle = .round
        CYAN.withAlphaComponent(0.92 * arcA).setStroke()
        arc.stroke()
    }

    // main label at right end
    drawText("main", rect: NSRect(x: rightEnd + 10, y: mainY - 12, width: 76, height: 24),
             f: font(16, .heavy, mono: true), c: waveProg > 0.65 ? EMERALD : MUTED)
}
