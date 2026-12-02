#!/usr/bin/env python3
"""Sharpen the printer USB camera and serve it where ustreamer used to listen.

One ffmpeg process reads the Logitech C310, applies a luma unsharp mask and a
small contrast and saturation lift, and writes MJPEG on stdout. This process
serves that on 127.0.0.1:8080 with the ustreamer paths nginx already proxies:

  GET /?action=stream
  GET /?action=snapshot

Crowsnest must not start ustreamer on this port. The install script comments
out [cam 1] in crowsnest.conf. Software does not recover the missing lens.
"""

from __future__ import annotations

import json
import os
import signal
import socket
import subprocess
import sys
import threading
import urllib.error
import urllib.request
from pathlib import Path

DEVICE = "/dev/v4l/by-id/usb-046d_081b_90E4F8A0-video-index0"
WIDTH = 1280
HEIGHT = 720
FPS = 10
# Luma-only unsharp (chroma amount 0), then a small contrast and saturation lift.
FILTER = "unsharp=5:5:0.8:5:5:0.0,eq=contrast=1.12:saturation=1.06"
HOST = "127.0.0.1"
PORT = 8080
QUALITY = 5
BOUNDARY = "frame"
FRAME_MAX = 2 * 1024 * 1024
HEADER_MAX = 8192
BACKOFF_START = 1.0
BACKOFF_MAX = 10.0
STATS_URL = "http://127.0.0.1:7125/printer/objects/query?print_stats"
STATS_TIMEOUT = 5.0
CAM_HEADER = "[cam 1]"
NOTE = (
    "# camtune owns the Logitech C310 and 127.0.0.1:8080. "
    "Leave [cam 1] commented out so ustreamer does not take the device.\n"
)

_SOI = b"\xff\xd8"
_EOI = b"\xff\xd9"


def log(message: str) -> None:
    print(f"camtune: {message}", file=sys.stderr, flush=True)


def ffmpeg_argv(device: str = DEVICE) -> list[str]:
    return [
        "ffmpeg",
        "-hide_banner",
        "-loglevel",
        "error",
        "-nostdin",
        "-f",
        "v4l2",
        "-input_format",
        "mjpeg",
        "-framerate",
        str(FPS),
        "-video_size",
        f"{WIDTH}x{HEIGHT}",
        "-i",
        device,
        "-vf",
        FILTER,
        "-threads",
        "1",
        "-r",
        str(FPS),
        "-c:v",
        "mjpeg",
        "-q:v",
        str(QUALITY),
        "-f",
        "image2pipe",
        "pipe:1",
    ]


class JpegSplitter:
    """Pull concatenated JPEGs out of an MJPEG byte stream.

    Entropy-coded FF bytes are stuffed as FF 00, so a search for FF D9 is the
    end of the frame and does not match a stuffed FF inside the scan.
    """

    def __init__(self, limit: int = FRAME_MAX) -> None:
        self.buf = bytearray()
        self.limit = limit

    def feed(self, data: bytes) -> list[bytes]:
        if data:
            self.buf.extend(data)
        frames: list[bytes] = []
        while True:
            start = self.buf.find(_SOI)
            if start < 0:
                if self.buf.endswith(b"\xff"):
                    self.buf = bytearray(b"\xff")
                else:
                    self.buf.clear()
                break
            if start:
                del self.buf[:start]
            end = self.buf.find(_EOI, 2)
            if end < 0 or end + 2 > self.limit:
                if len(self.buf) > self.limit or (end >= 0 and end + 2 > self.limit):
                    nxt = self.buf.find(_SOI, 2)
                    if nxt < 0:
                        self.buf = bytearray(b"\xff") if self.buf.endswith(b"\xff") else bytearray()
                        break
                    del self.buf[:nxt]
                    continue
                break
            frames.append(bytes(self.buf[: end + 2]))
            del self.buf[: end + 2]
        return frames


def part_headers(length: int, boundary: str = BOUNDARY) -> bytes:
    if length < 1:
        raise ValueError(length)
    return (
        f"--{boundary}\r\n"
        "Content-Type: image/jpeg\r\n"
        f"Content-Length: {length}\r\n"
        "\r\n"
    ).encode()


def stream_part(frame: bytes) -> bytes:
    return part_headers(len(frame)) + frame + b"\r\n"


def stream_response_head(boundary: str = BOUNDARY) -> bytes:
    return (
        "HTTP/1.0 200 OK\r\n"
        f"Content-Type: multipart/x-mixed-replace; boundary={boundary}\r\n"
        "Cache-Control: no-store\r\n"
        "Connection: close\r\n"
        "\r\n"
    ).encode()


