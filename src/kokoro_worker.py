"""Offline Kokoro v1.1. Read UTF-8 JSON lines and return framed mono PCM."""

from array import array
import json
import os
from pathlib import Path
import struct
import sys


def offline_only(event, args):
    if event.startswith("socket."):
        raise PermissionError


def load_model(sherpa, directory):
    # Sherpa separates lexicon/FST paths with commas. Relative file names also
    # work when the installation directory itself contains a comma or Unicode.
    os.chdir(directory)
    kokoro = sherpa.OfflineTtsKokoroModelConfig(
        model="model.onnx",
        voices="voices.bin",
        tokens="tokens.txt",
        data_dir="espeak-ng-data" if Path("espeak-ng-data").is_dir() else "",
        lexicon="lexicon-us-en.txt,lexicon-zh.txt",
    )
    rules = ("phone-zh.fst", "date-zh.fst", "number-zh.fst")
    config = sherpa.OfflineTtsConfig(
        model=sherpa.OfflineTtsModelConfig(
            kokoro=kokoro, provider="cpu", num_threads=2, debug=False
        ),
        rule_fsts=",".join(name for name in rules if Path(name).is_file()),
    )
    if not config.validate():
        raise ValueError
    tts = sherpa.OfflineTts(config)
    if tts.num_speakers != 103 or tts.sample_rate != 24000:
        raise ValueError
    return tts


def synthesize(tts, text, sid, speed):
    audio = tts.generate(text=text, sid=sid, speed=speed)
    samples = audio.samples
    if audio.sample_rate != tts.sample_rate or not len(samples):
        raise ValueError
    pcm = array("h", (max(-32768, min(32767, round(s * 32768))) for s in samples))
    if sys.byteorder != "little":
        pcm.byteswap()
    return audio.sample_rate, pcm.tobytes()


def respond(pipe, rate, data):
    pipe.write(struct.pack("<II", rate, len(data)))
    pipe.write(data)
    pipe.flush()


def run(pipe, check):
    # Never relay exception details or native logs, which can include book text.
    error = "Kokoro 运行时加载失败"
    try:
        sys.dont_write_bytecode = True
        sys.addaudithook(offline_only)
        runtime = Path(sys.argv[1])
        if not (runtime / "sherpa_onnx" / "__init__.py").is_file():
            raise ImportError
        # Keep these handles alive until the last inference, including any
        # native libraries loaded lazily by the provider.
        dll_dirs = [
            os.add_dll_directory(folder)
            for folder in (runtime / "sherpa_onnx" / "lib", runtime / "sherpa_onnx_core" / "lib", runtime / "numpy.libs")
            if os.name == "nt" and folder.is_dir()
        ]
        sys.path.insert(0, str(runtime))
        import sherpa_onnx

        error = "Kokoro 模型加载失败"
        tts = load_model(sherpa_onnx, sys.argv[2])
        if check:
            error = "Kokoro 语音合成失败"
            synthesize(tts, "你好。", 3, 1.0)
            return 0
    except Exception:
        if check:
            pipe.write(error.encode("utf-8"))
        else:
            respond(pipe, 0, error.encode("utf-8"))
        return 1

    for line in sys.stdin.buffer:
        error = "朗读参数无效"
        try:
            request = json.loads(line.decode("utf-8"))
            text, sid, speed = request["text"], request["sid"], request["speed"]
            if not isinstance(text, str) or not text.strip():
                raise ValueError
            if type(sid) is not int or not 0 <= sid < tts.num_speakers:
                raise ValueError
            if type(speed) not in (float, int) or not 0.25 <= speed <= 4:
                raise ValueError
            error = "Kokoro 语音合成失败"
            rate, data = synthesize(tts, text, sid, speed)
        except Exception:
            rate, data = 0, error.encode("utf-8")
        respond(pipe, rate, data)
    return 0


if __name__ == "__main__":
    check = sys.argv[3:] == ["--check"]
    # Reserve a private copy of the protocol pipe before loading native code.
    with os.fdopen(os.dup(2 if check else 1), "wb") as output:
        with open(os.devnull, "wb") as sink:
            os.dup2(sink.fileno(), 1)
            os.dup2(sink.fileno(), 2)
        try:
            sys.exit(run(output, check))
        except BrokenPipeError:
            sys.exit(1)
