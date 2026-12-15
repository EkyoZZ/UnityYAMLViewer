"""Local Qwen3-TTS 12 Hz CustomVoice worker. One JSON line per sentence."""

import json
import os
from pathlib import Path
import re
import struct
import sys
from types import ModuleType, SimpleNamespace


SPEAKERS = (
    "Serena", "Uncle_Fu", "Vivian", "Dylan", "Eric",
    "Ryan", "Aiden", "Ono_Anna", "Sohee",
)
STYLES = (
    "用本人原声自然平稳地朗读，保持音色和音高稳定，语速适中，对白语气自然。",
    "用本人原声连贯地朗读小说，保持音色和音高稳定。旁白平和，对白仅随标点略有起伏，始终由同一人讲述。",
    "用温柔亲切的声音轻声讲述，语气柔和，停顿舒缓。",
    "用沉稳从容的声音讲述，吐字清晰，重音克制，句尾自然收住。",
    "压低声音，带着悬念讲述，节奏由缓到紧，关键处稍作停顿。",
)


class CudaUnavailable(RuntimeError):
    pass


QUOTES = {"“": "”", "「": "」", "『": "』", '"': '"', "‘": "’"}
SPEECH_CUE = re.compile(
    r"(?:[说說问問答喊叫叹嘆嚷笑喝]道?|回应|回應|提醒|嘱咐|低语|低語|开口|開口)[：:]"
)


def narration_text(text, opening=None):
    """Use punctuation for dialogue while keeping one speaker prompt per style."""
    # Keep an attribution and its dialogue in the same model context. Supply
    # missing quotes to the model only; the reader still highlights the source.
    prefix = opening or ""
    if not opening and not any(ch in QUOTES for ch in text):
        cue = SPEECH_CUE.search(text)
        if cue and text[cue.end():].strip():
            return text[:cue.end()] + "“" + text[cue.end():] + "”", None
    for ch in text:
        if opening:
            if ch == QUOTES[opening]:
                opening = None
        elif ch in QUOTES:
            opening = ch
    return prefix + text + QUOTES.get(opening, ""), opening


def offline_only(event, args):
    if event in {
        "socket.connect", "socket.bind", "socket.sendto", "socket.sendmsg",
        "socket.getaddrinfo", "socket.gethostbyname", "socket.gethostbyaddr",
        "socket.getnameinfo",
    }:
        raise PermissionError


def setup(runtime):
    sys.addaudithook(offline_only)
    os.environ.update(
        HF_HUB_OFFLINE="1",
        HF_HUB_DISABLE_XET="1",
        TRANSFORMERS_OFFLINE="1",
        HF_HUB_DISABLE_TELEMETRY="1",
        HF_HUB_DISABLE_IMPLICIT_TOKEN="1",
        TOKENIZERS_PARALLELISM="false",
        OMP_NUM_THREADS="2",
        OMP_THREAD_LIMIT="2",
        MKL_NUM_THREADS="2",
        NUMBA_NUM_THREADS="2",
        NUMBA_DISABLE_JIT="1",
        OPENBLAS_NUM_THREADS="1",
        TORCHDYNAMO_DISABLE="1",
    )
    sys.path.insert(0, str(runtime))
    # Keep the handles alive for delayed imports of native libraries.
    dll_dirs = [
        os.add_dll_directory(folder)
        for folder in (runtime / "torch" / "lib", runtime / "numpy.libs", runtime / "scipy.libs")
        if os.name == "nt" and folder.is_dir()
    ]
    import torch

    torch.set_num_threads(min(2, os.cpu_count() or 1))
    torch.set_num_interop_threads(1)
    # qwen-tts 0.1.1 eagerly imports its legacy 25 Hz encoder, which imports
    # sox and probes a system executable. Only the 12 Hz decoder is used here.
    sys.modules["sox"] = ModuleType("sox")
    try:
        from qwen_tts import Qwen3TTSModel
    finally:
        sys.modules.pop("sox", None)
    return torch, Qwen3TTSModel, dll_dirs


