"""Solvane Act I English performances. See EXPRESSIVE_NEURAL_VOICES_AND_NPC_ACTING.md.

Build on macOS with --model-dir pointing to the timed Kokoro v1.0 release.
--verify only needs NumPy and Core Audio. --retake NPC_ID bypasses frozen takes.
No downloads, paid services or operating system speech synthesis.
"""
import argparse
from functools import lru_cache
from hashlib import file_digest, sha256
from importlib.util import find_spec
import json
import os
from math import ceil, log10
from pathlib import Path
import re
import subprocess
import sys
from tempfile import TemporaryDirectory
from typing import NamedTuple
import wave

if __name__ == "__main__" and find_spec("numpy") is None:
    python = Path("/Applications/Blender.app/Contents/Resources/5.3/python/bin/python3.13")
    if not python.is_file() or python.samefile(sys.executable):
        raise SystemExit("Install the voice build environment or use NumPy for --verify.")
    os.execv(python, [str(python), "-B", *sys.argv])

import numpy as np

ROOT = Path(__file__).resolve().parents[2]
AUDIO = ROOT / "assets/runtime/audio"
META = AUDIO / "voices_meta.json"
RATE, FPS, TARGET, BITRATE = 48000, 30, -16, 72000
FRAME = RATE // FPS
ENGINE = "Kokoro-82M v1.0"
LICENSE = "Apache-2.0"
MODEL = "kokoro-v1.0.onnx"
VOICES = "voices-v1.0.bin"
# thewh1teagle/kokoro-onnx release model-files-v1.1. The earlier graph lacks timings.
DIGESTS = {
    MODEL: "beb0d1848dee9a49da392cc3df26958d46cfa35d321edf434f52949153f0df3a",
    VOICES: "bca610b8308e8d99f32e6fe4197e7ec01679264efed0cac9140fe9c29f1fbf7d",
}


class Voice(NamedTuple):
    blend: dict[str, int]
    lang: str
    speed: float
    semitones: float
    warmth_hz: int
    warmth_db: float
    reflections: tuple[tuple[int, float], ...]


CAST = {
    "elder_bellkeeper": Voice(dict(bm_lewis=48, bm_george=32, am_santa=20), "en-gb",
                              .91, -.8, 205, 2.0, ((23, .052), (43, .037), (79, .019))),
    "bellkeeper": Voice(dict(am_fenrir=60, am_michael=40), "en-us",
                        1.0, -.2, 275, .8, ((31, .049), (68, .019))),
    "tide_cantor": Voice(dict(bf_isabella=47, bf_emma=36, bf_alice=17), "en-gb",
                         .92, .15, 320, 1.1, ((41, .042), (71, .032), (105, .017))),
    "root_warden": Voice(dict(am_onyx=72, am_michael=28), "en-us",
                         .89, -.65, 155, 1.9, ((36, .032),)),
    "ferrymaster": Voice(dict(af_kore=74, af_sarah=26), "en-us",
                         .98, -.6, 250, 1.2, ((47, .036),)),
    "grove_archivist": Voice(dict(bf_lily=72, bf_emma=28), "en-gb",
                             .96, -.95, 235, 1.3, ((27, .036), (49, .021))),
    "merchant": Voice(dict(am_puck=100), "en-us", 1.04, .35, 245, .7, ()),
    "tailor": Voice(dict(af_heart=70, af_bella=30), "en-us", .99, .55, 295, .9, ((27, .04),)),
    "crypt_keeper": Voice(dict(bf_emma=40, af_nicole=60), "en-gb",
                          1.13, -.45, 265, 1.3, ((34, .065), (62, .043), (99, .023))),
}


class Beat(NamedTuple):
    emotion: str
    gesture: str
    tilt: int
    accent: str
    pause_ms: int
    pace: float = 1.0


