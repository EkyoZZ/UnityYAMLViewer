"""Local worker tests. No model, network or audio device is needed."""
import io
import json
import runpy
from types import SimpleNamespace
from pathlib import Path
import unittest
from unittest.mock import patch

worker = runpy.run_path(str(Path(__file__).parents[1] / "src/qwen_tts/worker.py"))
narration_text = worker["narration_text"]


class Directions(unittest.TestCase):
    def test_mixed_speech_and_narration(self):
        for left, right in [("“", "”"), ("「", "」"), ("『", "』"), ('"', '"')]:
            question = left + "听见了吗？" + right
            sentence = "他问：" + question + "她点点头。"
            self.assertEqual(narration_text(sentence), (sentence, None))

    def test_quote_survives_sentence_boundaries(self):
        sentence, opening = narration_text("她说：“等等！")
        self.assertEqual(sentence, "她说：“等等！”")
        sentence, opening = narration_text("你听见了吗？", opening)
        self.assertEqual(sentence, "“你听见了吗？”")
        sentence, opening = narration_text("好像有人在敲门。”", opening)
        self.assertEqual(sentence, "“好像有人在敲门。”")
        self.assertIsNone(opening)

    def test_cues_are_distinct_from_quoted_terms(self):
        self.assertEqual(narration_text("他问道：几点钟了？"), ("他问道：“几点钟了？”", None))
        for line in ["书上写着“春天”两个字。", '他把"好"字划掉了。', "她知道：时间不多了。"]:
            self.assertEqual(narration_text(line), (line, None))

    def test_one_generation_per_sentence_and_no_quote_leak_between_paragraphs(self):
        run = worker["run"]
        calls = []
        def fake_synthesis(model, text, sid, speed, style, pipe):
            calls.append((text, sid, style))
            return 24000, b"\0\0"

        cases = [("他问：“来吗？”", False, 1), ("她说：“快来！", False, 0),
                 ("走吧。", True, 0), ("雨停了。", False, 0), ("他问：来吗？", False, 2)]
        requests = [dict(text=line, sid=0, style=style, speed=1.0, continuation=cont)
                    for line, cont, style in cases]
        stdin = io.BytesIO(b"".join(json.dumps(r).encode() + b"\n" for r in requests))
        with patch.dict(run.__globals__, setup=lambda _: (None, None, []),
                        load_model=lambda *args: object(), synthesize=fake_synthesis), \
                patch("sys.argv", ["worker", ".", "."]), \
                patch("sys.stdin", SimpleNamespace(buffer=stdin)):
            self.assertEqual(run(io.BytesIO(), False, False), 0)
        self.assertEqual(calls, [("他问：“来吗？”", 0, 1), ("她说：“快来！”", 0, 0),
                                 ("“走吧。”", 0, 0), ("雨停了。", 0, 0), ("他问：来吗？", 0, 2)])

    def test_speaker_prompt_and_sampling_stay_fixed_for_dialogue_and_prose(self):
        import numpy as np
        calls = []
        def record(**kwargs):
            calls.append(kwargs)
            return [np.full(1200, 0.05, dtype=np.float32)], 24000
        tts = SimpleNamespace(model=SimpleNamespace(speech_tokenizer=None),
                              generate_custom_voice=record)
        with patch.dict("sys.modules", torch=SimpleNamespace(manual_seed=lambda _: None)):
            for style in (0, 1):
                for sentence in ("窗外飘着小雨。", "他问：“走吗？”", "“好！”"):
                    worker["synthesize"](tts, sentence, 0, 1.0, style)
                self.assertEqual({r["instruct"] for r in calls}, {worker["STYLES"][style]})
                self.assertEqual({r["speaker"] for r in calls}, {"Serena"})
                self.assertEqual({r["subtalker_temperature"] for r in calls}, {0.7})
                calls.clear()


class Levels(unittest.TestCase):
    def test_different_levels_converge_without_lifting_silence(self):
        import numpy as np
        gain = worker["voice_gain"]
        level = worker["level_voice"]
        quiet = np.zeros(24000, np.float32)
        self.assertIsNone(gain(np, quiet, 24000))
        self.assertIsNone(gain(np, quiet + 0.0001, 24000))
        wave = np.sin(np.arange(24000) * np.pi / 40).astype(np.float32)
        for amplitude in (0.04, 0.08, 0.15):
            audio = np.concatenate((quiet, wave * amplitude))
            y = level(np, audio, gain(np, audio, 24000))
            self.assertEqual(audio.shape, y.shape)
            self.assertFalse(y[:24000].any())
            self.assertAlmostEqual(10 * np.log10(np.mean(y[24000:] ** 2)), -25, places=2)

    def test_peaks_are_bounded_and_gain_survives_stream_splits(self):
        import numpy as np
        level = worker["level_voice"]
        wave = np.linspace(-1, 1, 24000, dtype=np.float32)
        output = level(np, wave, 2)
        self.assertTrue(np.max(np.abs(output)) < 1.0)
        np.testing.assert_array_equal(
            output, np.concatenate([level(np, part, 2) for part in np.split(wave, 4)])
        )


if __name__ == "__main__":
    unittest.main()
