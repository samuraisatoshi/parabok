"""Synthesize phonetic Ollama Phonon (en-US, Spencer) narration, SRTs, timelines, and YouTube chapters."""
from __future__ import annotations

import argparse
import json
import re
import subprocess
import urllib.request
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPO = HERE.parent.parent
SCRIPT_PATH = HERE / "script_en-US.json"
SOCIAL_PATH = HERE / "social_cuts_en-US.json"
OUT_DIR = REPO / "lab" / "videos" / "yt_launch"
SOCIAL_DIR = OUT_DIR / "social"
WAV_DIR = OUT_DIR / "wav"
OLLAMA_SPEECH_URL = "http://127.0.0.1:11434/v1/audio/speech"

FORBIDDEN_ACRONYMS = re.compile(
    r"\b(LLM|MCP|CLI|TLC|TLA|BLAKE3|BSD|AGPL|OCI|ARM|GB|KB|ms|CI|PR|UI|TUI|"
    r"HTTP|JSON|SQLite|FTS5|API|VM|VMs|OS|CPU|RAM|USB|SSH|DAG|URL|AI|SHA|SSE|"
    r"Parabok|Ukar|macOS|musl|x86_64|arm64|armv7|stdio)\b"
)
FORBIDDEN_WORDS_CI = re.compile(r"\b(monorepo)\b", re.IGNORECASE)


def lint_phonetics(beats: list[dict]) -> None:
    issues = []
    for b in beats:
        hits = FORBIDDEN_ACRONYMS.findall(b["tts_text"]) + FORBIDDEN_WORDS_CI.findall(b["tts_text"])
        if hits:
            issues.append(f"{b['id']}: unexpanded acronyms/terms in tts_text -> {sorted(set(hits))}")
        if re.search(r"[0-9]", b["tts_text"]):
            issues.append(f"{b['id']}: raw digits in tts_text (spell out numbers)")
    if issues:
        raise SystemExit("PHONETIC LINT FAILED:\n  " + "\n  ".join(issues))


def probe_duration(path: Path) -> float:
    return float(subprocess.check_output(
        ["ffprobe", "-v", "error", "-show_entries", "format=duration",
         "-of", "default=nw=1:nk=1", str(path)],
        text=True,
    ).strip())


def volumedetect(path: Path) -> tuple[float, float]:
    cp = subprocess.run(
        ["ffmpeg", "-v", "info", "-i", str(path), "-af", "volumedetect", "-f", "null", "-"],
        capture_output=True, text=True, check=True,
    )
    mm = re.search(r"mean_volume:\s*([-\d.]+)\s*dB", cp.stderr)
    mx = re.search(r"max_volume:\s*([-\d.]+)\s*dB", cp.stderr)
    if not mm or not mx:
        raise RuntimeError(f"volumedetect failed for {path}")
    return float(mm.group(1)), float(mx.group(1))


def synthesize_phonon(model: str, voice: str, text: str, out_raw: Path) -> None:
    payload = json.dumps({
        "model": model,
        "input": text,
        "voice": voice,
        "response_format": "wav",
    }).encode("utf-8")
    req = urllib.request.Request(
        OLLAMA_SPEECH_URL,
        data=payload,
        headers={"Content-Type": "application/json"},
    )
    with urllib.request.urlopen(req, timeout=180) as resp:
        audio = resp.read()
    if len(audio) < 4096 or audio[:4] != b"RIFF":
        raise RuntimeError(f"unexpected Phonon payload: len={len(audio)} magic={audio[:12]!r}")
    out_raw.write_bytes(audio)


def split_sentences(text: str) -> list[str]:
    return [s.strip() for s in re.split(r"(?<=[.!?])\s+", text.strip()) if s.strip()]