# The accent word drives both the vocal inflection and the gesture apex.
# Pauses are minima at sentence breaks. Preserve longer breaths in the performance.
DIRECTION = {
    "bellkeeper": Beat("wonder", "lean_in", 5, "gap", 300),
    "ferrymaster": Beat("warm_wisdom", "open_hand", 3, "ear", 280),
    "grove_archivist": Beat("solemn", "look_skyward", -4, "stones", 360),
    "merchant": Beat("encouraging", "open_hand", 2, "pier", 225),
    "tailor": Beat("encouraging", "nod", 4, "wicks", 265),
    "crypt_keeper": Beat("urgent", "lean_in", -3, "clear", 300, 1.04),
    "fc01_elder": Beat("warm_wisdom", "open_hand", 4, "knocks", 410),
    "fc01_hand": Beat("solemn", "lean_in", -5, "third", 520, .97),
    "fc02_elder": Beat("warm_wisdom", "open_hand", 3, "breakfast", 295, 1.03),
    "fc02_pearl": Beat("urgent", "lean_in", -4, "down", 325),
    "fc03_elder": Beat("encouraging", "nod", 3, "both", 320, 1.03),
    "fc03_cast": Beat("encouraging", "nod", 5, "yours", 320, .91),
    "fc03_win": Beat("encouraging", "open_hand", 5, "teeth", 385),
    "fc04_elder": Beat("warm_wisdom", "nod", -3, "still", 325),
    "fc04_fit": Beat("warm_wisdom", "open_hand", 3, "swing", 300),
    "fc04_chime": Beat("encouraging", "lean_in", 4, "you", 435, .96),
    "fc05_elder": Beat("solemn", "look_skyward", -4, "rope", 455, 1.04),
    "fc05_land": Beat("encouraging", "open_hand", 3, "twice", 250),
    "q0_c_gate": Beat("solemn", "lean_in", -3, "slack", 390),
    "q0_c_knot": Beat("warm_wisdom", "nod", 6, "hammock", 300, .96),
    "q1_1_wrist": Beat("warm_wisdom", "open_hand", 4, "patience", 350),
    "q1_1_rescue": Beat("solemn", "lean_in", -5, "hound", 365),
    "q1_1_map": Beat("wonder", "lean_in", 6, "curling", 295),
    "q1_2_call": Beat("urgent", "lean_in", -3, "rope", 210, 1.03),
    "q1_2_teeth": Beat("warm_wisdom", "open_hand", 2, "easy", 340, .94),
    "q1_2_loop": Beat("wonder", "nod", 5, "own", 345),
    "q1_3_arch": Beat("encouraging", "open_hand", 4, "walk", 330, .97),
    "q1_3_down": Beat("wonder", "look_skyward", 6, "sky", 355),
    "q1_3_lock": Beat("encouraging", "nod", 2, "lower", 220, 1.13),
    "q1_s1_offer": Beat("encouraging", "open_hand", 6, "thumb", 355),
    "q1_s1_patch": Beat("encouraging", "nod", -4, "farther", 390, .96),
    "q1_s2_offer": Beat("warm_wisdom", "open_hand", 3, "bench", 300),
    "q1_s2_settle": Beat("encouraging", "nod", -6, "floor", 305, .92),
    "q2_1_board": Beat("encouraging", "lean_in", 5, "spoons", 310),
    "q2_1_water": Beat("solemn", "open_hand", -3, "clink", 400, .97),
    "q2_1_dock": Beat("wonder", "nod", 4, "staircase", 280),
    "q2_2_ask": Beat("wonder", "open_hand", 5, "slippers", 410),
    "q2_2_fork": Beat("warm_wisdom", "lean_in", 4, "mind", 365),
    "q2_2_mark": Beat("solemn", "lean_in", -5, "gap", 485, .95),
    "q2_3_road": Beat("encouraging", "open_hand", 3, "north", 330),
    "q2_3_spring": Beat("warm_wisdom", "look_skyward", 4, "rings", 255, 1.13),
    "q2_3_ring": Beat("wonder", "lean_in", -4, "growing", 425, .96),
    "q2_4_warn": Beat("solemn", "look_skyward", -3, "warning", 455),
    "q2_4_peg": Beat("encouraging", "nod", 2, "notch", 350),
    "q2_4_key": Beat("warm_wisdom", "open_hand", 3, "three", 475, .98),
    "q3_1_door": Beat("encouraging", "nod", 3, "heavy", 305),
    "q3_1_rail": Beat("urgent", "lean_in", -4, "clear", 180, 1.06),
    "q3_1_anchor": Beat("urgent", "open_hand", 2, "tap", 220, 1.03),
    "q3_1_cut": Beat("solemn", "lean_in", -5, "cut", 405),
    "q3_1_below": Beat("urgent", "lean_in", -2, "still", 300, .85),
    "q3_1_reply": Beat("warm_wisdom", "nod", -4, "go", 525, .91),
    "q3_1_after": Beat("encouraging", "open_hand", 4, "myself", 375, .97),
    "q3_1_next": Beat("wonder", "look_skyward", 5, "nail", 330),
}
SPEAKERS = dict(Elder="elder_bellkeeper", Keeper="bellkeeper", Ferry="ferrymaster",
                Cantor="tide_cantor", Archivist="grove_archivist", Warden="root_warden")
