import AppKit
import CoreGraphics
import Foundation

// Chapters 2 & 3 — The Parabok Idea + Pareto Frontier & LLM Memory

func drawEtymologyPlanes(lt: Double, p: Double) {
    let reveal = easeOut(p / 0.25)
    let split = easeInOut((p - 0.24) / 0.22)

    if isPortrait {
        drawParabokLogo(cx: 540, cy: 270, size: 165, progress: reveal)
        drawText("PARABOK", rect: NSRect(x: 120, y: 365, width: 840, height: 64), f: font(58, .heavy), c: FG, align: .center, tracking: 8)
        drawText("Old Tupi: \"to select, sift the good from the flawed\"", rect: NSRect(x: 80, y: 432, width: 920, height: 34), f: italicFont(25), c: GOLD, align: .center)

        fillRect(NSRect(x: 72, y: 510, width: 936, height: 245), CARD, radius: 22, stroke: EMERALD.withAlphaComponent(0.7), lw: 2.2)
        badge("EXPLORATION PLANE · PARABOK", x: 108, y: 538, w: 460, h: 38, color: EMERALD, size: 15)
        drawText("Competing hypotheses, metrics & dead ends.\nAll failed trials stay inside .parabok/.", rect: NSRect(x: 108, y: 598, width: 860, height: 120), f: font(28, .semibold), c: FG, lineSpacing: 8)

        badge("▼  promote (on_frontier gate)  ▼", x: 250, y: 780, w: 580, h: 48, color: GOLD, size: 19)

        fillRect(NSRect(x: 72, y: 855, width: 936, height: 230), CARD, radius: 22, stroke: CYAN.withAlphaComponent(0.7), lw: 2.2)
        badge("INTEGRATION PLANE · GIT / SCION", x: 108, y: 884, w: 460, h: 38, color: CYAN, size: 15)
        drawText("Approved trees only.\nClean linear history, zero agent noise.", rect: NSRect(x: 108, y: 944, width: 860, height: 110), f: font(28, .semibold), c: FG, lineSpacing: 8)
        return
    }

    if split < 0.05 {
        radialGlow(cx: CGFloat(W) / 2, cy: 480, r: 540, color: EMERALD, alpha: 0.14)
        drawParabokLogo(cx: CGFloat(W) / 2, cy: 380, size: 280, progress: reveal)
        drawText("PARABOK", rect: NSRect(x: 360, y: 556, width: 1200, height: 96), f: font(84, .heavy), c: FG, align: .center, tracking: 14)
        drawText("parabok — \"to select, sift the good from the flawed\"", rect: NSRect(x: 360, y: 660, width: 1200, height: 42), f: italicFont(30), c: GOLD, align: .center)
        drawText("Old Tupi · Indigenous language of Brazil, root of Amazonian Nheengatu", rect: NSRect(x: 360, y: 710, width: 1200, height: 34), f: font(21, .medium), c: MUTED, align: .center)
        return
    }

    let a = CGFloat(split)
    drawParabokLogo(cx: 132, cy: 170, size: 88, progress: 1.0)
    drawText("PARABOK", rect: NSRect(x: 196, y: 126, width: 520, height: 52), f: font(44, .heavy), c: FG, tracking: 6)
    drawText("Old Tupi: \"to select, sift the good from the flawed\"", rect: NSRect(x: 196, y: 180, width: 820, height: 30), f: italicFont(22), c: GOLD)

    // Left: Exploration Plane
    fillRect(NSRect(x: 64, y: 264, width: 820, height: 580), CARD.withAlphaComponent(a), radius: 24, stroke: EMERALD.withAlphaComponent(0.75 * a), lw: 2.2)
    badge("EXPLORATION PLANE · PARABOK (.parabok/)", x: 100, y: 300, w: 510, h: 40, color: EMERALD, size: 15)
    let nodes: [(CGFloat, CGFloat, NSColor)] = [
        (150, 560, INDIGO), (280, 480, SLATE), (320, 650, CRIMSON),
        (430, 430, EMERALD), (540, 520, CYAN), (620, 640, GOLD),
        (450, 710, SLATE), (720, 470, EMERALD), (760, 600, CYAN),
    ]
    let edges = [(0, 1), (0, 2), (1, 3), (1, 4), (2, 6), (3, 7), (4, 8), (4, 5), (0, 6)]
    for (i, j) in edges {
        let p1 = NSPoint(x: nodes[i].0, y: nodes[i].1)
        let p2 = NSPoint(x: nodes[j].0, y: nodes[j].1)
        line(p1, p2, BORDER_SUB.withAlphaComponent(a), lw: 3.0)
    }
    for (nx, ny, nc) in nodes {
        fillCircle(nx, ny, nc == SLATE ? 14 : 18, nc.withAlphaComponent(a), stroke: BG, lw: 3.0)
    }
    drawText("All non-promoted attempts stay auditable here", rect: NSRect(x: 104, y: 780, width: 740, height: 32), f: font(20, .semibold, mono: true), c: MUTED.withAlphaComponent(a), align: .center)

    // Center golden promote gate
    fillRect(NSRect(x: 916, y: 454, width: 170, height: 200), PANEL.withAlphaComponent(a), radius: 18, stroke: GOLD.withAlphaComponent(a), lw: 2.8)
    drawText("promote", rect: NSRect(x: 916, y: 492, width: 170, height: 34), f: font(22, .heavy, mono: true), c: GOLD.withAlphaComponent(a), align: .center)
    drawText("→", rect: NSRect(x: 916, y: 526, width: 170, height: 54), f: font(46, .heavy), c: EMERALD.withAlphaComponent(a), align: .center)
    drawText("frontier\ngate", rect: NSRect(x: 916, y: 582, width: 170, height: 54), f: font(16, .semibold, mono: true), c: FG_SEC.withAlphaComponent(a), align: .center)

    // Right: Integration Plane
    fillRect(NSRect(x: 1118, y: 264, width: 738, height: 580), CARD.withAlphaComponent(a), radius: 24, stroke: CYAN.withAlphaComponent(0.75 * a), lw: 2.2)
    badge("INTEGRATION PLANE · GIT / SCION", x: 1154, y: 300, w: 430, h: 40, color: CYAN, size: 15)
    let railY: CGFloat = 554
    line(NSPoint(x: 1190, y: railY), NSPoint(x: 1780, y: railY), CYAN.withAlphaComponent(0.65 * a), lw: 6)
    let commits = [("c1a4", 1240), ("d8b2", 1400), ("e9f0", 1560), ("a4f9*", 1720)]
    for (hash, cx) in commits {
        let isNew = hash.hasSuffix("*")
        fillCircle(CGFloat(cx), railY, isNew ? 28 : 22, (isNew ? EMERALD : INDIGO).withAlphaComponent(a), stroke: (isNew ? FG : CYAN).withAlphaComponent(a), lw: 3.5)
        drawText(hash, rect: NSRect(x: CGFloat(cx) - 44, y: railY + 42, width: 88, height: 28), f: font(18, .bold, mono: true), c: (isNew ? EMERALD : FG_SEC).withAlphaComponent(a), align: .center)
    }
    drawText("Only approved frontier trees become commits", rect: NSRect(x: 1154, y: 780, width: 666, height: 32), f: font(20, .semibold, mono: true), c: EMERALD.withAlphaComponent(a), align: .center)
}