def synth_and_norm(model: str, voice: str, beat: dict, min_dur: float, resume: bool) -> tuple[Path, float, float, float]:
    wav = WAV_DIR / f"{beat['id']}.wav"
    if not (resume and wav.exists() and wav.stat().st_size > 10_000):
        sent_gap = WAV_DIR / "_gap_sent.wav"
        if not sent_gap.exists():
            make_silence(sent_gap, 0.18)
        sentences = split_sentences(beat["tts_text"])
        max_attempts = 3
        last_err = ""
        for attempt in range(1, max_attempts + 1):
            part_paths: list[Path] = []
            try:
                for si, sent in enumerate(sentences):
                    raw_p = WAV_DIR / f"{beat['id']}.s{si}.raw.wav"
                    pcm_p = WAV_DIR / f"{beat['id']}.s{si}.pcm.wav"
                    synthesize_phonon(model, voice, sent, raw_p)
                    subprocess.run(
                        ["ffmpeg", "-y", "-v", "error", "-i", str(raw_p),
                         "-ar", "48000", "-ac", "1", "-c:a", "pcm_s16le", str(pcm_p)],
                        check=True,
                    )
                    raw_p.unlink(missing_ok=True)
                    part_paths.append(pcm_p)

                merged_p = WAV_DIR / f"{beat['id']}.merged.wav"
                if len(part_paths) == 1:
                    merged_src = part_paths[0]
                else:
                    cf = WAV_DIR / f"{beat['id']}.parts.txt"
                    lines: list[str] = []
                    for idx, pp in enumerate(part_paths):
                        lines.append(f"file '{pp.resolve()}'")
                        if idx + 1 < len(part_paths):
                            lines.append(f"file '{sent_gap.resolve()}'")
                    cf.write_text("\n".join(lines) + "\n", encoding="utf-8")
                    subprocess.run(
                        ["ffmpeg", "-y", "-v", "error", "-f", "concat", "-safe", "0",
                         "-i", str(cf), "-ar", "48000", "-ac", "1", "-c:a", "pcm_s16le", str(merged_p)],
                        check=True,
                    )
                    cf.unlink(missing_ok=True)
                    merged_src = merged_p

                subprocess.run(
                    [
                        "ffmpeg", "-y", "-v", "error", "-i", str(merged_src),
                        "-ar", "48000", "-ac", "1",
                        "-af", "aresample=48000,loudnorm=I=-16:TP=-1.5:LRA=11",
                        str(wav),
                    ],
                    check=True,
                )
                merged_p.unlink(missing_ok=True)
                for pp in part_paths:
                    pp.unlink(missing_ok=True)

                dur = probe_duration(wav)
                words = len(beat["tts_text"].split())
                wps = words / max(0.1, dur)
                if not (1.4 <= wps <= 4.2):
                    last_err = f"WPS sanity check failed for {beat['id']} (attempt {attempt}): words={words} dur={dur:.2f}s wps={wps:.2f}"
                    print(f"  [retry] {last_err}", flush=True)
                    wav.unlink(missing_ok=True)
                    continue
                break
            except Exception as exc:
                last_err = str(exc)
                for pp in part_paths:
                    pp.unlink(missing_ok=True)
                wav.unlink(missing_ok=True)
                if attempt == max_attempts:
                    raise
        else:
            raise RuntimeError(last_err or f"failed to synthesize {beat['id']}")

    dur = probe_duration(wav)
    mean_db, max_db = volumedetect(wav)
    words = len(beat["tts_text"].split())
    wps = words / max(0.1, dur)
    if dur < min_dur or mean_db < -35.0 or not (1.4 <= wps <= 4.2):
        raise RuntimeError(f"bad audio {beat['id']}: dur={dur:.2f}s (min={min_dur}) mean={mean_db} dB wps={wps:.2f}")
    return wav, dur, mean_db, max_db


def make_silence(path: Path, dur: float) -> None:
    subprocess.run(
        ["ffmpeg", "-y", "-v", "error", "-f", "lavfi",
         "-i", "anullsrc=r=48000:cl=mono", "-t", f"{dur:.3f}", str(path)],
        check=True,
    )


def fmt_srt_time(sec: float) -> str:
    ms = int(round(max(0.0, sec) * 1000))
    h, rem = divmod(ms, 3_600_000)
    m, rem = divmod(rem, 60_000)
    s, ms = divmod(rem, 1000)
    return f"{h:02d}:{m:02d}:{s:02d},{ms:03d}"


def fmt_yt_time(sec: float) -> str:
    total = int(round(max(0.0, sec)))
    m, s = divmod(total, 60)
    return f"{m:02d}:{s:02d}"


