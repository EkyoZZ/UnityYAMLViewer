"""Exercise real HLS segment failures with existing FFmpeg, without building the app."""
from collections import Counter
from contextlib import contextmanager
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
import re
import shutil
import subprocess
import tempfile
import threading
import time
import unittest

FFMPEG = shutil.which("ffmpeg")


@unittest.skipUnless(FFMPEG, "FFmpeg is required")
class HlsSegmentRecovery(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.temp = tempfile.TemporaryDirectory(prefix="hls-segment-recovery-")
        cls.root = Path(cls.temp.name)
        result = subprocess.run([
            FFMPEG, "-nostdin", "-v", "error", "-f", "lavfi", "-i",
            "testsrc2=size=64x48:rate=10:duration=4", "-f", "lavfi", "-i",
            "sine=frequency=500:duration=4", "-c:v", "libx264", "-preset", "ultrafast",
            "-g", "10", "-sc_threshold", "0", "-c:a", "aac", "-f", "hls",
            "-hls_time", "1", "-hls_playlist_type", "vod", "-y", str(cls.root / "index.m3u8"),
        ], capture_output=True, timeout=20)
        if result.returncode:
            raise RuntimeError(result.stderr.decode(errors="replace"))

    @classmethod
    def tearDownClass(cls):
        cls.temp.cleanup()

    @contextmanager
    def origin(self, fail_count=0, delay=0):
        counts = Counter()
        lock = threading.Lock()
        root = self.root

        class Handler(BaseHTTPRequestHandler):
            def log_message(self, *_):
                pass

            def do_GET(self):
                name = self.path.split("?", 1)[0].rsplit("/", 1)[-1]
                with lock:
                    counts[name] += 1
                    attempt = counts[name]
                if name == "index1.ts" and attempt <= fail_count:
                    self.send_response(503)
                    self.send_header("Content-Length", "0")
                    self.end_headers()
                    return
                if name == "index1.ts" and delay:
                    time.sleep(delay)
                file = root / name
                if not file.is_file():
                    self.send_error(404)
                    return
                data = file.read_bytes()
                self.send_response(200)
                self.send_header("Content-Length", str(len(data)))
                self.send_header("Content-Type", "application/vnd.apple.mpegurl" if name.endswith("m3u8") else "video/mp2t")
                self.end_headers()
                try:
                    self.wfile.write(data)
                except (BrokenPipeError, ConnectionResetError):
                    pass

        with ThreadingHTTPServer(("127.0.0.1", 0), Handler) as server:
            worker = threading.Thread(target=server.serve_forever, daemon=True)
            worker.start()
            try:
                yield f"http://127.0.0.1:{server.server_port}/index.m3u8", counts
            finally:
                server.shutdown()
                worker.join(timeout=2)

    def decode(self, url):
        started = time.monotonic()
        result = subprocess.run([
            FFMPEG, "-nostdin", "-v", "info", "-nostats", "-protocol_whitelist",
            "http,https,tcp,tls,crypto", "-rw_timeout", "15000000", "-seg_max_retry", "2",
            "-allowed_extensions", "ALL", "-f", "hls", "-i", url,
            "-map", "0:v:0", "-an", "-vf", "format=pix_fmts=yuv420p,showinfo@playback=checksum=0",
            "-fps_mode", "passthrough", "-pix_fmt", "yuv420p", "-f", "rawvideo", "pipe:1",
        ], capture_output=True, timeout=20)
        log = result.stderr.decode(errors="replace")
        self.assertEqual(result.returncode, 0, log)
        pts = [float(value) for value in re.findall(r"\[showinfo@playback @[^\]]+\] n:.*? pts_time:([^\s]+)", log)]
        self.assertEqual(len(result.stdout), len(pts) * 64 * 48 * 3 // 2)
        return pts, time.monotonic() - started

    def test_seek_probe_budget_preserves_video_and_audio_at_same_target(self):
        outputs = []
        for budget in ([], ["-analyzeduration", "1000000", "-probesize", "1048576"]):
            streams = []
            with self.origin() as (url, _):
                for mapping, output in (("0:v:0", ["-an", "-pix_fmt", "yuv420p", "-f", "rawvideo"]),
                                        ("0:a:0", ["-vn", "-ar", "48000", "-ac", "2", "-f", "s16le"])):
                    result = subprocess.run([
                        FFMPEG, "-nostdin", "-v", "error", *budget,
                        "-ss", "2.3", "-i", url, "-map", mapping, "-t", "0.5",
                        *output, "pipe:1",
                    ], capture_output=True, timeout=20)
                    self.assertEqual(result.returncode, 0, result.stderr.decode(errors="replace"))
                    self.assertTrue(result.stdout)
                    streams.append(result.stdout)
            outputs.append(streams)
        self.assertEqual(outputs[0], outputs[1])

    def test_transient_503_retries_the_segment_without_losing_frames(self):
        with self.origin(fail_count=1) as (url, counts):
            pts, _ = self.decode(url)
        self.assertGreaterEqual(counts["index1.ts"], 2)
        self.assertEqual(len(pts), 40)
        self.assertTrue(all(abs(b - a - 0.1) < 0.002 for a, b in zip(pts, pts[1:])))
        self.assertGreater(counts["index3.ts"], 0)

    def test_delayed_segment_continues_into_following_segments(self):
        with self.origin(delay=0.6) as (url, counts):
            pts, _ = self.decode(url)
        self.assertEqual(len(pts), 40)
        self.assertGreater(counts["index3.ts"], 0)

    def test_permanent_segment_failure_has_bounded_retries_and_finite_eof(self):
        with self.origin(fail_count=100) as (url, counts):
            pts, elapsed = self.decode(url)
        self.assertGreaterEqual(counts["index1.ts"], 2)
        self.assertLessEqual(counts["index1.ts"], 4)
        self.assertLess(len(pts), 40)  # upstream may skip an unrecoverable segment
        self.assertLess(elapsed, 15)
        self.assertGreater(counts["index3.ts"], 0)


if __name__ == "__main__":
    unittest.main()