# Opening lines from auth_http/lore.rs and island conversation cards in ui/hud.js.
GREETINGS = {
    "bellkeeper": "Hear that gap between the chimes?",
    "ferrymaster": "Hold a Tide Pearl to your ear aboard the Suntide Skiff.",
    "grove_archivist": "The day the Archon tried to hold a single note forever, our stones forgot how to fall.",
    "merchant": "Press skyfin oil at the fishing table. The Dawn-Skiff leaves from the southern pier.",
    "tailor": "I weave windwood into lamp wicks. Bring some to the frame beside the forge.",
    "crypt_keeper": "Three rooms lie past the gate. Watch the floor and step clear of the stripes before your turn ends.",
}


def script():
    """Use authored caption keys, checking speaker, order and text against the server."""
    quests = ROOT / "crates/server-zone/src/quests"
    source = "\n".join((quests / name).read_text() for name in ("chapter0.rs", "mainland.rs"))
    server = re.findall(r'\(\s*"(\w+)",\s*"([^"]+)",?\s*\)', source)
    lore = (ROOT / "docs/lore/ACT_1_STORYLINE_AND_QUESTS.md").read_text()
    beats = []
    lines = [(npc, "greeting", line) for npc, line in GREETINGS.items()]
    for row in lore.splitlines():
        if match := re.match(r"### (Q\d+\.\w+) ", row):
            quest = match[1].lower().replace(".", "_")
            stem = "fc0" + quest[-1] if re.fullmatch("q0_[1-5]", quest) else quest
        if match := re.fullmatch(r"\| (\w+) \| [^|]+ \| (\w+) \| “(.+)” \|", row):
            beat, speaker, line = match.groups()
            beats.append((speaker, line))
            if speaker in SPEAKERS:
                lines.append((SPEAKERS[speaker], f"quest_{stem}_{beat}", line))
    if not beats or server != beats or len({pair[:2] for pair in lines}) != len(lines):
        raise ValueError("Check Act I caption keys, speaker order and server dialogue")
    if len(lines) != 53 or len(DIRECTION) != 53:
        raise ValueError("Expected 53 voiced Act I beats")
    for npc, key, text in lines:
        beat = direction(npc, key)
        if beat.emotion not in {"warm_wisdom", "solemn", "urgent", "wonder", "encouraging"}:
            raise ValueError(f"Unknown emotion {key}")
        if beat.gesture not in {"nod", "open_hand", "lean_in", "look_skyward"}:
            raise ValueError(f"Unknown gesture {key}")
        if sum(CAST[npc].blend.values()) != 100 or beat.accent not in text.lower():
            raise ValueError(f"Invalid blend or accent {npc}/{key}")
    return lines


def convert(src, dst, fmt="WAVE", codec="LEI16@48000", *args):
    subprocess.run(["/usr/bin/afconvert", "-f", fmt, "-d", codec, *args, src, dst], check=True)


def decode(src, work):
    path = work / "mono.wav"
    convert(src, path)
    with wave.open(str(path)) as f:
        if (f.getnchannels(), f.getframerate(), f.getsampwidth()) != (1, RATE, 2):
            raise ValueError(src)
        samples = np.frombuffer(f.readframes(f.getnframes()), "<i2")
        if len(samples) != f.getnframes() or abs(samples.astype(int)).max() >= 32767:
            raise ValueError(f"Truncated or clipped {src}")
    path.unlink()
    return samples / 32768.


def direction(npc, key):
    return DIRECTION[npc if key == "greeting" else key.removeprefix("quest_")]