def http_response(status: str, content_type: str, body: bytes) -> bytes:
    head = (
        f"HTTP/1.0 {status}\r\n"
        f"Content-Type: {content_type}\r\n"
        f"Content-Length: {len(body)}\r\n"
        "Cache-Control: no-store\r\n"
        "Connection: close\r\n"
        "\r\n"
    )
    return head.encode() + body


def snapshot_response(frame: bytes) -> bytes:
    return http_response("200 OK", "image/jpeg", frame)


def action_of(head: bytes) -> str | None:
    """Return stream or snapshot for a ustreamer GET, or None."""
    line = head.split(b"\r\n", 1)[0].decode("latin1", "replace")
    parts = line.split(" ")
    if len(parts) < 2 or parts[0] != "GET":
        return None
    path, _, query = parts[1].partition("?")
    if path != "/":
        return None
    for pair in query.split("&"):
        key, _, value = pair.partition("=")
        if key == "action" and value in {"stream", "snapshot"}:
            return value
    return None


def _join(lines: list[str], trailing_newline: bool) -> str:
    text = "\n".join(lines)
    if trailing_newline:
        text += "\n"
    return text


def comment_cam_section(text: str) -> str:
    """Comment out [cam 1] and leave a note that camtune owns the device.

    A second call returns the same text. Other sections are left alone.
    """
    trailing = text.endswith("\n")
    lines = text.splitlines()
    start = next((i for i, line in enumerate(lines) if line.strip() == CAM_HEADER), None)
    note = NOTE.rstrip("\n")
    if start is None:
        commented = next(
            (i for i, line in enumerate(lines) if line.strip() in {f"# {CAM_HEADER}", f"#{CAM_HEADER}"}),
            None,
        )
        if commented is None or (commented > 0 and lines[commented - 1].strip() == note):
            return text
        lines.insert(commented, note)
        return _join(lines, trailing or text == "")
    end = len(lines)
    for index in range(start + 1, len(lines)):
        stripped = lines[index].strip()
        if len(stripped) >= 2 and stripped.startswith("[") and stripped.endswith("]"):
            end = index
            break
    rewritten: list[str] = []
    for index, line in enumerate(lines):
        if start <= index < end and not line.lstrip().startswith("#"):
            rewritten.append("# " + line if line else "#")
        else:
            rewritten.append(line)
    if start == 0 or rewritten[start - 1].strip() != note:
        rewritten.insert(start, note)
    return _join(rewritten, True if text == "" else trailing)


def comment_crowsnest_file(path: Path) -> None:
    if not path.is_file():
        raise FileNotFoundError(path)
    original = path.read_text()
    updated = comment_cam_section(original)
    if updated == original:
        return
    temporary = path.with_name(path.name + ".tallow-tmp")
    temporary.write_text(updated)
    os.chmod(temporary, path.stat().st_mode & 0o777)
    os.replace(temporary, path)


def parse_print_stats(body: dict) -> str:
    state = body["result"]["status"]["print_stats"]["state"]
    if not isinstance(state, str) or not state:
        raise ValueError("print_stats.state")
    return state


def fetch_print_state(url: str = STATS_URL, timeout: float = STATS_TIMEOUT) -> str:
    with urllib.request.urlopen(url, timeout=timeout) as resp:
        body = json.load(resp)
    return parse_print_stats(body)


class Hub:
    """The newest JPEG. A slow client skips frames it was not ready for."""

    def __init__(self) -> None:
        self._cond = threading.Condition()
        self._latest: bytes | None = None
        self._seq = 0

    def publish(self, frame: bytes) -> None:
        with self._cond:
            self._latest = frame
            self._seq += 1
            self._cond.notify_all()

    def latest(self) -> bytes | None:
        with self._cond:
            return self._latest

    def wait_next(self, seen: int, timeout: float) -> tuple[int, bytes] | None:
        with self._cond:
            if self._seq == seen:
                self._cond.wait(timeout)
            if self._seq == seen or self._latest is None:
                return None
            return self._seq, self._latest