func drawMerkleGraph(lt: Double, p: Double) {
    let fields = [
        ("Premise", "one testable claim another agent can contradict", CYAN),
        ("Assumptions", "what the premise depends on", EMERALD),
        ("Intent", "what you plan to do next", GOLD),
        ("Lineage", "seed | mutate | revert | revise_premise | synthesize", PINK),
        ("Tree Hash", "canonical BLAKE3 Merkle root (scores outside hash)", FG),
    ]
    if isPortrait {
        drawText("Local BLAKE3 Merkle\nGraph Outside .git/", rect: NSRect(x: 64, y: 185, width: 952, height: 135), f: font(52, .heavy), c: FG, align: .center, lineSpacing: 4)
        fillRect(NSRect(x: 64, y: 342, width: 952, height: 420), CARD, radius: 22, stroke: CYAN.withAlphaComponent(0.6), lw: 2.0)
        badge("HYPOTHESIS OBJECT", x: 96, y: 370, w: 280, h: 36, color: CYAN, size: 15)
        var fy: CGFloat = 422
        for (idx, (k, v, c)) in fields.enumerated() {
            let a = CGFloat(clamp01((p - Double(idx) * 0.12) * 3.0))
            fillRect(NSRect(x: 96, y: fy, width: 888, height: 54), PANEL.withAlphaComponent(a), radius: 10, stroke: c.withAlphaComponent(0.45 * a), lw: 1.4)
            drawText(k, rect: NSRect(x: 116, y: fy + 14, width: 170, height: 26), f: font(19, .bold, mono: true), c: c.withAlphaComponent(a))
            drawText(v, rect: NSRect(x: 294, y: fy + 15, width: 670, height: 26), f: font(18, .medium), c: FG_SEC.withAlphaComponent(a))
            fy += 64
        }
        fillRect(NSRect(x: 64, y: 792, width: 952, height: 300), CARD, radius: 22, stroke: EMERALD.withAlphaComponent(0.6), lw: 2.0)
        badge(".parabok/  !=  .git/", x: 96, y: 822, w: 300, h: 36, color: EMERALD, size: 15)
        drawText("objects.log  ·  objects.pack  ·  graph.sqlite (FTS5)\nShared file blobs stored once via BLAKE3.", rect: NSRect(x: 96, y: 884, width: 880, height: 110), f: font(26, .semibold, mono: true), c: FG_SEC, lineSpacing: 10)
        return
    }

    drawText("Every Attempt Is a First-Class BLAKE3 Hypothesis",
             rect: NSRect(x: 64, y: 106, width: 1792, height: 60), f: font(46, .heavy), c: FG)

    // Top isolation bar
    fillRect(NSRect(x: 64, y: 190, width: 860, height: 76), CARD, radius: 16, stroke: CYAN.withAlphaComponent(0.7), lw: 2.0)
    drawText(".parabok/   objects.log · objects.pack · graph.sqlite (FTS5)", rect: NSRect(x: 96, y: 214, width: 800, height: 30), f: font(20, .bold, mono: true), c: CYAN)
    fillRect(NSRect(x: 956, y: 190, width: 900, height: 76), CARD, radius: 16, stroke: EMERALD.withAlphaComponent(0.6), lw: 2.0)
    drawText(".git/       untouched — zero agent commits during R&D", rect: NSRect(x: 990, y: 214, width: 830, height: 30), f: font(20, .bold, mono: true), c: EMERALD)

    // Left: Exploded Hypothesis Card
    fillRect(NSRect(x: 64, y: 300, width: 860, height: 560), CARD, radius: 22, stroke: BORDER, lw: 1.8)
    badge("CANONICAL HYPOTHESIS OBJECT", x: 100, y: 334, w: 380, h: 38, color: CYAN, size: 15)
    var fy: CGFloat = 400
    for (idx, (k, v, c)) in fields.enumerated() {
        let a = CGFloat(clamp01((p - Double(idx) * 0.12) * 3.0))
        fillRect(NSRect(x: 100, y: fy, width: 788, height: 74), PANEL.withAlphaComponent(a), radius: 14, stroke: c.withAlphaComponent(0.55 * a), lw: 1.5)
        drawText(k, rect: NSRect(x: 126, y: fy + 22, width: 170, height: 30), f: font(21, .bold, mono: true), c: c.withAlphaComponent(a))
        drawText(v, rect: NSRect(x: 310, y: fy + 22, width: 556, height: 30), f: font(20, .medium), c: FG_SEC.withAlphaComponent(a))
        fy += 88
    }

    // Right: Deduplicated BLAKE3 Merkle DAG
    fillRect(NSRect(x: 956, y: 300, width: 900, height: 560), CARD, radius: 22, stroke: BORDER, lw: 1.8)
    badge("CONTENT-ADDRESSED MERKLE DEDUP (BLAKE3)", x: 992, y: 334, w: 490, h: 38, color: EMERALD, size: 15)
    let roots = [("H1 4a9c…", 1120, EMERALD), ("H2 7f1b…", 1406, CYAN), ("H3 c2d8…", 1692, GOLD)]
    let blobs = [("src/core.rs", 1140), ("Cargo.toml", 1406), ("src/idx.rs*", 1672)]
    let links = [(0, 0), (0, 1), (1, 0), (1, 1), (1, 2), (2, 0), (2, 1), (2, 2)]
    for (ri, bi) in links {
        let p1 = NSPoint(x: CGFloat(roots[ri].1), y: 498)
        let p2 = NSPoint(x: CGFloat(blobs[bi].1), y: 690)
        line(p1, p2, (bi == 2 ? GOLD : CYAN).withAlphaComponent(0.55), lw: 2.6)
    }
    for (label, rx, c) in roots {
        fillRect(NSRect(x: CGFloat(rx) - 94, y: 426, width: 188, height: 74), PANEL, radius: 14, stroke: c, lw: 2.2)
        drawText(label, rect: NSRect(x: CGFloat(rx) - 86, y: 450, width: 172, height: 28), f: font(19, .bold, mono: true), c: c, align: .center)
    }
    for (label, bx) in blobs {
        let isNew = label.hasSuffix("*")
        fillRect(NSRect(x: CGFloat(bx) - 96, y: 686, width: 192, height: 70), PANEL, radius: 12, stroke: isNew ? GOLD : EMERALD, lw: 2.0)
        drawText(label, rect: NSRect(x: CGFloat(bx) - 88, y: 709, width: 176, height: 26), f: font(17, .semibold, mono: true), c: FG, align: .center)
    }
    drawText("Identical blobs stored once · Scores never change hypothesis ID", rect: NSRect(x: 992, y: 794, width: 828, height: 28), f: font(18, .semibold, mono: true), c: MUTED, align: .center)
}