def split_caption_lines(text: str, max_chars: int = 84) -> list[str]:
    clean = text.replace("`", "").replace("*", "")
    words = clean.split()
    chunks: list[str] = []
    cur: list[str] = []
    cur_len = 0
    for w in words:
        add = len(w) + (1 if cur else 0)
        if cur and cur_len + add > max_chars:
            chunks.append(" ".join(cur))
            cur = [w]
            cur_len = len(w)
        else:
            cur.append(w)
            cur_len += add
    if cur:
        chunks.append(" ".join(cur))
    out: list[str] = []
    for c in chunks:
        if len(c) > 42 and " " in c:
            mid = len(c) // 2
            sp = c.rfind(" ", 0, mid + 8)
            if sp > 12:
                out.append(c[:sp] + "\n" + c[sp + 1:])
                continue
        out.append(c)
    return out


def concat_aac(concat_lines: list[str], concat_file: Path, out_m4a: Path) -> float:
    concat_file.write_text("\n".join(concat_lines) + "\n", encoding="utf-8")
    subprocess.run(
        ["ffmpeg", "-y", "-v", "error", "-f", "concat", "-safe", "0", "-i", str(concat_file),
         "-c:a", "aac", "-b:a", "192k", "-ar", "48000", "-ac", "1", str(out_m4a)],
        check=True,
    )
    return probe_duration(out_m4a)


