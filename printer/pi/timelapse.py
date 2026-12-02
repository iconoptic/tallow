#!/usr/bin/env python3
"""Record a USB-cam timelapse on the printer Pi while a print is active.

Polls Moonraker on localhost. Grabs JPEGs from Crowsnest cam 1 (the Logitech
on ustreamer port 8080). Encodes when the print completes, is cancelled, or
errors. Sends no G-code.
"""

from __future__ import annotations

import json
import re
import shutil
import subprocess
import sys
import threading
import time
import urllib.error
import urllib.request
from dataclasses import dataclass
from datetime import datetime, timezone
from pathlib import Path

POLL_SECONDS = 5
FRAME_SECONDS = 30
OUTPUT_FPS = 30
CRF = 23
THREADS = 2
CAP_BYTES = 2 * 1024 * 1024 * 1024
SNAPSHOT_URL = "http://127.0.0.1:8080/?action=snapshot"
STATS_URL = "http://127.0.0.1:7125/printer/objects/query?print_stats"
SNAPSHOT_TIMEOUT = 3.0
STATS_TIMEOUT = 5.0

# standby is "no print". Leaving a job on standby encodes what was captured
# instead of keeping the frames open. idle at startup does not.
FINISH_STATES = frozenset({"complete", "cancelled", "error", "standby"})

_retention_lock = threading.Lock()


@dataclass
class Job:
    frames_dir: Path
    video_path: Path
    count: int = 0
    last_frame: float = 0.0


def log(message: str) -> None:
    print(f"timelapse: {message}", file=sys.stderr, flush=True)


def step(phase: str, state: str, frame_due: bool) -> tuple[str, str]:
    """Return (next_phase, action) for one Moonraker poll.

    phase is idle, capturing, or paused. action is none, start, snap, pause,
    resume, or finish. start and snap are the only actions that take a frame.
    A finish moves to idle immediately so the next print can open its own job
    while ffmpeg runs.
    """
    if phase not in {"idle", "capturing", "paused"}:
        raise ValueError(phase)
    if phase == "idle":
        if state == "printing":
            return "capturing", "start"
        return "idle", "none"
    if state == "printing":
        if phase == "paused":
            return "capturing", "resume"
        if frame_due:
            return "capturing", "snap"
        return "capturing", "none"
    if state == "paused":
        if phase == "paused":
            return "paused", "none"
        return "paused", "pause"
    if state in FINISH_STATES:
        return "idle", "finish"
    return phase, "none"


def frame_due(last_frame: float, now: float, interval: float = FRAME_SECONDS) -> bool:
    if last_frame <= 0:
        return True
    return now - last_frame >= interval


def sanitize_filename(name: str) -> str:
    base = name.replace("\\", "/").rsplit("/", 1)[-1]
    base = re.sub(r"[^A-Za-z0-9._-]+", "_", base).strip("._")
    if not base:
        return "print"
    return base[:80]


def clip_stem(filename: str, when: datetime) -> str:
    stamp = when.astimezone(timezone.utc).strftime("%Y%m%dT%H%M%SZ")
    return f"{sanitize_filename(filename)}-{stamp}"


def video_name(filename: str, when: datetime) -> str:
    return f"{clip_stem(filename, when)}.mp4"


def unique_stem(root: Path, stem: str) -> str:
    candidate = stem
    number = 2
    while (root / "jobs" / candidate).exists() or (root / f"{candidate}.mp4").exists():
        candidate = f"{stem}-{number}"
        number += 1
    return candidate


def new_job(root: Path, filename: str, when: datetime) -> Job:
    root.mkdir(parents=True, exist_ok=True)
    stem = unique_stem(root, clip_stem(filename, when))
    frames = root / "jobs" / stem
    frames.mkdir(parents=True)
    return Job(frames_dir=frames, video_path=root / f"{stem}.mp4")


def parse_print_stats(body: dict) -> tuple[str, str]:
    stats = body["result"]["status"]["print_stats"]
    state = stats["state"]
    filename = stats.get("filename") or ""
    if not isinstance(state, str) or not state:
        raise ValueError("print_stats.state")
    if not isinstance(filename, str):
        raise ValueError("print_stats.filename")
    return state, filename


def fetch_print_stats(url: str = STATS_URL, timeout: float = STATS_TIMEOUT) -> tuple[str, str]:
    with urllib.request.urlopen(url, timeout=timeout) as resp:
        body = json.load(resp)
    return parse_print_stats(body)


def save_snapshot(dest: Path, url: str = SNAPSHOT_URL, timeout: float = SNAPSHOT_TIMEOUT) -> None:
    request = urllib.request.Request(url)
    with urllib.request.urlopen(request, timeout=timeout) as resp:
        data = resp.read()
    if len(data) < 2 or data[:2] != b"\xff\xd8":
        raise RuntimeError("snapshot is not a jpeg")
    dest.parent.mkdir(parents=True, exist_ok=True)
    partial = dest.with_suffix(dest.suffix + ".part")
    partial.write_bytes(data)
    partial.replace(dest)