func drawCampaignLoop(lt: Double, p: Double) {
    let verbs: [(String, NSColor)] = [
        ("seed", INDIGO), ("record", CYAN), ("score", CYAN),
        ("frontier", EMERALD), ("reject", CRIMSON), ("why", GOLD),
    ]
    if isPortrait {
        drawText("Pareto Frontier:\nNo Magic Weights", rect: NSRect(x: 64, y: 185, width: 952, height: 135), f: font(54, .heavy), c: FG, align: .center, lineSpacing: 4)
        var px: CGFloat = 64
        for (i, (v, c)) in verbs.enumerated() {
            let active = p >= Double(i) * 0.13
            badge(v, x: px, y: 342, w: 146, h: 42, color: active ? c : BORDER, size: 16)
            px += 160
        }
        fillRect(NSRect(x: 64, y: 416, width: 952, height: 670), CARD, radius: 22, stroke: BORDER, lw: 1.8)
        drawParetoPlot(x: 134, y: 470, w: 820, h: 550, p: p)
        return
    }

    var px: CGFloat = 64
    for (i, (v, c)) in verbs.enumerated() {
        let active = p >= Double(i) * 0.13
        let w: CGFloat = 240
        fillRect(NSRect(x: px, y: 112, width: w, height: 58), (active ? c.withAlphaComponent(0.20) : CARD), radius: 14, stroke: active ? c : BORDER, lw: active ? 2.4 : 1.4)
        drawText(v, rect: NSRect(x: px, y: 126, width: w, height: 30), f: font(22, .heavy, mono: true), c: active ? (c == INDIGO ? CYAN : c) : MUTED, align: .center)
        if i < verbs.count - 1 {
            drawText("→", rect: NSRect(x: px + w + 8, y: 124, width: 40, height: 34), f: font(26, .bold), c: BORDER_SUB, align: .center)
        }
        px += w + 70
    }

    fillRect(NSRect(x: 64, y: 210, width: 1230, height: 680), CARD, radius: 24, stroke: BORDER, lw: 1.8)
    drawParetoPlot(x: 150, y: 274, w: 1080, h: 550, p: p)

    fillRect(NSRect(x: 1326, y: 210, width: 530, height: 680), CARD, radius: 24, stroke: BORDER, lw: 1.8)
    badge("STATUS TAXONOMY", x: 1362, y: 246, w: 250, h: 38, color: CYAN, size: 14)
    let statuses = [
        ("on_frontier", "Nobody beats it on every metric", EMERALD),
        ("superseded", "Dominated by a frontier contender", MUTED),
        ("rejected", "Dead end with explicit --reason", CRIMSON),
        ("unmeasured", "Missing one or more metric scores", GOLD),
    ]
    var sy: CGFloat = 316
    for (name, desc, c) in statuses {
        fillRect(NSRect(x: 1362, y: sy, width: 458, height: 112), PANEL, radius: 16, stroke: c.withAlphaComponent(0.55), lw: 1.6)
        drawText(name, rect: NSRect(x: 1390, y: sy + 20, width: 400, height: 30), f: font(24, .heavy, mono: true), c: c)
        drawText(desc, rect: NSRect(x: 1390, y: sy + 58, width: 400, height: 34), f: font(18, .medium), c: FG_SEC)
        sy += 134
    }
}