def build_master(script: dict, resume: bool) -> dict[str, tuple[dict, Path, float, float, float]]:
    beats = script["beats"]
    model = script["model"]
    voice = script["voice"]
    beat_gap = float(script["beat_gap_s"])
    chap_gap = float(script["chapter_gap_s"])
    intro_s = float(script.get("intro_duration_s", 0.0))

    gap_beat = WAV_DIR / "_gap_beat.wav"
    gap_chap = WAV_DIR / "_gap_chap.wav"
    gap_end = WAV_DIR / "_gap_end.wav"
    make_silence(gap_beat, beat_gap)
    make_silence(gap_chap, chap_gap)
    make_silence(gap_end, 1.60)

    cache: dict[str, tuple[dict, Path, float, float, float]] = {}
    concat_lines: list[str] = []
    timeline_beats: list[dict] = []
    srt_entries: list[str] = []
    chapters: list[tuple[float, int, str]] = []
    seen_chaps: set[int] = set()
    srt_idx = 1
    cursor = 0.0

    if intro_s > 0:
        intro_wav = WAV_DIR / "_intro_master.wav"
        make_silence(intro_wav, intro_s)
        concat_lines.append(f"file '{intro_wav.resolve()}'")
        timeline_beats.append({
            "id": "00_00_cold_open",
            "chapter": 0,
            "chapter_title": "Opening",
            "beat_title": "From Chaos to Signal",
            "caption_text": "",
            "start": 0.0,
            "speech_end": 0.0,
            "end": round(intro_s, 3),
            "speech_duration": 0.0,
            "mean_volume_db": -91.0,
            "max_volume_db": -91.0,
        })
        chapters.append((0.0, 0, "Opening"))
        seen_chaps.add(0)
        cursor = intro_s

    print(f"=== Master 16:9 ({len(beats)} beats, intro={intro_s:.2f}s, model={model}, voice={voice}) ===", flush=True)
    for i, b in enumerate(beats):
        wav, dur, mean_db, max_db = synth_and_norm(model, voice, b, 3.0, resume)
        cache[b["id"]] = (b, wav, dur, mean_db, max_db)

        next_chap = beats[i + 1]["chapter"] if i + 1 < len(beats) else None
        is_last = i + 1 == len(beats)
        gap_s = 1.60 if is_last else (chap_gap if next_chap != b["chapter"] else beat_gap)
        gap_path = gap_end if is_last else (gap_chap if next_chap != b["chapter"] else gap_beat)

        if b["chapter"] not in seen_chaps:
            seen_chaps.add(b["chapter"])
            chapters.append((cursor, b["chapter"], b["chapter_title"]))

        start = cursor
        speech_end = cursor + dur
        end = speech_end + gap_s
        timeline_beats.append({
            "id": b["id"],
            "chapter": b["chapter"],
            "chapter_title": b["chapter_title"],
            "beat_title": b["beat_title"],
            "caption_text": b["caption_text"].replace("`", "").replace("*", ""),
            "start": round(start, 3),
            "speech_end": round(speech_end, 3),
            "end": round(end, 3),
            "speech_duration": round(dur, 3),
            "mean_volume_db": mean_db,
            "max_volume_db": max_db,
        })

        segs = split_caption_lines(b["caption_text"])
        total_chars = sum(len(s) for s in segs) or 1
        scur = start
        for s_text in segs:
            sdur = dur * (len(s_text) / total_chars)
            srt_entries.append(f"{srt_idx}\n{fmt_srt_time(scur)} --> {fmt_srt_time(scur + sdur)}\n{s_text}\n")
            srt_idx += 1
            scur += sdur

        concat_lines.append(f"file '{wav.resolve()}'")
        concat_lines.append(f"file '{gap_path.resolve()}'")
        cursor = end
        wps = len(b["tts_text"].split()) / max(0.1, dur)
        print(f"  [{i+1:02d}/{len(beats)}] {b['id']:26s} {start:6.2f}s -> {end:6.2f}s ({dur:5.2f}s, {wps:.2f} wps) mean={mean_db:5.1f} dB", flush=True)

    out_m4a = OUT_DIR / "narration_en-US.m4a"
    total_dur = concat_aac(concat_lines, WAV_DIR / "concat_master.txt", out_m4a)
    mean_db, max_db = volumedetect(out_m4a)

    tl = {
        "title": script["title"],
        "lang": script["lang"],
        "tts_engine": "ollama-phonon",
        "model": model,
        "voice": voice,
        "total_duration": round(total_dur, 3),
        "mean_volume_db": mean_db,
        "max_volume_db": max_db,
        "chapters": [{"chapter": c, "title": t, "start": round(s, 3)} for s, c, t in chapters],
        "beats": timeline_beats,
    }
    (OUT_DIR / "timeline_en-US.json").write_text(json.dumps(tl, indent=2) + "\n", encoding="utf-8")
    (OUT_DIR / "parabok-youtube-en-US.srt").write_text("\n".join(srt_entries), encoding="utf-8")
    chap_lines = [f"{fmt_yt_time(s)} {t}" for s, _, t in chapters]
    (OUT_DIR / "youtube_chapters_en-US.txt").write_text("\n".join(chap_lines) + "\n", encoding="utf-8")
    print(f"MASTER OK: {out_m4a.name} ({total_dur:.2f}s, mean={mean_db} dB, max={max_db} dB)", flush=True)
    return cache