class Capture:
    def __init__(self) -> None:
        self._proc: subprocess.Popen[bytes] | None = None
        self._lock = threading.Lock()

    def stop(self) -> None:
        with self._lock:
            proc = self._proc
        if proc is None or proc.poll() is not None:
            return
        try:
            os.killpg(proc.pid, signal.SIGTERM)
        except OSError:
            proc.kill()

    def _spawn(self) -> subprocess.Popen[bytes]:
        proc = subprocess.Popen(
            ffmpeg_argv(),
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            start_new_session=True,
        )
        with self._lock:
            self._proc = proc
        return proc

    def run(self, hub: Hub, stop: threading.Event) -> None:
        delay = BACKOFF_START
        while not stop.is_set():
            try:
                proc = self._spawn()
            except OSError as exc:
                log(f"ffmpeg: {exc}")
                if stop.wait(delay):
                    break
                delay = min(delay * 2, BACKOFF_MAX)
                continue
            assert proc.stdout is not None
            assert proc.stderr is not None
            errors: list[bytes] = []
            drain = threading.Thread(target=_read_stderr, args=(proc.stderr, errors), daemon=True)
            drain.start()
            splitter = JpegSplitter()
            try:
                while not stop.is_set():
                    chunk = proc.stdout.read(65536)
                    if not chunk:
                        break
                    for frame in splitter.feed(chunk):
                        hub.publish(frame)
                        delay = BACKOFF_START
            finally:
                self.stop()
                try:
                    proc.wait(timeout=5)
                except subprocess.TimeoutExpired:
                    proc.kill()
                    proc.wait(timeout=5)
                drain.join(timeout=1)
            if stop.is_set():
                break
            err = b"".join(errors).decode("utf-8", "replace").strip()
            log(f"ffmpeg exited {proc.returncode}" + (f": {err}" if err else ""))
            if stop.wait(delay):
                break
            delay = min(delay * 2, BACKOFF_MAX)


def _read_stderr(pipe, sink: list[bytes]) -> None:
    try:
        data = pipe.read()
    except OSError:
        return
    if data:
        sink.append(data[-2000:])


def read_headers(conn: socket.socket) -> bytes:
    buf = bytearray()
    while b"\r\n\r\n" not in buf:
        if len(buf) > HEADER_MAX:
            raise ValueError("headers too long")
        chunk = conn.recv(1024)
        if not chunk:
            raise ValueError("closed")
        buf.extend(chunk)
    return bytes(buf.split(b"\r\n\r\n", 1)[0])


def serve_stream(conn: socket.socket, hub: Hub, stop: threading.Event) -> None:
    conn.sendall(stream_response_head())
    seen = 0
    while not stop.is_set():
        nxt = hub.wait_next(seen, 1.0)
        if nxt is None:
            continue
        seen, frame = nxt
        conn.sendall(stream_part(frame))


def handle_client(conn: socket.socket, hub: Hub, stop: threading.Event) -> None:
    try:
        conn.settimeout(5)
        head = read_headers(conn)
        action = action_of(head)
        if action == "snapshot":
            frame = hub.latest()
            if frame is None:
                conn.sendall(http_response("503 Service Unavailable", "text/plain", b"no frame yet\n"))
            else:
                conn.sendall(snapshot_response(frame))
        elif action == "stream":
            conn.settimeout(10)
            serve_stream(conn, hub, stop)
        else:
            conn.sendall(http_response("404 Not Found", "text/plain", b"not found\n"))
    except (OSError, TimeoutError, ValueError):
        return
    finally:
        conn.close()


def serve(hub: Hub, stop: threading.Event) -> None:
    server = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
    server.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
    try:
        server.bind((HOST, PORT))
    except OSError as exc:
        log(f"cannot listen on {HOST}:{PORT}: {exc}")
        sys.exit(1)
    server.listen(8)
    server.settimeout(0.5)
    log(f"listening on {HOST}:{PORT}")
    try:
        while not stop.is_set():
            try:
                conn, _addr = server.accept()
            except TimeoutError:
                continue
            except OSError:
                if stop.is_set():
                    break
                raise
            threading.Thread(
                target=handle_client,
                args=(conn, hub, stop),
                name="camtune-client",
                daemon=True,
            ).start()
    finally:
        stop.set()
        server.close()


def main() -> None:
    stop = threading.Event()
    capture = Capture()

    def handle_signal(_signum: int, _frame: object) -> None:
        stop.set()
        capture.stop()

    signal.signal(signal.SIGTERM, handle_signal)
    signal.signal(signal.SIGINT, handle_signal)
    hub = Hub()
    threading.Thread(target=capture.run, args=(hub, stop), name="camtune-capture", daemon=True).start()
    try:
        serve(hub, stop)
    finally:
        stop.set()
        capture.stop()


if __name__ == "__main__":
    args = sys.argv[1:]
    if args == ["--print-state"]:
        try:
            print(fetch_print_state())
        except (OSError, urllib.error.URLError, json.JSONDecodeError, ValueError, KeyError) as exc:
            log(f"cannot read print_stats: {exc}")
            sys.exit(1)
        sys.exit(0)
    if len(args) == 2 and args[0] == "--comment-crowsnest":
        try:
            comment_crowsnest_file(Path(args[1]))
        except (OSError, UnicodeError) as exc:
            log(f"cannot update crowsnest.conf: {exc}")
            sys.exit(1)
        sys.exit(0)
    if args:
        log(f"unknown argument: {' '.join(args)}")
        sys.exit(2)
    main()