private func drawParetoPlot(x: CGFloat, y: CGFloat, w: CGFloat, h: CGFloat, p: Double) {
    let baseY = y + h - 42
    line(NSPoint(x: x, y: baseY), NSPoint(x: x + w, y: baseY), BORDER_SUB, lw: 2.5)
    line(NSPoint(x: x, y: y), NSPoint(x: x, y: baseY), BORDER_SUB, lw: 2.5)
    drawText("latency (lower is better)  →", rect: NSRect(x: x + w - 360, y: baseY + 14, width: 360, height: 24), f: font(16, .semibold, mono: true), c: MUTED, align: .right)
    drawText("↑ error (lower)", rect: NSRect(x: x - 12, y: y - 34, width: 220, height: 24), f: font(16, .semibold, mono: true), c: MUTED)

    let frontierPts: [(CGFloat, CGFloat, NSColor, String)] = [
        (0.14, 0.78, EMERALD, "Fastest"),
        (0.32, 0.44, CYAN, "Balanced"),
        (0.68, 0.16, GOLD, "Lowest error"),
    ]
    let dominatedPts: [(CGFloat, CGFloat)] = [
        (0.45, 0.72), (0.58, 0.62), (0.76, 0.56), (0.82, 0.80), (0.48, 0.86), (0.72, 0.36), (0.88, 0.32),
    ]
    let sweep = clamp01((p - 0.15) / 0.55)
    let plotH = baseY - y

    for (fx, fy) in dominatedPts {
        let px = x + fx * w
        let py = baseY - fy * plotH
        fillCircle(px, py, 12, SLATE.withAlphaComponent(sweep > 0.3 ? 0.55 : 0.9), stroke: BORDER_SUB, lw: 1.5)
    }
    // Rejected dead end
    let rx = x + 0.22 * w, ry = baseY - 0.20 * plotH
    fillCircle(rx, ry, 15, CRIMSON, stroke: FG, lw: 2.2)
    drawText("rejected (--reason)", rect: NSRect(x: rx + 22, y: ry - 12, width: 230, height: 26), f: font(16, .bold, mono: true), c: CRIMSON)

    if sweep > 0.25 {
        let fp = NSBezierPath()
        for (i, pt) in frontierPts.enumerated() {
            let px = x + pt.0 * w
            let py = baseY - pt.1 * plotH
            if i == 0 { fp.move(to: NSPoint(x: px, y: py)) } else { fp.line(to: NSPoint(x: px, y: py)) }
        }
        fp.lineWidth = 4.5
        CYAN.withAlphaComponent(CGFloat(clamp01((sweep - 0.25) * 2.0))).setStroke()
        fp.stroke()
    }
    for pt in frontierPts {
        let px = x + pt.0 * w
        let py = baseY - pt.1 * plotH
        fillCircle(px, py, 18, pt.2, stroke: FG, lw: 3.0)
        drawText(pt.3, rect: NSRect(x: px + 24, y: py - 14, width: 200, height: 28), f: font(18, .bold, mono: true), c: pt.2)
    }
}