def build_social(social: dict, cache: dict[str, tuple[dict, Path, float, float, float]], resume: bool) -> None:
    SOCIAL_DIR.mkdir(parents=True, exist_ok=True)
    model = social["model"]
    voice = social["voice"]
    beat_gap = float(social["beat_gap_s"])
    tail_s = float(social["tail_s"])
    intro_s = float(social.get("intro_duration_s", 0.0))

    gap_wav = WAV_DIR / "_gap_social.wav"
    tail_wav = WAV_DIR / "_gap_social_tail.wav"
    make_silence(gap_wav, beat_gap)
    make_silence(tail_wav, tail_s)
    intro_wav = WAV_DIR / "_intro_social.wav"
    if intro_s > 0:
        make_silence(intro_wav, intro_s)

    print(f"=== Social 9:16 extra beats ({len(social['extra_beats'])}, intro={intro_s:.2f}s) ===", flush=True)
    for b in social["extra_beats"]:
        wav, dur, mean_db, max_db = synth_and_norm(model, voice, b, 1.5, resume)
        cache[b["id"]] = (b, wav, dur, mean_db, max_db)
        wps = len(b["tts_text"].split()) / max(0.1, dur)
        print(f"  [extra] {b['id']:22s} ({dur:5.2f}s, {wps:.2f} wps) mean={mean_db:5.1f} dB", flush=True)

    for cut in social["cuts"]:
        cid = cut["id"]
        concat_lines: list[str] = []
        tl_beats: list[dict] = []
        srt_entries: list[str] = []
        srt_idx = 1
        cursor = 0.0
        if intro_s > 0:
            concat_lines.append(f"file '{intro_wav.resolve()}'")
            tl_beats.append({
                "id": "00_00_cold_open",
                "chapter": 0,
                "chapter_title": cut["platform"],
                "beat_title": "From Chaos to Signal",
                "caption_text": "",
                "start": 0.0,
                "speech_end": 0.0,
                "end": round(intro_s, 3),
                "speech_duration": 0.0,
                "mean_volume_db": -91.0,
                "max_volume_db": -91.0,
            })
            cursor = intro_s

        ids = cut["beats"]
        for i, bid in enumerate(ids):
            b, wav, dur, mean_db, max_db = cache[bid]
            is_last = i + 1 == len(ids)
            gap_s = tail_s if is_last else beat_gap
            gap_path = tail_wav if is_last else gap_wav
            start = cursor
            speech_end = cursor + dur
            end = speech_end + gap_s
            tl_beats.append({
                "id": bid,
                "chapter": 1,
                "chapter_title": cut["platform"],
                "beat_title": b["beat_title"],
                "caption_text": b["caption_text"].replace("`", "").replace("*", ""),
                "start": round(start, 3),
                "speech_end": round(speech_end, 3),
                "end": round(end, 3),
                "speech_duration": round(dur, 3),
                "mean_volume_db": mean_db,
                "max_volume_db": max_db,
            })
            segs = split_caption_lines(b["caption_text"], max_chars=54)
            total_chars = sum(len(s) for s in segs) or 1
            scur = start
            for s_text in segs:
                sdur = dur * (len(s_text) / total_chars)
                srt_entries.append(f"{srt_idx}\n{fmt_srt_time(scur)} --> {fmt_srt_time(scur + sdur)}\n{s_text}\n")
                srt_idx += 1
                scur += sdur
            concat_lines.append(f"file '{wav.resolve()}'")
            concat_lines.append(f"file '{gap_path.resolve()}'")
            cursor = end

        out_m4a = SOCIAL_DIR / f"{cid}_narration.m4a"
        total_dur = concat_aac(concat_lines, WAV_DIR / f"concat_{cid}.txt", out_m4a)
        mean_db, max_db = volumedetect(out_m4a)
        tl = {
            "id": cid,
            "platform": cut["platform"],
            "title": cut["title"],
            "out_mp4": cut["out_mp4"],
            "lang": social["lang"],
            "tts_engine": "ollama-phonon",
            "model": model,
            "voice": voice,
            "total_duration": round(total_dur, 3),
            "mean_volume_db": mean_db,
            "max_volume_db": max_db,
            "chapters": [{"chapter": 1, "title": cut["platform"], "start": 0.0}],
            "beats": tl_beats,
        }
        (SOCIAL_DIR / f"{cid}_timeline.json").write_text(json.dumps(tl, indent=2) + "\n", encoding="utf-8")
        (SOCIAL_DIR / f"{cid}.srt").write_text("\n".join(srt_entries), encoding="utf-8")
        print(f"CUT OK: {cid:12s} ({total_dur:.2f}s, mean={mean_db} dB) -> {out_m4a.name}", flush=True)


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--resume", action="store_true", help="Reuse valid cached WAVs")
    ap.add_argument("--lint-only", action="store_true", help="Run phonetic lint only")
    args = ap.parse_args()

    script = json.loads(SCRIPT_PATH.read_text(encoding="utf-8"))
    social = json.loads(SOCIAL_PATH.read_text(encoding="utf-8"))
    lint_phonetics(script["beats"] + social["extra_beats"])
    print(f"PHONETIC LINT OK: {len(script['beats'])} master + {len(social['extra_beats'])} social beats", flush=True)
    if args.lint_only:
        return

    OUT_DIR.mkdir(parents=True, exist_ok=True)
    WAV_DIR.mkdir(parents=True, exist_ok=True)
    cache = build_master(script, args.resume)
    build_social(social, cache, args.resume)


if __name__ == "__main__":
    main()