@lru_cache(maxsize=1)
def load_engine(folder):
    for package in ("onnxruntime", "kokoro_onnx", "scipy"):
        if find_spec(package) is None:
            raise SystemExit("Install the build dependencies in the voice design guide to render.")
    import onnxruntime as rt
    from kokoro_onnx import Kokoro

    for name, digest in DIGESTS.items():
        if not (folder / name).is_file():
            raise SystemExit(f"Missing {name} in {folder}. Use --model-dir with model-files-v1.1.")
        with (folder / name).open("rb") as f:
            if file_digest(f, "sha256").hexdigest() != digest:
                raise ValueError(f"Expected model-files-v1.1 release of {name}")
    options = rt.SessionOptions()
    options.intra_op_num_threads = 4
    session = rt.InferenceSession(str(folder / MODEL), options, providers=["CPUExecutionProvider"])
    return Kokoro.from_session(session, str(folder / VOICES))


def reading(text):
    return (text.replace("skyfin", "sky fin").replace("windwood", "wind wood")
            .replace("Dawn-", "Dawn ").replace("Archon", "Arkon").replace("...", "…"))


def accent_time(engine, phones, voice, beat):
    """Match the actual phone sequence, even where eSpeak links short words."""
    word = engine.tokenizer.phonemize(beat.accent, voice.lang)
    symbols = "".join(p.phoneme for p in phones)
    pattern = re.sub("[ˈˌ]", "", word)
    match = re.search(r"(?:^|(?<= ))[ˈˌ]*" + "[ˈˌ]*".join(pattern) + r"ɹ?(?=[ .,:;!?…]|$)", symbols)
    if not match:
        raise ValueError(f"Missing accent {word} in {symbols}")
    group = phones[match.start():match.end()]
    stressed = next((p for p in group if p.phoneme == "ˈ"), group[0])
    return min(stressed.end + .045, group[-1].end)


def synthesize(engine, voice, beat, text, speed):
    style = sum(engine.get_voice_style(v) * (w / 100) for v, w in voice.blend.items())
    spoken = reading(text)
    pause = max(beat.pause_ms, 500 if "…" in spoken else 0)
    x, rate, phones = engine.create_timed(
        spoken, voice=style, lang=voice.lang, speed=speed, trim=False,
        sentence_pause=pause / 1000, clause_pause=.10 if speed >= 1 else .145,
    )
    if not phones or rate != 24000 or not np.isfinite(x).all():
        raise ValueError(f"Missing neural audio or timing for {text}")
    return x, phones, accent_time(engine, phones, voice, beat)


def prosody(raw, phones, accent, voice, beat):
    """Use one smooth resampling clock for formants, pitch and phone alignment."""
    from scipy.signal import resample_poly

    t = np.arange(len(raw)) / 24000
    focus = np.exp(-.5 * ((t - accent) / .145) ** 2)
    lift = {"solemn": -.65, "warm_wisdom": .65, "urgent": 1.25, "wonder": 1.5, "encouraging": 1.0}
    pitch = voice.semitones + focus * lift[beat.emotion]
    for p in phones:
        if p.phoneme == "?":
            pitch += 1.15 * np.exp(-.5 * ((t - p.start + .18) / .155) ** 2)
        elif p.phoneme == "." and beat.emotion == "solemn":
            pitch -= .6 * np.exp(-.5 * ((t - p.start + .22) / .20) ** 2)
    if voice == CAST["tide_cantor"]:
        pitch += .65 * np.sin(np.pi * (t - accent + .38))
    # Oversample before varying playback rate to preserve the upper consonant band.
    clock = np.cumsum(2 ** (-pitch / 12)) / 24000
    clock -= clock[0]
    high = resample_poly(raw * (1 + .105 * focus), 4, 1)
    source = np.interp(np.arange(round(clock[-1] * RATE)) / RATE, clock, t)
    x = np.interp(source * 96000, np.arange(len(high)), high)
    active = np.flatnonzero(abs(x) > .001)
    if not active.size:
        raise ValueError("Silent take")
    start, end = max(0, active[0] - 720), min(len(x), active[-1] + 1200)
    x = x[start:end]
    fade = np.linspace(0, 1, 240)
    x[:240] *= fade
    x[-240:] *= fade[::-1]
    lead = 2400
    x = np.pad(x, (lead, max(7200, 74400 - lead - len(x))))

    def mapped(seconds):
        return np.interp(seconds, t, clock) + (lead - start) / RATE

    spans = [(p.phoneme, mapped(p.start), mapped(p.end)) for p in phones]
    return x, spans, mapped(accent)