def grab(job: Job, now: float) -> None:
    dest = job.frames_dir / f"frame{job.count + 1:06d}.jpg"
    save_snapshot(dest)
    job.count += 1
    job.last_frame = now


def ffmpeg_argv(frames_dir: Path, dest: Path) -> list[str]:
    pattern = str(frames_dir / "frame%06d.jpg")
    return [
        "ffmpeg",
        "-hide_banner",
        "-loglevel",
        "error",
        "-y",
        "-framerate",
        str(OUTPUT_FPS),
        "-start_number",
        "1",
        "-i",
        pattern,
        "-c:v",
        "libx264",
        "-pix_fmt",
        "yuv420p",
        "-crf",
        str(CRF),
        "-an",
        "-threads",
        str(THREADS),
        str(dest),
    ]


def choose_deletions(items: list[tuple[object, int, float]], cap: int) -> list[object]:
    """Oldest videos past cap, never the newest file.

    items are (identity, size, mtime). The newest file stays even when it
    alone is over the cap, so the print that just finished keeps its video.
    """
    ordered = sorted(items, key=lambda item: (item[2], str(item[0])))
    if len(ordered) <= 1:
        return []
    total = sum(item[1] for item in ordered)
    drop: list[object] = []
    for identity, size, _mtime in ordered[:-1]:
        if total <= cap:
            break
        drop.append(identity)
        total -= size
    return drop


def apply_retention(directory: Path, cap: int = CAP_BYTES) -> list[Path]:
    with _retention_lock:
        items: list[tuple[Path, int, float]] = []
        for path in directory.glob("*.mp4"):
            if not path.is_file():
                continue
            st = path.stat()
            items.append((path, st.st_size, st.st_mtime))
        chosen = [path for path in choose_deletions(items, cap) if isinstance(path, Path)]
        for path in chosen:
            path.unlink(missing_ok=True)
        return chosen


def discard_job(job: Job) -> None:
    shutil.rmtree(job.frames_dir, ignore_errors=True)


def encode_job(job: Job) -> int:
    proc = subprocess.run(
        ffmpeg_argv(job.frames_dir, job.video_path),
        check=False,
        capture_output=True,
    )
    if proc.returncode != 0:
        err = proc.stderr.decode("utf-8", "replace").strip()
        log(f"ffmpeg exited {proc.returncode} for {job.video_path.name}: {err}")
        return proc.returncode
    shutil.rmtree(job.frames_dir, ignore_errors=True)
    apply_retention(job.video_path.parent, CAP_BYTES)
    log(f"wrote {job.video_path}")
    return 0


def encode_async(job: Job) -> None:
    threading.Thread(
        target=encode_job,
        args=(job,),
        name="timelapse-encode",
        daemon=True,
    ).start()


def output_root() -> Path:
    return Path.home() / "printer_data" / "timelapse"


def main() -> None:
    root = output_root()
    phase = "idle"
    job: Job | None = None
    while True:
        try:
            state, filename = fetch_print_stats()
        except (OSError, urllib.error.URLError, json.JSONDecodeError, ValueError, KeyError) as exc:
            log(f"print_stats: {exc}")
            time.sleep(POLL_SECONDS)
            continue
        now = time.monotonic()
        due = job is not None and phase == "capturing" and frame_due(job.last_frame, now)
        next_phase, action = step(phase, state, due)
        try:
            if action == "start":
                job = new_job(root, filename, datetime.now(timezone.utc))
                grab(job, time.monotonic())
                log(f"recording {job.video_path.name}")
            elif action == "snap" and job is not None:
                grab(job, time.monotonic())
            elif action == "pause":
                log("paused")
            elif action == "resume":
                log("resumed")
            elif action == "finish" and job is not None:
                finished = job
                job = None
                if finished.count < 1:
                    discard_job(finished)
                    log("no frames, nothing encoded")
                else:
                    log(f"encoding {finished.count} frames")
                    encode_async(finished)
            phase = next_phase
        except (OSError, urllib.error.URLError, RuntimeError) as exc:
            log(f"{action}: {exc}")
            if action == "start" and job is not None:
                phase = "capturing"
        time.sleep(POLL_SECONDS)


if __name__ == "__main__":
    if len(sys.argv) == 2 and sys.argv[1] == "--print-state":
        try:
            state, _filename = fetch_print_stats()
        except (OSError, urllib.error.URLError, json.JSONDecodeError, ValueError, KeyError) as exc:
            log(f"cannot read print_stats: {exc}")
            sys.exit(1)
        print(state)
        sys.exit(0)
    if len(sys.argv) > 1:
        log(f"unknown argument: {sys.argv[1]}")
        sys.exit(2)
    main()
