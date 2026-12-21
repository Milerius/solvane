"""Wave 28 English audition pack. Local system voices need clearance before release.

Run on macOS from the project root with NumPy or Blender 5.3.1 installed:
  python3 -B tools/audio/build_npc_voices.py
Append --verify to audit the pack without synthesizing or changing any assets.
Some system voices vary even on one OS. Reuse matching frozen audio and dry tracks
by digest. Use --retake NPC_ID to audition a new reading. No network or FFmpeg.
"""
import argparse
from concurrent.futures import ThreadPoolExecutor
from hashlib import sha256
from importlib.util import find_spec
import json
from math import ceil, isqrt, log10
import os
from pathlib import Path
import re
import subprocess
import sys
from tempfile import TemporaryDirectory
import wave

if __name__ == "__main__" and find_spec("numpy") is None:
    python = Path("/Applications/Blender.app/Contents/Resources/5.3/python/bin/python3.13")
    if not python.is_file() or python.samefile(sys.executable):
        raise SystemExit("Install NumPy or Blender 5.3.1 for offline voice processing.")
    os.execv(python, [str(python), "-B", *sys.argv])

import numpy as np

ROOT = Path(__file__).resolve().parents[2]
AUDIO = ROOT / "assets/runtime/audio"
META = AUDIO / "voices_meta.json"
RATE, FPS, TARGET = 48000, 30, -16
FRAME = RATE // FPS
# Voice, words per minute, semitones, warmth Hz and dB, early returns (ms, gain).
CAST = {
    "elder_bellkeeper": ("Daniel", 142, -1, 210, 2, ((43, .085), (79, .045))),
    "bellkeeper": ("Rishi", 158, -.5, 250, 1, ((31, .055),)),
    "tide_cantor": ("Moira", 138, .5, 300, 1, ((55, .067), (98, .032))),
    "ferrymaster": ("Moira", 152, -.35, 260, 1, ((52, .035),)),
    "root_warden": ("Karen", 134, -1, 190, 2, ()),
    "grove_archivist": ("Karen", 147, .25, 230, 1, ((39, .027),)),
    "merchant": ("Aman", 166, 0, 230, 1, ()),
    "tailor": ("Tessa", 162, .5, 180, 1, ((28, .054),)),
    "crypt_keeper": ("Samantha", 146, -.5, 280, 1, ((42, .08), (84, .047))),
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


def take(work, text, voice, wpm, semitones):
    """Compensate pitch in the reading rate. Retake long sentences at a brisker pace."""
    reading, aiff = work / "reading.txt", work / "voice.aiff"
    reading.write_text(text.replace("skyfin", "sky fin").replace("windwood", "wind wood"))
    step = 2 ** (semitones / 12)
    tempo = round(wpm / step)
    for _ in range(5):
        subprocess.run(["/usr/bin/say", "-v", voice, "-r", str(tempo),
                        "-f", reading, "-o", aiff], check=True)
        raw = decode(aiff, work)
        aiff.unlink()
        voiced = np.flatnonzero(abs(raw) > .001)
        if not len(voiced):
            raise ValueError(f"Silent take from {voice}")
        start = max(0, voiced[0] - 384)
        stop = min(len(raw), voiced[-1] + 768)
        duration = (stop - start) / (step * RATE)
        if duration <= 5.57 and (duration >= 1.36 or tempo <= 112):
            break
        tempo = max(112, round(tempo * duration / (5.32 if duration > 5.57 else 1.5)))
    else:
        raise ValueError(f"Retake manually: {text}")
    mono = np.interp(np.arange(start, stop, step), np.arange(len(raw)), raw)
    fade = np.linspace(0, 1, 240)
    mono[:240] *= fade
    mono[-240:] *= fade[::-1]
    return np.pad(mono, (2400, max(7200, 74400 - len(mono)))), tempo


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


def mix(dry, taps, target, ceiling):
    wet = dry.copy()
    for ms, gain in taps:
        delay = ms * 48
        wet[delay:] += dry[:-delay] * gain
    gain = 10 ** ((target - loudness(wet)) / 20)
    # Continuous soft knee only on peaks. Reserve headroom for AAC overshoot.
    knee = .45 * ceiling / .66
    span = ceiling - knee
    for _ in range(3):
        x = wet * gain
        peaks = np.maximum(0, abs(x) - knee)
        limited = x + np.sign(x) * (span * np.tanh(peaks / span) - peaks)
        gain *= 10 ** ((target - loudness(limited)) / 20)
    return limited, dry * gain


def encode(work, x):
    path, clip = work / "mix.wav", work / "voice.m4a"
    with wave.open(str(path), "wb") as w:
        w.setparams((1, 2, RATE, 0, "NONE", "NONE"))
        w.writeframes(np.rint(x * 32767).astype("<i2").tobytes())
    convert(path, clip, "m4af", "aac", "-b", "28000", "-s", "0")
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


def envelope(pcm):
    """Wave 28 integer aperture v1, rounded to four bits after attack and release."""
    bins = np.pad(pcm.astype(np.int64), (0, -len(pcm) % FRAME)).reshape(-1, FRAME)
    levels = [isqrt(int(p)) for p in (bins*bins).sum(axis=1) // FRAME]
    voiced = sorted(r for r in levels if r > 260)
    if not voiced or levels[0] > 260 or levels[-1] > 260:
        raise ValueError("Bad speech or room tone")
    span = max(1200, voiced[ceil(.95 * len(voiced)) - 1]) - 260
    prev = quiet = 0
    values = []
    for r in levels:
        q = min(255, max(0, ((r - 260) * 255 + span // 2) // span))
        quiet = quiet + 1 if r <= 260 else 0
        prev = (3*q + prev + 2)//4 if q > prev else (q + 2*prev + 1)//3
        if quiet >= 2:
            prev = 0
        values.append((prev + 8)//17)
    return values


def validate(key, decoded, values):
    n = len(decoded)
    if not 1.5 * RATE <= n <= 6 * RATE or len(values) != ceil(n / FRAME):
        raise ValueError(f"Duration or track length {key}, {n}")
    if any(type(q) != int or not 0 <= q <= 15 for q in values) or values[0] or values[-1]:
        raise ValueError(f"Invalid visemes {key}")
    wet = envelope(np.rint(decoded * 32768))
    correlation = np.corrcoef(values, wet)[0, 1]
    if max(values) < 10 or not np.isfinite(correlation) or correlation < .95:
        raise ValueError(f"Desynchronized waveform {key}")
    if abs(np.argmax(np.array(values) > 0) - np.argmax(np.array(wet) > 0)) > 1:
        raise ValueError(f"Viseme onset mismatch {key}")
    if true_peak(decoded) > -2:
        raise ValueError(f"Insufficient AAC peak headroom {key}")
    level = loudness(decoded)
    if abs(level - TARGET) > .22:
        raise ValueError(f"Loudness {key} {level}")
    return level


def duration_ms(samples):
    # Round to the nearest millisecond in the same 30 Hz bin as the final sample.
    ms = round(samples * 1000 / RATE)
    return ms + ceil(samples / FRAME) - ceil(ms * FPS / 1000)


def recipe(npc, text):
    # Bump the revision if the DSP, pronunciation or track algorithm changes.
    raw = json.dumps([1, CAST[npc], text, RATE, FPS, TARGET], separators=(",", ":"))
    return sha256(raw.encode()).hexdigest()


def render(entry):
    npc, key, text = entry
    voice, speed, shift, hz, db, taps = CAST[npc]
    with TemporaryDirectory() as folder:
        work = Path(folder)
        raw, tempo = take(work, text, voice, speed, shift)
        dry = tone(raw, hz, db)
        target, ceiling = TARGET, .66
        for _ in range(6):
            mixed, reference = mix(dry, taps, target, ceiling)
            data, decoded = encode(work, mixed)
            error = TARGET - loudness(decoded)
            peak = true_peak(decoded)
            if abs(error) <= .12 and peak <= -2:
                break
            if peak > -2:
                ceiling *= 10 ** ((-2.65 - peak) / 20)
            target += error
    n = len(decoded)
    if abs(n - len(reference)) > FRAME:
        raise ValueError(f"Encoder delay {key}")
    aligned = np.pad(reference[:n], (0, max(0, n - len(reference))))
    # Compare sample onsets before the 4-bit rounding of quiet initial fricatives.
    if abs(np.argmax(abs(aligned) > .01) - np.argmax(abs(decoded) > .01)) > FRAME:
        raise ValueError(f"Speech onset mismatch {key}")
    pcm = np.rint(np.clip(aligned, -1, 1) * 32767).astype("<i2")
    track = envelope(pcm)
    if track != envelope(pcm.copy()):
        raise ValueError(f"Unstable aperture {key}")
    # Match the first faint consonant if AAC discarded it. Ignore later reflections.
    wet = envelope(np.rint(decoded * 32768))
    onset = int(np.argmax(np.array(wet) >= 3))
    track[:onset] = wet[:onset]
    level = validate(key, decoded, track)
    print(f"{voice:9} {tempo} {npc}/{key} {len(data)} B {n/RATE:.3f}s {level:.2f} LUFS", flush=True)
    line = dict(file=f"voices/{npc}_{key}.m4a", duration_ms=duration_ms(n), fps=FPS,
                visemes=track, text=text, samples=n, rate=RATE, v=1, sha256=sha256(data).hexdigest(),
                recipe=recipe(npc,text))
    return line, data


def build(entries, retake):
    frozen = json.loads(META.read_bytes()) if META.exists() else {}
    voices, files, changed = {}, {}, set()

    def resolve(entry):
        npc, key, text = entry
        line = frozen.get(npc, {}).get("lines", {}).get(key, {})
        name = f"voices/{npc}_{key}.m4a"
        path = AUDIO / name
        if (npc != retake and line.get("recipe") == recipe(npc, text)
                and line.get("file") == name and path.is_file()):
            data = path.read_bytes()
            if line["sha256"] == sha256(data).hexdigest():
                with TemporaryDirectory() as folder:
                    decoded = decode(path, Path(folder))
                try:
                    validate(key, decoded, line["visemes"])
                    return line, data
                except ValueError as exc:
                    print(f"Retaking {npc}/{key} ({exc})", flush=True)
        return render(entry)

    with ThreadPoolExecutor(max_workers=3) as pool:
        for (npc, key, _), (line, data) in zip(entries, pool.map(resolve, entries), strict=True):
            speaker = voices.setdefault(npc, dict(default_greeting=key, lines={}))
            speaker["lines"][key] = line
            files[line["file"]] = data
            if line is not frozen.get(npc, {}).get("lines", {}).get(key):
                changed.add(line["file"])
    voices["bridge_keeper"] = voices["bellkeeper"]
    meta = (json.dumps(voices, ensure_ascii=False, separators=(",", ":")) + "\n").encode()
    if sum(map(len, files.values())) + len(meta) > 1.2 * 1024**2 or max(map(len, files.values())) > 25600:
        raise ValueError("Voice pack too large")
    (AUDIO / "voices").mkdir(exist_ok=True)
    for name in sorted(changed):
        (AUDIO / name).write_bytes(files[name])
    if not META.exists() or meta != META.read_bytes():
        META.write_bytes(meta)
    print(f"Rendered {len(changed)}, reused {len(files) - len(changed)} frozen takes")


def verify(entries):
    voices = json.loads(META.read_bytes())
    if set(voices) != set(CAST) | {"bridge_keeper"} or voices.pop("bridge_keeper") != voices["bellkeeper"]:
        raise ValueError("Unexpected cast or mismatched alias")
    expected = {(npc, key): text for npc, key, text in entries}
    paths, levels, durations = set(), [], []
    frames = 0
    for npc, speaker in voices.items():
        if speaker["default_greeting"] not in speaker["lines"]:
            raise ValueError(npc)
        for key, line in speaker["lines"].items():
            path = AUDIO / line["file"]
            if path != AUDIO / "voices" / f"{npc}_{key}.m4a" or path in paths:
                raise ValueError(path)
            paths.add(path)
            with TemporaryDirectory() as folder:
                decoded = decode(path, Path(folder))
            n = len(decoded)
            text = expected.pop((npc, key))
            required = dict(text=text, duration_ms=duration_ms(n), rate=RATE, fps=FPS, samples=n, v=1,
                            sha256=sha256(path.read_bytes()).hexdigest(), recipe=recipe(npc, text))
            if any(line[k] != v for k, v in required.items()):
                raise ValueError(f"Manifest mismatch {key}")
            levels.append(validate(key, decoded, line["visemes"]))
            durations.append(n/RATE)
            frames += len(line["visemes"])
    if expected or paths != set((AUDIO / "voices").glob("*")):
        raise ValueError("Missing or orphaned clips")
    sizes = [p.stat().st_size for p in paths]
    total = sum(sizes) + META.stat().st_size
    if max(sizes) > 25600 or total > 1.2 * 1024**2:
        raise ValueError("Voice pack too large")
    print(f"{len(paths)} AAC clips {min(sizes)}..{max(sizes)} B, {sum(sizes)} B audio, {total} B including JSON")
    print(f"{min(durations):.3f}..{max(durations):.3f}s, {min(levels):.2f}..{max(levels):.2f} LUFS, {frames} frames")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--verify", action="store_true")
    mode.add_argument("--retake", choices=CAST)
    options = parser.parse_args()
    print(subprocess.check_output(["/usr/bin/sw_vers"], text=True), "NumPy", np.__version__)
    entries = script()
    if not options.verify:
        build(entries, options.retake)
    verify(entries)