def take(engine, voice, beat, text):
    speed = voice.speed * beat.pace
    for _ in range(4):
        raw, phones, accent = synthesize(engine, voice, beat, text, speed)
        x, spans, apex = prosody(raw, phones, accent, voice, beat)
        if len(x) <= RATE * 5.96:
            return x, spans, apex
        speed *= len(x) / (RATE * 5.69)
    raise ValueError(f"Retake manually: {text}")


def room(dry, voice):
    """Dynamic split-band de-essing, broad chest EQ and damped early reflections."""
    from scipy.ndimage import uniform_filter1d
    from scipy.signal import butter, sosfiltfilt

    def rms(x):
        return np.sqrt(np.maximum(0, uniform_filter1d(x * x, 720)))

    hiss = sosfiltfilt(butter(3, 5200, "high", fs=RATE, output="sos"), dry)
    ratio = rms(hiss) / (.012 + rms(dry))
    x = dry - hiss * np.clip((ratio - .20) * .75, 0, .38)
    x = tone(x, voice.warmth_hz, voice.warmth_db)
    if voice == CAST["elder_bellkeeper"]:
        x = np.tanh(.75 * x) / .75
    early = sosfiltfilt(butter(2, 3700, fs=RATE, output="sos"), x)
    for ms, gain in voice.reflections:
        delay = ms * 48
        x[delay:] += early[:-delay] * gain
    return x


def tone(x, hz, db):
    freq = np.fft.rfftfreq(len(x), 1 / RATE)
    warmth = np.exp(-.5 * (np.log2(np.maximum(freq, 1) / hz) / .77) ** 2)
    highpass = freq ** 2 / np.sqrt(freq ** 4 + 75. ** 4)
    return np.fft.irfft(np.fft.rfft(x) * highpass * 10 ** (db * warmth / 20), n=len(x))