def load_model(torch, model_class, directory, cuda):
    config = json.loads((directory / "config.json").read_text(encoding="utf-8"))
    if (
        config["tts_model_type"] != "custom_voice"
        or config["tts_model_size"] != "1b7"
        or config["tokenizer_type"] != "qwen3_tts_tokenizer_12hz"
    ):
        raise ValueError
    device, dtype = "cpu", torch.float32
    if cuda:
        if not torch.cuda.is_available():
            raise CudaUnavailable
        device = "cuda:0"
        native_bf16 = torch.cuda.is_bf16_supported(including_emulation=False)
        dtype = torch.bfloat16 if native_bf16 else torch.float16
    tts = model_class.from_pretrained(
        str(directory), local_files_only=True, use_safetensors=True,
        device_map=device, dtype=dtype, attn_implementation="sdpa",
    )
    # qwen-tts forwards the same device_map to the separate audio decoder.
    if cuda:
        for module in (tts.model, tts.model.speech_tokenizer.model):
            if any(not p.is_cuda for p in module.parameters()):
                raise CudaUnavailable
    if not {s.lower() for s in SPEAKERS}.issubset(tts.get_supported_speakers()):
        raise ValueError
    if cuda:
        accelerate_predictor(torch, tts.model.talker.code_predictor)
    return tts


def accelerate_predictor(torch, predictor):
    """Capture only the fixed 15 residual codebooks of the pinned 12 Hz model.

    Each 80 ms of audio otherwise runs a second Transformers generate loop.
    Keep the main talker, its stop condition and the native audio decoder intact.
    """
    if (predictor.config.num_code_groups != 16
            or predictor.config._attn_implementation != "sdpa"):
        return
    original = predictor.generate
    graph = src = dst = captured_temperature = None

    def predict(x, temperature):
        cache = ids = None
        tokens = []
        for step in range(15):
            # Unpadded batch of one: SDPA is causal on the two-token prefill,
            # then each new query attends to the entire prefix.
            out = predictor(
                inputs_embeds=x if step == 0 else None, input_ids=ids,
                use_cache=True, past_key_values=cache, generation_steps=step,
                attention_mask={"full_attention": None}, return_dict=True,
            )
            cache = out.past_key_values
            scores = out.logits[:, -1, :].float() / temperature
            cutoff = torch.topk(scores, 50, dim=-1).values[:, -1:]
            probs = torch.softmax(scores.masked_fill(scores < cutoff, -torch.inf), dim=-1)
            ids = torch.multinomial(probs, 1)
            tokens.append(ids)
        return torch.cat(tokens, dim=-1)

    def generate(**kwargs):
        nonlocal graph, src, dst, captured_temperature
        x = kwargs["inputs_embeds"]
        temperature = kwargs.get("temperature")
        if (x.shape[:2] != (1, 2) or kwargs.get("max_new_tokens") != 15
                or not kwargs.get("do_sample") or kwargs.get("top_k") != 50
                or kwargs.get("top_p") != 1.0 or temperature not in (0.7, 0.9)):
            return original(**kwargs)
        # The graph captures scalar constants. A warm worker can change
        # style between previews, so never reuse a graph for a different one.
        if graph is None or captured_temperature != temperature:
            try:
                graph = src = dst = None
                src = x.clone()
                stream = torch.cuda.Stream()
                stream.wait_stream(torch.cuda.current_stream())
                # Warm-up should not consume the first sentence's random draws.
                with torch.random.fork_rng(devices=[x.device]):
                    with torch.cuda.stream(stream):
                        predict(src, temperature)
                        predict(src, temperature)
                    torch.cuda.current_stream().wait_stream(stream)
                    graph = torch.cuda.CUDAGraph()
                    with torch.cuda.graph(graph, stream=stream):
                        dst = predict(src, temperature)
                    captured_temperature = temperature
            except torch.cuda.OutOfMemoryError:
                raise
            except RuntimeError:
                # Older drivers can lack graph support. Stay on the same GPU.
                predictor.generate = original
                return original(**kwargs)
        src.copy_(x)
        graph.replay()
        return SimpleNamespace(sequences=dst.clone())

    predictor.generate = generate


