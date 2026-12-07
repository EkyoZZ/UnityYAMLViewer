"""FFmpeg contract checks for raw playback PTS and PCM alignment; no app build.

Run with python -m unittest discover -s tests -p test_media_playback_timing.py.
MEDIA_TIMING_SAMPLE optionally enables the user's local sample check.
"""
import array
import os
from pathlib import Path
import re
import shutil
import subprocess
import tempfile
import threading
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import unittest

FFMPEG = shutil.which("ffmpeg")
STAMP = re.compile(r"\[showinfo@playback @[^\]]+\] n:\s*(\d+) pts:.*? pts_time:([^\s]+)")


@unittest.skipUnless(FFMPEG, "FFmpeg is required")
class PlaybackTimingContract(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.temp = tempfile.TemporaryDirectory(prefix="media-playback-timing-")
        cls.fixture = Path(cls.temp.name) / "offset-vfr.mkv"
        (Path(cls.temp.name) / "fixture.srt").write_text("1\n00:00:00,000 --> 00:00:02,000\nTest\n", encoding="utf-8")
        # A/V have different starting times and video spacing changes midstream.
        result = subprocess.run([
            FFMPEG, "-nostdin", "-v", "error", "-f", "lavfi", "-i",
            "testsrc2=size=64x48:rate=25:duration=0.8", "-f", "lavfi", "-i",
            "sine=frequency=1000:sample_rate=48000:duration=0.8",
            "-filter_complex",
            "[0:v]setpts=PTS+0.12/TB+if(gte(N\\,3)\\,0.2/TB\\,0)[v];[1:a]asetpts=PTS+0.25/TB[a]",
            "-map", "[v]", "-map", "[a]", "-c:v", "ffv1", "-fps_mode", "passthrough",
            "-c:a", "pcm_s16le", "-y", str(cls.fixture),
        ], capture_output=True, timeout=20)
        if result.returncode:
            raise RuntimeError(result.stderr.decode(errors="replace"))

    @classmethod
    def tearDownClass(cls):
        cls.temp.cleanup()

    def frames(self, path, seek=0, count=8, pixel="yuv420p", subtitle=None):
        cmd = [FFMPEG, "-nostdin", "-v", "info", "-nostats"]
        if seek:
            cmd += ["-ss", str(seek)]
        filters = f"scale=64:48,format=pix_fmts={pixel},showinfo@playback=checksum=0"
        if subtitle:
            style = ":force_style='FontSize=12'" if subtitle == "unified" else ""
            filters = f"setpts=PTS+{seek}/TB,subtitles=filename='fixture.srt'{style},setpts=PTS-{seek}/TB,{filters}"
        cmd += ["-threads", "4", "-filter_threads", "2", "-i", str(path),
                "-map", "0:v:0", "-an", "-vf",
                filters,
                "-frames:v", str(count), "-fps_mode", "passthrough", "-pix_fmt", pixel,
                "-f", "rawvideo", "-threads", "2", "pipe:1"]
        result = subprocess.run(cmd, capture_output=True, timeout=20, cwd=self.temp.name)
        self.assertEqual(result.returncode, 0, result.stderr.decode(errors="replace"))
        size = 64 * 48 * (4 if pixel == "rgba" else 1.5)
        self.assertEqual(len(result.stdout), int(size * count))
        stamps = [(int(n), float(pts)) for n, pts in STAMP.findall(result.stderr.decode(errors="replace"))]
        self.assertGreaterEqual(len(stamps), count)
        self.assertEqual([n for n, _ in stamps[:count]], list(range(count)))
        return [pts for _, pts in stamps[:count]]

    def test_speed_preserves_pitch_and_scales_pcm_duration(self):
        import array
        for speed in [1, 1.25, 1.5, 1.75, 2, 2.5, 3, 4]:
            with self.subTest(speed=speed):
                tempo = f"atempo={speed}" if speed <= 2 else f"atempo=2,atempo={speed/2}"
                result = subprocess.run([
                    FFMPEG, "-nostdin", "-v", "error", "-f", "lavfi", "-i",
                    "sine=frequency=1000:sample_rate=48000:duration=4",
                    "-af", f"aresample=48000:async=1:first_pts=0,{tempo}",
                    "-ac", "1", "-ar", "48000", "-f", "s16le", "pipe:1",
                ], capture_output=True, timeout=20)
                self.assertEqual(result.returncode, 0, result.stderr.decode(errors="replace"))
                samples = array.array("h", result.stdout)
                self.assertAlmostEqual(len(samples)/48000, 4/speed, delta=0.08)
                middle = samples[4800:-4800]
                crossings = sum(a <= 0 < b for a, b in zip(middle, middle[1:]))
                self.assertAlmostEqual(crossings * 48000 / len(middle), 1000, delta=8)

    def test_video_preserves_initial_offset_and_variable_frame_spacing(self):
        pts = self.frames(self.fixture)
        # Container origin is the earliest stream (video at .12), not zero.
        self.assertAlmostEqual(pts[0], 0.0, places=4)
        self.assertAlmostEqual(pts[3] - pts[2], 0.24, places=4)
        self.assertAlmostEqual(pts[2] - pts[1], 0.04, places=4)

    def test_rgba_and_yuv_output_have_identical_presentation_times(self):
        self.assertEqual(self.frames(self.fixture), self.frames(self.fixture, pixel="rgba"))

    def test_seek_pts_are_relative_to_requested_position(self):
        pts = self.frames(self.fixture, seek=0.18, count=3)
        self.assertAlmostEqual(pts[0], 0.14, places=4)
        self.assertAlmostEqual(pts[1] - pts[0], 0.04, places=4)

    def test_subtitle_rendering_keeps_the_seek_remainder(self):
        original = self.frames(self.fixture, seek=0.18, count=3)
        for style in ("native", "unified"):
            with self.subTest(style=style):
                self.assertEqual(self.frames(self.fixture, seek=0.18, count=3, subtitle=style), original)

    def test_audio_inserts_silence_for_original_track_delay(self):
        result = subprocess.run([
            FFMPEG, "-nostdin", "-v", "error", "-i", str(self.fixture),
            "-map", "0:a:0", "-vn", "-ac", "2", "-ar", "48000", "-af",
            "aresample=48000:async=1:first_pts=0", "-f", "s16le", "pipe:1",
        ], capture_output=True, timeout=20)
        self.assertEqual(result.returncode, 0, result.stderr.decode(errors="replace"))
        pcm = array.array("h", result.stdout)
        # Audio starts .13 s after the earliest stream (.25 - .12).
        self.assertTrue(all(value == 0 for value in pcm[:int(0.12 * 96000)]))
        self.assertTrue(any(value != 0 for value in pcm[int(0.15 * 96000):int(0.20 * 96000)]))
        self.assertLess(len(pcm) / 96000, 1.1)  # no unbounded apad

    def test_http_range_seeks_keep_the_same_pts_as_local_input(self):
        payload = self.fixture.read_bytes()
        requests = []

        class Handler(BaseHTTPRequestHandler):
            def log_message(self, *_):
                pass

            def do_GET(self):
                requested = self.headers.get("Range", "")
                requests.append(requested)
                match = re.fullmatch(r"bytes=(\d+)-(\d*)", requested)
                start = int(match[1]) if match else 0
                end = min(int(match[2]) if match and match[2] else len(payload) - 1, len(payload) - 1)
                if start >= len(payload):
                    self.send_response(416)
                    self.end_headers()
                    return
                body = payload[start:end + 1]
                self.send_response(206 if match else 200)
                self.send_header("Accept-Ranges", "bytes")
                self.send_header("Content-Type", "video/x-matroska")
                self.send_header("Content-Length", str(len(body)))
                if match:
                    self.send_header("Content-Range", f"bytes {start}-{end}/{len(payload)}")
                self.end_headers()
                try:
                    self.wfile.write(body)
                except (BrokenPipeError, ConnectionResetError):
                    pass

        with ThreadingHTTPServer(("127.0.0.1", 0), Handler) as server:
            worker = threading.Thread(target=server.serve_forever, daemon=True)
            worker.start()
            try:
                url = f"http://127.0.0.1:{server.server_port}/fixture.mkv"
                for seek in (0, 0.18, 0.30):
                    with self.subTest(seek=seek):
                        self.assertEqual(self.frames(url, seek=seek, count=3), self.frames(self.fixture, seek=seek, count=3))
            finally:
                server.shutdown()
                worker.join(timeout=2)
        self.assertTrue(requests)
        self.assertTrue(any(value.startswith("bytes=") for value in requests))

    @unittest.skipUnless(os.environ.get("MEDIA_TIMING_SAMPLE"), "local sample not supplied")
    def test_user_sample_start_and_seek_remainder(self):
        sample = Path(os.environ["MEDIA_TIMING_SAMPLE"])
        self.assertAlmostEqual(self.frames(sample, count=3)[0], 0.086, places=4)
        for seek in (1, 10, 300):
            with self.subTest(seek=seek):
                self.assertAlmostEqual(self.frames(sample, seek=seek, count=3)[0], 0.006, places=4)


if __name__ == "__main__":
    unittest.main()