func drawTlcVerified(lt: Double, p: Double) {
    let specLines = [
        ("InvRejectedOff ==", EMERALD),
        ("  ∀v ∈ Rejected: v ∉ Frontier", FG_SEC),
        ("InvIncompleteOff ==", EMERALD),
        ("  ∀v ∈ Frontier: Complete(v)", FG_SEC),
        ("InvNoSingleWinner ==", CYAN),
        ("  ∀a,b ∈ Frontier: ¬Dom(a,b)", FG_SEC),
        ("InvDominatedIsSuperseded ==", GOLD),
        ("  Dom(w,v) ∧ w∉Rejected ⇒ v∉Frontier", FG_SEC),
    ]
    if isPortrait {
        drawText("Formally Checked\nWith TLA+ & TLC", rect: NSRect(x: 64, y: 185, width: 952, height: 135), f: font(54, .heavy), c: FG, align: .center, lineSpacing: 4)
        drawTerminal(x: 64, y: 350, w: 952, h: 380, title: "specs/frontier/ParabokFrontier.tla", lines: specLines, reveal: clamp01(p * 1.4))
        kpiCard(64, 764, 460, 175, title: "FORMAL SPEC", value: "TLA+", sub: "Bounded frontier rule", accent: CYAN)
        kpiCard(556, 764, 460, 175, title: "TLC CHECK", value: "0 errors", sub: "All invariants held", accent: EMERALD)
        badge("✓  MODEL-CHECKED FRONTIER RULE (BOUNDED SCOPE)", x: 90, y: 974, w: 900, h: 52, color: EMERALD, size: 16)
        return
    }

    drawText("Not Ad-Hoc Sorting — Checked With TLA+ and TLC",
             rect: NSRect(x: 64, y: 108, width: 1792, height: 60), f: font(46, .heavy), c: FG)
    drawText("Bounded model check of the frontier rule (2 variants, 2 metrics, MaxTrials = 2), not the full Rust binary.",
             rect: NSRect(x: 64, y: 174, width: 1792, height: 30), f: font(21, .medium), c: MUTED)

    drawTerminal(x: 64, y: 244, w: 960, h: 540, title: "specs/frontier/ParabokFrontier.tla", lines: specLines, reveal: clamp01(p * 1.4))

    kpiCard(1070, 244, 786, 170, title: "FORMAL SPECIFICATION", value: "TLA+ / TLC", sub: "Bounded frontier model (2 variants, 2 metrics)", accent: CYAN)
    kpiCard(1070, 438, 786, 170, title: "CHECKED INVARIANTS", value: "0 errors", sub: "Dominance, completeness & explicit rejection", accent: EMERALD)
    fillRect(NSRect(x: 1070, y: 632, width: 786, height: 152), EMERALD.withAlphaComponent(0.14), radius: 20, stroke: EMERALD, lw: 2.5)
    drawText("✓  BOUNDED MODEL VERIFIED", rect: NSRect(x: 1070, y: 668, width: 786, height: 48), f: font(36, .heavy, mono: true), c: EMERALD, align: .center)
    drawText("Checks the frontier rule (not the full binary) · No magic weights", rect: NSRect(x: 1070, y: 724, width: 786, height: 30), f: font(18, .semibold), c: FG_SEC, align: .center)

    let statuses: [(String, NSColor)] = [("on_frontier", EMERALD), ("superseded", MUTED), ("rejected", CRIMSON), ("unmeasured", GOLD)]
    var bx: CGFloat = 64
    for (s, c) in statuses {
        badge(s, x: bx, y: 824, w: 425, h: 48, color: c, size: 19)
        bx += 456
    }
}