def change_speed(np, samples, rate, speed):
    # The model has no numerical tempo control. Cross-fade waveform-similar
    # 20 ms overlaps at the requested tempo without shifting the voice pitch.
    hop = rate // 50
    size = round(len(samples) / speed)
    if speed == 1.0 or min(size, len(samples)) <= 2 * hop:
        return samples
    result = np.empty(size, dtype=np.float32)
    result[:2 * hop] = samples[:2 * hop]
    fade = np.linspace(0, 1, hop, dtype=np.float32)
    for out in range(hop, size - hop, hop):
        length = min(2 * hop, size - out)
        latest = len(samples) - length
        expected = min(round(out * speed), latest)
        left, right = max(0, expected - hop // 2), min(latest, expected + hop // 2)
        tail = result[out:out + hop]
        if out + length == size:
            start = latest
        elif np.dot(tail, tail) < 1e-7:
            start = expected
        else:
            candidates = samples[left:right + hop]
            power = np.concatenate(([0.0], np.cumsum(candidates**2, dtype=np.float64)))
            scores = np.correlate(candidates, tail, mode="valid")
            scores /= np.sqrt(power[hop:] - power[:-hop] + 1e-9)
            start = left + int(np.argmax(scores))
        block = samples[start:start + length]
        tail += (block[:hop] - tail) * fade
        result[out + hop:out + length] = block[hop:]
    return result


def pcm_bytes(np, samples):
    if not samples.size or not np.isfinite(samples).all():
        raise ValueError
    return np.clip(np.rint(samples * 32768), -32768, 32767).astype("<i2").tobytes()


def voice_gain(np, samples, rate):
    # Use voiced 20 ms windows, excluding pauses. Leave silence alone and
    # wait for speech if the first block contains only background noise.
    hop = rate // 50
    frames = samples[:len(samples) // hop * hop].reshape(-1, hop)
    if not len(frames):
        return None
    power = np.mean(frames ** 2, axis=1, dtype=np.float64)
    active = power[power > max(1e-5, power.max() * 10 ** (-25 / 10))]
    if not len(active):
        return None
    return float(np.clip(10 ** (-25 / 20) / np.sqrt(active.mean()), 0.5, 2.0))


def level_voice(np, samples, gain):
    scaled = samples * gain
    # Soft knee above 90% of full scale. Never turn a loud syllable into
    # a clipped plateau, even if the opening of the sentence was quiet.
    peaks = np.abs(scaled) > 0.9
    if np.any(peaks):
        x = scaled[peaks]
        scaled[peaks] = np.sign(x) * (0.9 + 0.098 * np.tanh((np.abs(x) - 0.9) / 0.098))
    return scaled


def synthesize(tts, text, sid, speed, style, pipe=None):
    import numpy as np
    import torch

    # Observe the same codes the pinned model would stack at sentence end.
    # Preserve the sentence context (including the style prompt) across chunks.
    codes = []
    sent = 0
    decoder = tts.model.speech_tokenizer
    stable = style in (0, 1)
    gain = None

    def encode(samples, rate):
        nonlocal gain
        # Lock one gain for this utterance, including its final (often very
        # quiet) tail. Never measure the overlapping decoder context twice.
        if stable:
            if gain is None:
                gain = voice_gain(np, samples, rate)
            if gain is not None:
                samples = level_voice(np, samples, gain)
        return pcm_bytes(np, samples)

    def on_code(_module, _args, result):
        nonlocal sent
        code = result.hidden_states[-1]
        if code is None:  # prompt prefill
            return
        codes.append(code)
        if len(codes) % 16:
            return
        # The 12 Hz decoder is causal. Retain preceding context, plus a tail
        # for tempo overlaps. Positions are relative to the original sentence.
        offset = max(0, len(codes) - 64)
        block = torch.stack(codes[offset:], dim=1)
        waves, rate = decoder.decode({"audio_codes": block})
        if rate != 24000:
            raise ValueError
        wave = change_speed(np, waves[0], rate, speed)
        start = sent - round(offset * decoder.get_decode_upsample_rate() / speed)
        stop = len(wave) - round(rate * 0.08 / speed)
        if not 0 <= start < stop:
            raise ValueError
        respond(pipe, rate | 0x80000000, encode(wave[start:stop], rate))
        sent += stop - start

    # A sentence is normally at most 120 characters. Limit runaway generation
    # even when the model fails to predict a stop token on a very short input.
    generation = {}
    if stable:
        # Reset both samplers for each passage. Keep the residual codebook
        # settings compatible with the accelerated 15-step CUDA graph.
        torch.manual_seed(42)
        generation = dict(temperature=0.60, top_k=16, subtalker_temperature=0.70)
    hook = tts.model.talker.register_forward_hook(on_code) if pipe is not None else None
    try:
        waves, rate = tts.generate_custom_voice(
            text=text, language="Chinese", speaker=SPEAKERS[sid],
            instruct=STYLES[style],
            max_new_tokens=min(960, 64 + 7 * len(text)), **generation,
        )
    finally:
        if hook is not None:
            hook.remove()
    if rate != 24000 or len(waves) != 1:
        raise ValueError
    samples = np.asarray(waves[0], dtype=np.float32).reshape(-1)
    if not samples.size or not np.isfinite(samples).all() or np.max(np.abs(samples)) < 1e-6:
        raise ValueError
    samples = change_speed(np, samples, rate, speed)
    return rate, encode(samples[sent:], rate)


def error_message(exc, fallback, cuda):
    # Native exceptions can include the actual input. Never send them to the UI.
    # Chained loader errors may wrap one another more than once.
    seen = set()
    while exc is not None and id(exc) not in seen:
        seen.add(id(exc))
        code = getattr(exc, "winerror", None)
        message = str(exc).lower()
        if cuda and (type(exc).__name__ == "OutOfMemoryError" or any(
            part in message for part in (
                "cuda out of memory", "cuda error: out of memory",
                "cublas_status_alloc_failed", "cudnn_status_alloc_failed",
            )
        )):
            return "Qwen3-TTS 显存不足，请释放显存后重试。"
        if isinstance(exc, MemoryError) or code in (8, 14, 1455) or any(
            part in message for part in ("out of memory", "can't allocate memory", "winerror 1455")
        ):
            return "Qwen3-TTS 可用内存不足。"
        if code in (126, 127, 193, 1114) or "dll load failed" in message:
            return "Qwen3-TTS 依赖库加载失败，请检查 Microsoft Visual C++ 2015–2022 x64 运行库。"
        if cuda and (isinstance(exc, CudaUnavailable) or any(
            part in message for part in ("cuda", "cublas", "cudnn", "nvidia")
        )):
            fallback = "Qwen3-TTS 无法使用 CUDA，请检查 NVIDIA 显卡驱动和 GPU 运行环境。"
        exc = exc.__cause__ or exc.__context__
    return fallback


def respond(pipe, rate, data):
    pipe.write(struct.pack("<II", rate, len(data)))
    pipe.write(data)
    pipe.flush()


def run(pipe, check, cuda):
    error = "Qwen3-TTS 运行时加载失败"
    try:
        torch, model_class, dll_dirs = setup(Path(sys.argv[1]).resolve(strict=True))
        error = "Qwen3-TTS 模型加载失败"
        tts = load_model(torch, model_class, Path(sys.argv[2]).resolve(strict=True), cuda)
        if check:
            error = "Qwen3-TTS 语音合成失败"
            synthesize(tts, "你好。", 0, 1.0, 0)
            return 0
    except Exception as exc:
        data = error_message(exc, error, cuda).encode("utf-8")
        if check:
            pipe.write(data)
        else:
            respond(pipe, 0, data)
        return 1

    respond(pipe, 1, b"")  # loaded, no audio yet
    opening = None
    for line in sys.stdin.buffer:
        error = "朗读参数无效"
        try:
            request = json.loads(line.decode("utf-8"))
            text, sid = request["text"], request["sid"]
            style, speed = request["style"], request["speed"]
            if not isinstance(text, str) or not text.strip() or len(text) > 512:
                raise ValueError
            if type(sid) is not int or not 0 <= sid < len(SPEAKERS):
                raise ValueError
            if type(style) is not int or not 0 <= style < len(STYLES):
                raise ValueError
            if type(speed) not in (float, int) or not 0.75 <= speed <= 2.0:
                raise ValueError
            error = "Qwen3-TTS 语音合成失败"
            if not request.get("continuation") or style not in (0, 1):
                opening = None
            if style in (0, 1):
                text, opening = narration_text(text, opening)
            rate, data = synthesize(tts, text, sid, speed, style, pipe if cuda else None)
        except Exception as exc:
            rate, data = 0, error_message(exc, error, cuda).encode("utf-8")
        respond(pipe, rate, data)
    return 0


if __name__ == "__main__":
    check = "--check" in sys.argv[3:]
    cuda = "--cuda" in sys.argv[3:]
    # Isolate protocol frames from native library diagnostics.
    with os.fdopen(os.dup(2 if check else 1), "wb") as output:
        with open(os.devnull, "wb") as sink:
            os.dup2(sink.fileno(), 1)
            os.dup2(sink.fileno(), 2)
        try:
            sys.exit(run(output, check, cuda))
        except BrokenPipeError:
            sys.exit(1)