def loudness(x):
    """Mono BS.1770 K weighting at 48 kHz, 400 ms windows, absolute and relative gates."""
    n = 1 << (len(x) + RATE // 4).bit_length()
    z = np.exp(-2j * np.pi * np.fft.rfftfreq(n))
    shelf = (1.53512485958697 - 2.69169618940638*z + 1.19839281085285*z*z)
    shelf /= 1 - 1.69065929318241*z + .73248077421585*z*z
    high = (1-z)**2 / (1 - 1.99004745483398*z + .99007225036621*z*z)
    y = np.fft.irfft(np.fft.rfft(x, n) * shelf * high)[:len(x)]
    energy = np.cumsum(np.r_[0., y*y])[::RATE//10]
    power = (energy[4:] - energy[:-4]) / (RATE * .4)
    gated = power[power > 10 ** ((-70 + .691) / 10)]
    if not gated.size:
        raise ValueError("Silent master")
    return -0.691 + 10 * log10(gated[gated >= gated.mean() * .1].mean())


def true_peak(x):
    """Four-times oversampling of the decoded, band-limited mono signal."""
    n = 1 << (len(x)-1).bit_length()
    bins = np.fft.rfft(x, n)
    bins[-1] *= .5
    return 20 * log10(4 * abs(np.fft.irfft(bins, 4*n)).max())


def limit(wet, target, ceiling):
    """Soft knee on loud transients only. Recover loudness lost to limiting."""
    gain = 10 ** ((target - loudness(wet)) / 20)
    knee = .73 * ceiling
    span = ceiling - knee
    for _ in range(3):
        x = wet * gain
        peaks = np.maximum(0, abs(x) - knee)
        limited = x + np.sign(x) * (span * np.tanh(peaks / span) - peaks)
        gain *= 10 ** ((target - loudness(limited)) / 20)
    return limited


def encode(work, x):
    path, clip = work / "mix.wav", work / "voice.m4a"
    with wave.open(str(path), "wb") as w:
        w.setparams((1, 2, RATE, 0, "NONE", "NONE"))
        w.writeframes(np.rint(x * 32767).astype("<i2").tobytes())
    convert(path, clip, "m4af", "aac", "-b", str(BITRATE), "-s", "0")
    # Freeze CoreAudio's creation/modification timestamps in version-zero headers.
    data = bytearray(clip.read_bytes())
    for atom in (b"mvhd", b"tkhd", b"mdhd"):
        pos = data.index(atom, 0, data.index(b"mdat"))
        if data[pos+4] != 0:
            raise ValueError("Unexpected CoreAudio atom version")
        data[pos+8:pos+16] = bytes(8)
    clip.write_bytes(data)
    decoded = decode(clip, work)
    clip.unlink()
    return bytes(data), decoded


def master(work, dry, voice):
    wet = room(dry, voice)
    target, ceiling = TARGET, .78
    for _ in range(6):
        data, decoded = encode(work, limit(wet, target, ceiling))
        error = TARGET - loudness(decoded)
        peak = true_peak(decoded)
        sample = 20 * log10(abs(decoded).max())
        if abs(error) <= .13 and sample >= -2.95 and peak <= -.85:
            if len(decoded) != len(dry):
                raise ValueError("Unexpected Core Audio sample count")
            return data, decoded
        if peak > -.85:
            ceiling *= 10 ** ((-1.6 - peak) / 20)
        elif sample < -2.95:
            # Restore crest factor on unusually even readings.
            wet *= 1 + .21 * (wet / abs(wet).max()) ** 4
        target += .55 * error
    raise ValueError(f"Check mix at {sample:.2f} dBFS, {peak:.2f} dBTP, error {error:.2f} LU")


def aperture(decoded):
    """Measure jaw opening on the final AAC timeline. Sibilants carry little vowel energy."""
    frames = np.pad(decoded, (0, -len(decoded) % FRAME)).reshape(-1, FRAME)
    rms = np.sqrt(np.mean(frames**2, axis=1))
    power = abs(np.fft.rfft(frames * np.hanning(FRAME))) ** 2
    hz = np.fft.rfftfreq(FRAME, 1 / RATE)
    normalized = power / np.maximum(power.sum(axis=1, keepdims=True), 1e-10)
    centroid = (normalized * hz).sum(axis=1)
    formants = normalized[:, (hz >= 240) & (hz <= 3200)].sum(axis=1)
    voiced = rms[rms > .009]
    if not voiced.size:
        raise ValueError("Silent dialogue")
    energy = np.clip((rms - .009) / np.percentile(voiced, 92), 0, 1) ** .64
    shape = (.75 + .35 * np.sqrt(formants)) * np.clip(1.25 - centroid / 6200, .30, 1)
    return np.clip(energy * shape, 0, 1)


def articulation(spans, opening):
    """Align the model's approximate phone clock to vowel peaks in the decoded speech."""
    centers = (np.arange(len(opening)) + .5) / FPS
    prior = np.zeros_like(centers)
    for symbol, start, end in spans:
        if symbol in "aeiouɑæɒɔəɛɜɚɪʊʌɐᵻː":
            weight = 1.
        elif symbol in "bmp":
            weight = -1.
        elif symbol in "fsʃθtz":
            weight = -.5
        else:
            continue
        prior[(centers >= start) & (centers < end)] = weight
    offsets = range(-6, 4)
    shifted = [np.interp(centers - k / FPS, centers, prior, left=0, right=0) for k in offsets]
    index = np.argmax([np.dot(p, opening - opening.mean()) for p in shifted])
    return shifted[index], offsets[index]


def visemes(decoded, spans, accent):
    level = aperture(decoded)
    phones, lag = articulation(spans, level)
    # Keep waveform authority over silence and over uncertain phone boundaries.
    jaw = level * (1 + .10 * phones)
    jaw[(phones == -1) & (level < .45)] *= .25
    jaw = np.convolve(jaw, [.11, .77, .12], mode="same")
    jaw[level == 0] = 0
    values = np.rint(np.clip(jaw, 0, 1) * 15).astype(int).tolist()
    center = round(accent * FPS) + lag
    vicinity = range(max(1, center - 5), min(len(values) - 1, center + 6))
    apex = max(vicinity, key=lambda i: values[i] - abs(i - center))
    return values, apex


def duration_ms(samples):
    # Round to the nearest millisecond in the same 30 Hz bin as the final sample.
    ms = round(samples * 1000 / RATE)
    return ms + ceil(samples / FRAME) - ceil(ms * FPS / 1000)


def cues(beat, apex):
    return dict(emotion=beat.emotion, gesture=beat.gesture, head_tilt_deg=beat.tilt,
                accent_frame=apex, voice_engine=ENGINE, license=LICENSE)


def recipe(npc, key, text, track, apex):
    # Bump the revision if DSP, pronunciation or articulation changes.
    spec = [2, DIGESTS, CAST[npc], key, direction(npc, key), text, RATE, FPS, TARGET,
            BITRATE, track, apex]
    return sha256(json.dumps(spec, separators=(",", ":")).encode()).hexdigest()


def validate(key, decoded, track, apex):
    n = len(decoded)
    if not 1.5 * RATE <= n <= 6 * RATE or len(track) != ceil(n / FRAME):
        raise ValueError(f"Duration or track length {key}, {n}")
    if any(type(q) != int or not 0 <= q <= 15 for q in track) or track[0] or track[-1]:
        raise ValueError(f"Invalid visemes {key}")
    if type(apex) != int or not 0 < apex < len(track) or not track[apex]:
        raise ValueError(f"Invalid gesture timing {key}")
    wet = aperture(decoded)
    if np.any(np.asarray(track)[wet == 0]) or max(track) < 10:
        raise ValueError(f"Invalid silence or range {key}")
    correlation = np.corrcoef(track, wet)[0, 1]
    if not np.isfinite(correlation) or correlation < .95:
        raise ValueError(f"Desynchronized waveform {key}")
    peak, true, level = 20 * log10(abs(decoded).max()), true_peak(decoded), loudness(decoded)
    if not -3 <= peak <= -.5 or true > -.5 or abs(level - TARGET) > .20:
        raise ValueError(f"{key} {peak:.2f} dBFS {true:.2f} dBTP {level:.2f} LUFS")
    return n / RATE, level, peak, true, correlation


def describe(entry, data, decoded, track, apex):
    npc, key, text = entry
    return dict(file=f"voices/{npc}_{key}.m4a", duration_ms=duration_ms(len(decoded)),
                fps=FPS, visemes=track, text=text, samples=len(decoded), rate=RATE, v=1,
                sha256=sha256(data).hexdigest(), recipe=recipe(npc, key, text, track, apex),
                acting_cues=cues(direction(npc, key), apex))


def perform(entry, folder):
    npc, key, text = entry
    voice = CAST[npc]
    return take(load_engine(folder), voice, direction(npc, key), text)


def render(entry, performance):
    npc, key, _ = entry
    voice = CAST[npc]
    dry, spans, accent = performance
    with TemporaryDirectory() as work:
        data, decoded = master(Path(work), dry, voice)
    track, apex = visemes(decoded, spans, accent)
    duration, level, peak, *_ = validate(key, decoded, track, apex)
    print(f"{npc}/{key} {len(data)} B {duration:.3f}s {level:.2f} LUFS {peak:.2f} dBFS", flush=True)
    return describe(entry, data, decoded, track, apex), data


def inspect(entry, line):
    """Check the container before decoding. afconvert itself can silently resample."""
    npc, key, _ = entry
    path = AUDIO / "voices" / f"{npc}_{key}.m4a"
    data = path.read_bytes()
    info = subprocess.check_output(["/usr/bin/afinfo", path], text=True)
    bitrate = re.search(r"bit rate:\s+(\d+) bits per second", info)
    if not re.search(r"Data format:\s+1 ch,\s+48000 Hz, aac\s", info):
        raise ValueError(f"Expected mono 48 kHz AAC-LC {path}")
    if not bitrate or not 64000 <= int(bitrate[1]) <= 80000:
        raise ValueError(f"Unexpected bitrate {path}")
    with TemporaryDirectory() as work:
        decoded = decode(path, Path(work))
    track = line["visemes"]
    apex = line["acting_cues"]["accent_frame"]
    if line != describe(entry, data, decoded, track, apex):
        raise ValueError(f"Manifest mismatch {path}")
    metrics = validate(key, decoded, track, apex)
    return metrics, int(bitrate[1]), len(data)


def check_size(sizes, meta):
    # Allow for 72 kb/s mono plus Core Audio headers and the expanded manifest.
    if max(sizes) > 64 * 1024 or sum(sizes) + len(meta) > 3 * 1024**2:
        raise ValueError("Voice pack too large")


def build(entries, retake, perform_line):
    frozen = json.loads(META.read_bytes()) if META.exists() else {}
    voices, changed, sizes = {}, {}, []
    for entry in entries:
        npc, key, _ = entry
        line = frozen.get(npc, {}).get("lines", {}).get(key, {})
        if npc != retake and "acting_cues" in line:
            try:
                _, _, size = inspect(entry, line)
            except (FileNotFoundError, KeyError, ValueError, subprocess.CalledProcessError) as exc:
                print(f"Retaking {npc}/{key} ({exc})", flush=True)
                line = {}
        if npc == retake or "acting_cues" not in line:
            line, data = render(entry, perform_line(entry))
            changed[line["file"]] = data
            size = len(data)
        sizes.append(size)
        voices.setdefault(npc, dict(default_greeting=key, lines={}))["lines"][key] = line
    voices["bridge_keeper"] = voices["bellkeeper"]
    meta = (json.dumps(voices, ensure_ascii=False, separators=(",", ":")) + "\n").encode()
    check_size(sizes, meta)
    (AUDIO / "voices").mkdir(exist_ok=True)
    for name, data in changed.items():
        (AUDIO / name).write_bytes(data)
    if not META.exists() or meta != META.read_bytes():
        META.write_bytes(meta)
    print(f"Rendered {len(changed)}, reused {len(sizes) - len(changed)} frozen takes")


def verify(entries):
    meta = META.read_bytes()
    voices = json.loads(meta)
    if set(voices) != set(CAST) | {"bridge_keeper"} or voices.pop("bridge_keeper") != voices["bellkeeper"]:
        raise ValueError("Unexpected cast or mismatched alias")
    paths, hashes, sizes, metrics, rates = set(), set(), [], [], []
    frames = 0
    for npc, speaker in voices.items():
        keys = [key for name, key, _ in entries if name == npc]
        if speaker["default_greeting"] != keys[0] or set(speaker["lines"]) != set(keys):
            raise ValueError(f"Missing or unexpected lines for {npc}")
    for entry in entries:
        npc, key, _ = entry
        line = voices[npc]["lines"][key]
        row, rate, size = inspect(entry, line)
        paths.add(AUDIO / line["file"])
        hashes.add(line["sha256"])
        sizes.append(size)
        metrics.append(row)
        rates.append(rate)
        frames += len(line["visemes"])
    actual = set((AUDIO / "voices").glob("*.m4a"))
    if len(paths) != 53 or len(hashes) != 53 or paths != actual:
        raise ValueError("Duplicate, missing or orphaned clips")
    check_size(sizes, meta)
    total = sum(sizes) + len(meta)
    print(f"{len(paths)} unique AAC-LC clips, mono 48000 Hz, {min(rates)}..{max(rates)} bit/s")
    print(f"{sum(sizes)} B audio, {total} B including JSON ({total / 1024**2:.4f} MiB)")
    durations, levels, peaks, true, correlations = np.transpose(metrics)
    print(f"{min(durations):.3f}..{max(durations):.3f}s, {sum(durations):.3f}s total")
    print(f"{min(levels):.3f}..{max(levels):.3f} LUFS, {min(peaks):.3f}..{max(peaks):.3f} dBFS, "
          f"{max(true):.3f} dBTP max")
    print(f"{frames} frames at {FPS} Hz, min correlation {min(correlations):.3f}, "
          f"{len(paths)} acting cues")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--verify", action="store_true")
    mode.add_argument("--retake", choices=CAST)
    parser.add_argument("--model-dir", type=Path, default=Path.home() / ".cache/solvane/kokoro")
    options = parser.parse_args()
    entries = script()
    if not options.verify:
        build(entries, options.retake, lambda entry: perform(entry, options.model_dir))
    verify(entries)