func drawContextWindow(lt: Double, p: Double) {
    let e = easeOut(p / 0.55)
    if isPortrait {
        drawText("Keep Signal.\nDrop Trial Noise.", rect: NSRect(x: 64, y: 168, width: 952, height: 170), f: font(52, .heavy), c: FG, align: .center, lineSpacing: 4)
        fillRect(NSRect(x: 64, y: 348, width: 454, height: 550), CARD, radius: 22, stroke: CRIMSON, lw: 2.2)
        drawText("--view full\n/ raw git log", rect: NSRect(x: 90, y: 378, width: 400, height: 68), f: font(24, .bold, mono: true), c: CRIMSON, align: .center)
        let hFull: CGFloat = 330 * CGFloat(e)
        fillRect(NSRect(x: 186, y: 800 - hFull, width: 210, height: hFull), CRIMSON.withAlphaComponent(0.82), radius: 14)
        drawText("O(all trials)", rect: NSRect(x: 80, y: 824, width: 422, height: 48), f: font(32, .heavy, mono: true), c: CRIMSON, align: .center)

        fillRect(NSRect(x: 562, y: 348, width: 454, height: 550), CARD, radius: 22, stroke: EMERALD, lw: 2.6)
        drawText("context\n--view summary", rect: NSRect(x: 588, y: 378, width: 400, height: 68), f: font(24, .bold, mono: true), c: EMERALD, align: .center)
        let hSum: CGFloat = max(24, 52 * CGFloat(e))
        fillRect(NSRect(x: 684, y: 800 - hSum, width: 210, height: hSum), EMERALD.withAlphaComponent(0.9), radius: 12)
        drawText("Bounded", rect: NSRect(x: 588, y: 824, width: 400, height: 48), f: font(34, .heavy, mono: true), c: EMERALD, align: .center)

        let chips = ["frontier: [...]", "rejected + reason", "unmeasured", "next: [...]"]
        var cx: CGFloat = 64
        for chip in chips {
            badge(chip, x: cx, y: 940, w: 224, h: 46, color: EMERALD, size: 14)
            cx += 242
        }
        badge("SCALES WITH ACTIVE CONTENDERS", x: 180, y: 1018, w: 720, h: 46, color: GOLD, size: 17)
        return
    }

    drawText("Protect the Next Agent's Context Window",
             rect: NSRect(x: 64, y: 108, width: 1792, height: 62), f: font(48, .heavy), c: FG)
    drawText("Summary scales with active contenders and gaps—not every discarded trial.",
             rect: NSRect(x: 64, y: 174, width: 1792, height: 34), f: font(24, .medium), c: MUTED)

    // Left: Full history
    fillRect(NSRect(x: 64, y: 244, width: 640, height: 640), CARD, radius: 24, stroke: CRIMSON.withAlphaComponent(0.75), lw: 2.0)
    badge("--view full  /  raw git log", x: 104, y: 280, w: 380, h: 40, color: CRIMSON, size: 16)
    let fullBarH: CGFloat = 410 * CGFloat(e)
    fillRect(NSRect(x: 244, y: 780 - fullBarH, width: 280, height: fullBarH), CRIMSON.withAlphaComponent(0.82), radius: 16)
    drawText("O(all trials)", rect: NSRect(x: 104, y: 802, width: 560, height: 52), f: font(38, .heavy, mono: true), c: CRIMSON, align: .center)

    // Right: Bounded summary
    fillRect(NSRect(x: 750, y: 244, width: 1106, height: 640), CARD, radius: 24, stroke: EMERALD, lw: 2.6)
    badge("parabok context --view summary", x: 794, y: 280, w: 460, h: 40, color: EMERALD, size: 16)
    let sumBarH: CGFloat = max(24, 64 * CGFloat(e))
    fillRect(NSRect(x: 840, y: 780 - sumBarH, width: 240, height: sumBarH), EMERALD, radius: 12)
    drawText("Bounded", rect: NSRect(x: 794, y: 802, width: 332, height: 52), f: font(42, .heavy, mono: true), c: EMERALD, align: .center)

    let payload = [
        ("frontier: [...]", "Only non-dominated contenders", EMERALD),
        ("rejected + reason", "Dead ends so next LLM never loops", CRIMSON),
        ("unmeasured: [...]", "Hypotheses still needing scores", GOLD),
        ("next: [...]", "Structured next steps without rereading", CYAN),
    ]
    var py: CGFloat = 368
    for (k, d, c) in payload {
        fillRect(NSRect(x: 1140, y: py, width: 668, height: 96), PANEL, radius: 16, stroke: c.withAlphaComponent(0.55), lw: 1.5)
        drawText(k, rect: NSRect(x: 1170, y: py + 16, width: 600, height: 30), f: font(22, .bold, mono: true), c: c)
        drawText(d, rect: NSRect(x: 1170, y: py + 52, width: 600, height: 26), f: font(18, .medium), c: FG_SEC)
        py += 116
    }
}
