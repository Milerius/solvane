"""Render the original Solvane score and sound library.

Run from the repository root with NumPy and FFmpeg (libopus) on PATH:
    blender -b --python-exit-code 1 -P tools/audio/generate_solvane_audio.py
Render or verify just the regional score and monster banks:
    python3 -B tools/audio/generate_solvane_audio.py --v2
    python3 -B tools/audio/generate_solvane_audio.py --verify-v2
With Blender, append -- --v2 or -- --verify-v2 to the first command.
Reference render: Blender 5.3.1, NumPy 2.3.4, FFmpeg 8.1.1, libopus 1.6.1.
Set FFMPEG and FFPROBE to select another working installation.
Raw float samples travel by pipe only. No scene, sample pack or WAV is needed.
"""

import json
import os
from pathlib import Path
import subprocess
import sys
import zlib

import numpy as np

ROOT = Path(__file__).resolve().parents[2] / "assets/runtime/audio"
RATE = 48000
TAU = 2 * np.pi
OVERLAP = round(.72 * RATE)
BUDGET = 5 * 1024 * 1024 // 2
rng = np.random.default_rng(0)


def clock(seconds):
    return np.arange(round(seconds * RATE)) / RATE


def hz(note):
    return 440 * 2 ** ((note - 69) / 12)


def rise(x):
    return .5 - .5 * np.cos(np.pi * np.clip(x, 0, 1))


def gate(t, attack=.003, release=.025):
    return rise(t / attack) * rise((t[-1] - t) / release)


def rms(x):
    return np.sqrt(np.mean(x * x))


def noise(t, low, high, color=1):
    """Band-limited noise. Power declines by 3 dB/octave per color step."""
    n = 1 << (len(t) - 1).bit_length()
    f = np.fft.rfftfreq(n, 1 / RATE)
    shape = (1 + (f / low) ** 2) ** (-color / 4)
    shape *= (1 - np.exp(-(f / low) ** 2)) / (1 + (f / high) ** 4)
    signal = np.fft.irfft(np.fft.rfft(rng.standard_normal(n)) * shape)[:len(t)]
    return signal / rms(signal)


def body(wave, lute):
    """Broad soundboard and air modes, with a gentler treble on the lute."""
    n = 1 << (len(wave) + 1023).bit_length()
    f = np.fft.rfftfreq(n, 1 / RATE)
    profile = .52 + .54 / (1 + (f / 2800) ** 4)
    for center, width, gain in [(118, 32, .42), (245, 55, .7), (515, 93, .38), (1120, 260, .32)]:
        profile += gain / (1 + ((f - center * (1.18 if lute else 1)) / width) ** 2)
    return np.fft.irfft(np.fft.rfft(wave, n) * profile)[:len(wave)]


def pluck(note, seconds, lute=False):
    """Karplus-Strong. Compute delay-line trips in parallel in the Fourier basis."""
    t = clock(seconds)
    frequency = hz(note) * rng.uniform(.9991, 1.0009)
    length = round(RATE / frequency)
    phase = np.arange(length) / length
    pick = rng.uniform(.12, .23) if lute else rng.uniform(.18, .34)
    seed = np.minimum(phase / pick, (1 - phase) / (1 - pick)) - .5
    seed += rng.normal(0, .068 if lute else .044, length)
    excitation = np.fft.rfft(seed - seed.mean())
    # Symmetric [1, 2, 1]/4 feedback filter, lossier gut strings for the lute.
    bins = np.arange(len(excitation))
    loss = np.cos(np.pi * bins / length) ** (2.8 if lute else 2)
    loss *= np.exp(-1 / (frequency * (.39 if lute else .95)))
    trips = np.arange(int(seconds * frequency) + 2)[:, None]
    cycles = np.fft.irfft(excitation * loss ** trips, length, axis=1)
    # Fractional delay compensation keeps high arpeggios in tune.
    wave = np.interp(t * frequency * length, np.arange(cycles.size), cycles.ravel())
    wave = body(wave, lute) + .038 * noise(t, 900, 5500) * np.exp(-95 * t)
    return wave * gate(t, .0018, min(.12, seconds * .34))


def flute(note, seconds):
    t = clock(seconds)
    breath = noise(t, 510, 3250, 1.5)
    air = .84 + .12 * np.sin(np.pi * t / seconds) + .032 * noise(t, 3, 10)
    bend = .0032 * np.sin(TAU * rng.uniform(4.5, 5.2) * t) * rise(t / .25)
    bend -= .018 * np.exp(-48 * t) + .004 * rise((t / seconds - .82) / .18)
    p = TAU * hz(note) * np.cumsum(1 + bend + .0013 * breath) / RATE
    wood = np.sin(p) + .21 * np.sin(2 * p + .6) + .11 * air * np.sin(3 * p)
    wood += .034 * np.sin(4 * p + .2) + breath * (.046 + .12 * np.exp(-22 * t))
    return wood * air * gate(t, min(.076, seconds * .27), min(.14, seconds * .36))


def ensemble(note, seconds, horn=False):
    """Two independent bows or a pair of round, slightly offset horns."""
    t = clock(seconds)
    out = np.zeros_like(t)
    swell = .69 + .31 * np.sin(np.pi * t / seconds)
    for detune in (-.0022, .0026):
        rate = rng.uniform(4.1, 5.3)
        vibrato = np.sin(TAU * rate * t + rng.uniform(0, TAU)) * .0019
        pitch = 1 + detune + vibrato - (.013 if horn else .004) * np.exp(-27 * t)
        p = TAU * hz(note) * np.cumsum(pitch) / RATE
        for k in range(1, 11):
            weight = 1 / (1 + (k * hz(note) / (1700 if horn else 1270)) ** 3)
            amplitude = (.76 ** (k - 1) * swell if horn else k ** -1.26)
            out += weight * amplitude * np.sin(k * p + rng.uniform(0, .6 if horn else TAU))
    out += .023 * noise(t, 390, 2850)
    attack = .065 if horn else .44
    return .49 * out * swell * gate(t, min(attack, seconds * .33), min(.22 if horn else .6, seconds * .38))


def bell(note, seconds, anvil=False):
    t = clock(seconds)
    modes = (1, 1.48, 2.71, 3.91, 5.33, 6.26) if anvil else (.5, 1, 2.003, 2.4, 3.01, 4.12)
    levels = (.66, .32, .38, .32, .19, .21) if anvil else (.25, .75, .3, .11, .13, .073)
    decay = min(seconds, 1.1 if anvil else 3.3)
    out = np.zeros_like(t)
    for ratio, volume in zip(modes, levels):
        p = TAU * hz(note) * ratio * t
        out += volume * (np.sin(p) + .29 * np.sin(p * 1.003)) * np.exp(-(2 + ratio) * t / decay)
    out += (.52 if anvil else .072) * noise(t, 1200, 6800) * np.exp(-120 * t)
    return out * gate(t, .001 if anvil else .004, min(.23, seconds * .3))


def drum(high=False):
    t = clock(.36 if high else .57)
    base = 162 if high else 82
    p = TAU * (base * t + .96 * (1 - np.exp(-72 * t)))
    skin = np.sin(p) + .34 * np.sin(1.59 * p) + .16 * np.sin(2.14 * p)
    slap = noise(t, 420, 4700 if high else 2100) * np.exp(-67 * t)
    return (skin * np.exp((-17 if high else -10) * t) + .43 * slap) * gate(t, .0017)


class Mix:
    """Schedule mono voices into stereo with a real post-roll for the loop join."""

    def __init__(self, seconds, loop=True):
        self.frames = round(seconds * RATE)
        self.loop = loop
        self.data = np.zeros((self.frames + (OVERLAP if loop else 0), 2))

    def put(self, at, sound, volume, pan=0):
        index = round(at * RATE)
        stereo = sound[:, None] * (volume * np.sqrt([.5 - .5 * pan, .5 + .5 * pan]))
        for start in (index, index + self.frames) if self.loop else (index,):
            size = min(len(stereo), len(self.data) - start)
            if size > 0:
                self.data[start:start + size] += stereo[:size]
        # Continue long releases beyond the end of the overlap.
        if self.loop and index + len(sound) > self.frames:
            tail = stereo[self.frames - index:]
            self.data[:len(tail)] += tail

    def finish(self, room=.18):
        raw = self.data
        if self.loop:
            # Matching downbeats use complementary raised cosines. Diffuse beds
            # use an equal-power blend so independent winds keep their energy.
            a = rise(np.linspace(0, 1, OVERLAP))[:, None]
            b = 1 - a
            if room == 0:
                a, b = np.sqrt(a), np.sqrt(b)
            raw[:OVERLAP] = raw[:OVERLAP] * a + raw[-OVERLAP:] * b
            raw = raw[:self.frames]
        if room:
            reflect(raw, room, self.loop)
        return raw


def reflect(data, amount, loop):
    """Early reflections and a diffuse stereo tail. Wrap wet returns at the bar line."""
    t = clock(1.34)
    n = 1 << (len(data) + len(t) - 1).bit_length()
    mono = np.fft.rfft(data.mean(axis=1), n)
    for channel in data.T:
        impulse = noise(t, 145, 4300, .42) * np.exp(-5.3 * t) * rise((t - .029) / .037)
        impulse /= np.linalg.norm(impulse)
        for delay, level in [(.021, .44), (.038, .32), (.057, -.22), (.081, .18)]:
            impulse[round(RATE * (delay + rng.uniform(0, .009)))] += level
        wet = np.fft.irfft(mono * np.fft.rfft(impulse, n))
        channel += amount * wet[:len(channel)]
        if loop:
            channel[:len(t)] += amount * wet[len(channel):len(channel) + len(t)]


def melody(mix, beat, phrases, volume, horn=False):
    for start, note, beats in phrases:
        length = beat * beats
        voice = ensemble(note, length, True) if horn else flute(note, length)
        mix.put(.09 + beat * start, voice, volume * rng.uniform(.89, 1.04), .16 if horn else .24)


def strings(mix, start, duration, chord, volume):
    for i, note in enumerate(chord):
        mix.put(start + i * .027, ensemble(note, duration + .56), volume, (-.56, .42, -.24, .64)[i])


def dais():
    # "First light", D Lydian. A raised fourth hovers above the opening pedal.
    beat = 60 / 72
    mix = Mix(24 * beat)
    bars = [(38, 57, 62, 66, 76), (38, 56, 64, 71, 78), (42, 57, 61, 64, 73),
            (37, 57, 64, 69, 71), (35, 54, 62, 66, 73), (40, 56, 59, 66, 73),
            (38, 57, 61, 66, 76), (45, 59, 64, 66, 73)]
    for i, chord in enumerate(bars):
        start = i * 3 * beat
        strings(mix, start, beat * 3, (chord[0], chord[1], chord[2]), .122)
        pattern = (0, 1, 2, 4, 3) if i % 2 == 0 else (0, 2, 3, 4, 2)
        for j, index in enumerate(pattern):
            at = start + (.1, .58, 1.08, 1.59, 2.33)[j] * beat
            mix.put(at + rng.uniform(0, .016), pluck(chord[index], 2.65), .55 - .038 * j, -.4 + j * .12)
    melody(mix, beat, [
        (1.5, 69, .48), (2, 73, .94), (3, 76, 1.55), (4.58, 78, .4),
        (5, 80, .81), (6, 78, 1.95), (8, 76, .68), (9, 73, 1.75),
        (11.54, 69, .45), (12, 71, 1.45), (13.5, 74, .48), (14, 78, .92),
        (15, 76, 1.5), (16.5, 68, .47), (17, 71, .98), (18, 69, 2.35),
        (21.5, 66, .46), (22, 64, .89)], .254)
    mix.put(.1, bell(74, 4.9), .085, .54)
    mix.put(beat * 15, bell(71, 4), .061, -.64)
    return mix.finish(.245)


def explore():
    # "Banks of sun-dew", a lilting 6/8 with a rest before each answer.
    beat = 60 / 80
    mix = Mix(24 * beat)
    bars = [(38, 57, 62, 66, 69), (45, 57, 61, 64, 71), (35, 54, 59, 62, 69),
            (43, 55, 59, 62, 69), (42, 57, 61, 66, 73), (40, 55, 59, 64, 71),
            (43, 55, 59, 62, 71), (45, 57, 61, 64, 69)]
    for i, chord in enumerate(bars):
        start = i * 3 * beat + .04
        for pulse, interval in [(0, 0), (1.5, 7 if i != 7 else 0)]:
            mix.put(start + pulse * beat, pluck(chord[0] + interval, 1.18), .68)
        for j, index in enumerate((1, 3, 2, 4, 2, 3)):
            if j == 4 and i % 2:
                continue
            at = start + j * beat / 2 + rng.uniform(.005, .029)
            mix.put(at, pluck(chord[index], .87, True), (.57, .41, .32)[j % 3], -.32)
            if j == 3:
                mix.put(at + .017, pluck(chord[2], .56, True), .35, .39)
        if i in (2, 3, 5, 6):
            strings(mix, start, beat * 3, chord[1:3], .081)
    melody(mix, beat, [
        (.45, 66, .42), (1, 69, .41), (1.5, 74, .86), (2.5, 73, .43),
        (3, 71, .42), (3.5, 69, .4), (4, 64, 1.21),
        (6, 66, .91), (7, 62, .46), (7.5, 66, .43), (8, 69, .88),
        (9, 67, 1.25), (10.45, 71, .5), (11, 74, .93), (12, 73, .94),
        (13, 69, .48), (13.5, 76, .9), (15, 71, .86), (16, 67, .46),
        (16.5, 66, .5), (17, 64, .84), (18, 62, .87), (19, 67, .45),
        (19.5, 71, .92), (21, 69, 1.55)], .28)
    return mix.finish(.17)


def valdoria():
    # "Bridge lantern", a horn processional in G with a plagal answer.
    beat = 60 / 96
    mix = Mix(32 * beat)
    bars = [(31, 50, 55, 59), (38, 50, 57, 62), (40, 52, 55, 59), (36, 52, 55, 60),
            (33, 52, 57, 60), (35, 50, 55, 59), (36, 48, 55, 64), (38, 50, 57, 66)]
    for i, chord in enumerate(bars):
        start = beat * i * 4
        strings(mix, start, beat * 4, chord, .167)
        for j, index in enumerate((0, 1, 2, 3, 2, 1, 3)):
            note = chord[index] + (12 if j in (3, 4, 6) else 0)
            mix.put(start + beat * (j * .5 + .09), pluck(note, 2.08), .45, -.52 + .12 * j)
        if i % 2 == 0:
            mix.put(start + .07, bell(chord[2] + 12, 3.6), .082, -.62)
    melody(mix, beat, [
        (0, 55, 1.41), (1.5, 59, .47), (2, 62, 1.94), (4, 66, 2.4),
        (6.5, 64, .5), (7, 62, .86), (8, 59, 1.4), (9.5, 62, .5), (10, 67, 1.84),
        (12, 64, 2.65), (15, 60, .9), (16, 57, 1.95), (18, 60, .91),
        (19, 64, .94), (20, 62, 2.64), (23, 59, .92), (24, 60, 1.4),
        (25.5, 64, .47), (26, 67, 1.85), (28, 69, .84), (29, 66, .92), (30, 62, 1.5)], .34, True)
    melody(mix, beat, [(5, 74, 1.9), (7, 69, .78), (12.5, 72, .46), (13, 76, .85),
                       (14, 79, 1.63), (21.5, 74, .45), (22, 71, 1.85), (30, 69, 1.63)], .143)
    return mix.finish(.238)


def tactical():
    # "Hold the line", 112 BPM. A 3+3+2 ostinato against a straight pulse.
    beat = 60 / 112
    mix = Mix(32 * beat)
    bars = [(38, 45, 53, 62), (38, 45, 52, 60), (34, 41, 50, 57), (36, 43, 52, 55),
            (38, 45, 53, 57), (41, 48, 57, 60), (43, 50, 58, 62), (33, 40, 52, 61)]
    for i, chord in enumerate(bars):
        start = beat * i * 4 + .045
        for j, index in enumerate((0, 2, 1, 3, 2, 1, 3, 2)):
            at = start + j * beat / 2
            weight = .73 if j in (0, 3, 6) else .37
            mix.put(at, pluck(chord[index], .25, True), weight, -.26)
            if j in (0, 3, 6):
                mix.put(at + .009, pluck(chord[index] + 12, .34, True), .41, .37)
            if j in (0, 4) or (i % 2 and j == 7):
                mix.put(at, drum(), .47 if j == 0 else .31)
            elif j in (3, 6) or (i == 7 and j == 5):
                mix.put(at, drum(True), .21, .29)
        if i in (0, 2, 5, 7):
            mix.put(start + beat * 1.5, bell(chord[3] + 12, 1.47), .135, -.47)
        strings(mix, start, beat * 4, chord[:2], .105)
    return mix.finish(.128)


def victory():
    mix = Mix(3.5, False)
    for i, note in enumerate((50, 57, 62, 66, 69, 74, 78, 81)):
        mix.put(.012 + i * .105, pluck(note, 2.17), .56, -.6 + .14 * i)
    for start, note, length in [(.02, 57, .36), (.35, 62, .23), (.56, 66, .23), (.77, 69, 1.72)]:
        mix.put(start, ensemble(note, length, True), .47, .12)
    for i, note in enumerate((50, 62, 66)):
        mix.put(.78 + .034 * i, ensemble(note, 1.86), .24, -.35 + .35 * i)
    mix.put(.018, bell(74, 2.1), .26, -.28)
    mix.put(.81, bell(81, 2.67), .33, .45)
    return mix.finish(.24)


def droplet(pitch, length):
    t = clock(length)
    p = TAU * pitch * (t + .057 * t ** 2 / length)
    bubble = np.sin(p) + .21 * np.sin(2.07 * p) + .06 * noise(t, 780, 5600)
    return gate(t, .0013, .009) * np.exp(-5.4 * t / length) * bubble


def breeze(mix, t):
    for i, channel in enumerate(mix.data.T):
        gust = .66 + .21 * np.sin(1.37 * t + .5 * i) + .13 * np.sin(2.31 * t)
        channel += .61 * noise(t, 62, 740, 2) * gust
        channel += noise(t, 287, 4530, 1) * (.09 + .24 * gust ** 2)
        channel += .096 * noise(t, 402, 490, 2) * rise(gust)


def cascade(mix, t):
    current = noise(t, 61, 460, 2)
    for i, channel in enumerate(mix.data.T):
        channel += .36 * current + .49 * noise(t, 87, 1810, 1.65)
        foam = .34 + .06 * np.sin(t * 3.8 + i) + .034 * noise(t, 1, 6)
        channel += foam * noise(t, 540, 8920, 1)
        channel += .12 * noise(t, 1100, 6500, .34) * np.sin(1.17 * t + .4 * i) ** 2


def brook(mix, t):
    for i, channel in enumerate(mix.data.T):
        channel += .18 * noise(t, 122, 2400, 1.38)
        channel += (.14 + .027 * np.sin(4.1 * t + i)) * noise(t, 964, 8400, .86)
    for _ in range(1090):
        pitch = 10 ** rng.uniform(2.31, 3.43)
        at = rng.uniform(0, mix.frames / RATE)
        volume = rng.uniform(.047, .32) * (.86 + .22 * np.sin(at * 4.37))
        mix.put(at, droplet(pitch, rng.uniform(.022, .073)), volume, rng.uniform(-.9, .9))


def whistle(pitch, end, length):
    t = clock(length)
    hz_curve = pitch + (end - pitch) * rise(t / length)
    hz_curve += .07 * pitch * np.sin(np.pi * t / length) + 32 * np.sin(TAU * 26 * t)
    p = TAU * np.cumsum(hz_curve) / RATE
    throat = np.sin(p) + .13 * np.sin(2 * p) + .035 * np.sin(3 * p)
    return gate(t, .024, .061) * throat


def forest(mix, t):
    for i, channel in enumerate(mix.data.T):
        rustle = .047 + .026 * np.sin(2.03 * t + i) + .009 * noise(t, 4, 17)
        channel += .092 * noise(t, 95, 1200, 2) + rustle * noise(t, 720, 7360, 1)
    # A distant response from across the brook, then a short trill.
    for at, pan, pitch, volume in [(1.13, -.64, 1720, .36), (4.38, .73, 1340, .24),
                                    (8.34, -.52, 1810, .27)]:
        for index, (offset, start, end, length) in enumerate([
                (0, 1, 1.31, .213), (.285, 1.49, 1.33, .168), (.48, 1.31, 1, .26),
                (.9, 1.18, 1.09, .125), (1.03, 1.23, 1.07, .128)]):
            if pan > 0 and index > 2:
                break
            call = whistle(pitch * start, pitch * end, length)
            mix.put(at + offset, call, volume * (1 - index * .11), pan)
            mix.put(at + offset + .123, call, volume * .103, -pan * .58)


def hearth(mix, t, harbor=False):
    for i, channel in enumerate(mix.data.T):
        flutter = .88 + .13 * np.sin(2.3 * t + .3 * i) + .056 * noise(t, 4, 22)
        channel += flutter * (.22 * noise(t, 74, 1300, 2) + .067 * noise(t, 612, 4700, 1.3))
    for _ in range(64 if harbor else 144):
        length = rng.uniform(.011, .061)
        pop = clock(length)
        burst = noise(pop, rng.uniform(380, 1720), 6300) * np.exp(-6 * pop / length)
        mix.put(rng.uniform(0, mix.frames / RATE), burst * gate(pop, .0005, .003),
                rng.uniform(.09, .66 if harbor else .99), rng.uniform(-.82, .82))
    if not harbor:
        for start, note, volume in [(1.67, 74, .83), (2.83, 73.86, .64), (6.91, 74, .67)]:
            hit = bell(note, 1.57, True)
            mix.put(start, hit, volume, -.27)
            mix.put(start + .127, hit, .11, .38)


def harbor(mix, t):
    hearth(mix, t, True)
    for channel in mix.data.T:
        channel += (.12 + .08 * np.sin(1.82 * t)) * noise(t, 185, 2800, 1.32)
    for at, pitch, pan in [(1.41, 151, -.63), (4.7, 243, .41), (7.39, 114, -.23)]:
        u = clock(rng.uniform(.49, .92))
        pressure = np.sin(np.pi * u / u[-1])
        bending = pitch * (1 - .16 * pressure + .018 * noise(u, 5, 65))
        p = TAU * np.cumsum(bending) / RATE
        creak = .72 * np.sin(p) + .38 * np.sin(2.04 * p) + .16 * np.sin(5.3 * p)
        friction = (.22 + .78 * np.cos(.095 * p) ** 6) * (creak + .29 * noise(u, 360, 2500))
        mix.put(at, friction * pressure, 1.41, pan)
        strain = clock(.35)
        rope = noise(strain, 681, 2870) * (.22 + np.cos(TAU * 12 * strain) ** 8)
        mix.put(at + .22, rope * gate(strain, .09, .19), .35, -pan * .67)


def ambience(render, seconds):
    mix = Mix(seconds)
    render(mix, np.arange(len(mix.data)) / RATE)
    return mix.finish(0)


def tap(t, pitch, decay):
    p = TAU * pitch * t
    wood = np.sin(p) + .51 * np.sin(p * 1.67) + .28 * np.sin(p * 2.92)
    return gate(t, .0008, .009) * wood * np.exp(-decay * t)


def scatter(out, start, pulse, gain):
    i = round(start * RATE)
    n = min(len(out) - i, len(pulse))
    out[i:i + n] += gain * pulse[:n]


def footstep(surface, variant):
    """Heel strike, rolling weight and a scattering of grains at toe-off."""
    t = clock(rng.uniform(.273, .337) + (.11 if surface == "water" else 0))
    scale = (.94, 1.08, .88, 1.02)[variant]
    foot = np.zeros_like(t)
    for start, weight in [(0, 1), (rng.uniform(.066, .108), .59)]:
        weight *= rng.uniform(.87, 1.1)
        thump = tap(t, rng.uniform(79, 104), 32) + .68 * noise(t, 73, 323) * np.exp(-29 * t)
        if surface == "stone":
            thump += .94 * noise(t, 579, 5530, .61) * np.exp(-115 * t)
            thump += .28 * tap(t, 720 * scale, 87)
        elif surface == "wood":
            thump += .89 * tap(t, 174 * scale, 22) + .48 * tap(t, 361 * scale, 37)
            thump += .58 * noise(t, 412, 3100) * np.exp(-102 * t)
        elif surface == "grass":
            thump += .59 * noise(t, 470, 3430) * np.exp(-26 * t)
        else:
            thump += .82 * noise(t, 305, 5320) * np.exp(-19 * t)
        scatter(foot, start, thump * gate(t, .0009, .026), weight)
    if surface == "water":
        for _ in range(32):
            bubble = droplet(rng.uniform(466, 2610), rng.uniform(.03, .112))
            scatter(foot, rng.uniform(.017, .32), bubble, rng.uniform(.09, .45))
    else:
        grass = surface == "grass"
        for _ in range(42 if grass else 13):
            u = clock(rng.uniform(.007, .034))
            grain = noise(u, 1510, 7410, .78) * gate(u, .002, .005)
            scatter(foot, rng.uniform(.01, .22), grain, rng.uniform(.04, .21) * (1 if grass else .5))
    return foot


def parchment():
    t = clock(.38)
    sound = np.zeros_like(t)
    for start, width, gain in [(.044, .017, .64), (.157, .067, .41), (.245, .013, .5)]:
        sound += noise(t, 550, 6900, .67) * gain * np.exp(-((t - start) / width) ** 2)
    for _ in range(27):
        grain = clock(rng.uniform(.004, .022))
        scatter(sound, rng.uniform(.06, .264), noise(grain, 1830, 7560) * gate(grain, .001, .002), .24)
    return sound


def cue(name):
    if name == "ui_parchment":
        return parchment()
    if name == "ui_bell_confirm":
        return bell(78, .54) + .31 * bell(85, .54)
    if name == "ui_wood_deny":
        t = clock(.216)
        return tap(t, 247, 26) + .57 * tap(t, 171, 33) + .29 * noise(t, 459, 2820) * np.exp(-64 * t)
    if name == "spell_impact":
        t = clock(.57)
        return .72 * bell(78, .57, True) + drum() + .55 * tap(t, 134, 13)
    if name == "spell_cast":
        t = clock(.815)
        sound = (.43 * noise(t, 153, 2120) + .16 * noise(t, 808, 6200)) * np.sin(np.pi * t / t[-1]) ** 2
        for i, note in enumerate((62, 69, 76, 78, 85)):
            scatter(sound, .063 * i, bell(note, .49), .46 - i * .047)
        return sound
    if name == "quest_complete":
        sound = np.zeros_like(clock(.94))
        for index, note in enumerate((74, 78, 81)):
            scatter(sound, index * .127, bell(note, .94 - index * .127), .75)
        return sound
    raise ValueError(name)


def emitter(name, sound, x, z, gain=1):
    return dict(name=name, id="amb_" + sound, x=x, z=z, gain=gain)


# Metres in the client's Y-up system. Blender's horizontal y maps to -z.
# Sources follow build_dawnbreak_isle.py, dawnbreak_map and continent_map::AUDIO_ANCHORS.
ZONES = {
    "Dawnbreak": [
        emitter("Dais breeze", "high_wind", -18, 11),
        emitter("Western brook lip", "waterfall_roar", -26.9, -6),
        emitter("Southern cleft", "waterfall_roar", .4, .01, .82),
        emitter("Sun-Dew Brook", "brook_babble", -18, -6),
        emitter("Sun-Dew Meadow", "forest_birds", -20, -1.5),
        emitter("Tally Forge", "forge_embers", 18.75, -10.25),
        emitter("Cedar Jetty", "harbor_hearth", 17.75, 18.75),
    ],
    "Exterior": [
        emitter("Valdoria waterfall", "waterfall_roar", 1.48, -3.32, .78),
        emitter("Valdoria plaza", "high_wind", 0, 0, .64),
        emitter("Solmere surf", "waterfall_roar", 24, 6.73, .86),
        emitter("Aethelwood spring", "forest_birds", -.333, -22.825),
    ],
}

MUSIC = {
    "music_dawnbreak_dais": dais,
    "music_dawnbreak_explore": explore,
    "music_valdoria_theme": valdoria,
    "music_combat_tactical": tactical,
    "stinger_victory": victory,
}
BEDS = {
    "amb_high_wind": (breeze, 10, .33),
    "amb_waterfall_roar": (cascade, 9.5, .47),
    "amb_brook_babble": (brook, 10, .48),
    "amb_forest_birds": (forest, 11.5, .39),
    "amb_forge_embers": (hearth, 9, .51),
    "amb_harbor_hearth": (harbor, 10.5, .48),
}
CUES = {
    "ui_parchment": .43, "ui_bell_confirm": .46, "ui_wood_deny": .5,
    "spell_cast": .59, "spell_impact": .76, "quest_complete": .62,
}


def master(raw, category, loop):
    data = raw.reshape(len(raw), -1)
    data -= data.mean(axis=0)
    # A millisecond taper protects the cut from independent Opus edge prediction.
    # Room tails, rhythm and breeze are already crossfaded on the render timeline.
    if loop:
        # Noise beds need a shorter guard to avoid a dip in the continuous surf.
        n = 96 if category == "ambience" else 192
        edge = rise((np.arange(n) - n // 6) / (n - n // 6 - 1))
        gain = np.ones(len(data))
        gain[:n], gain[-n:] = edge, edge[::-1]
    else:
        gain = gate(np.arange(len(data)) / RATE, .001, .14 if category == "music" else .019)
    data *= gain[:, None]
    target = {"music": .142, "ambience": .12, "foley": .14}[category]
    data *= min(target / rms(data), 1.04 / np.max(np.abs(data)))
    return (.89 * np.tanh(data)).astype("<f4")


def encode(samples, kbps):
    # Bitexact mode fixes the Ogg serial number for repeatable builds.
    command = [os.environ.get("FFMPEG", "ffmpeg"), "-v", "error", "-f", "f32le",
               "-ar", str(RATE), "-ac", str(samples.shape[1]), "-i", "pipe:0",
               "-c:a", "libopus", "-application", "audio", "-b:a", f"{kbps}k",
               "-vbr", "constrained", "-bitexact", "-f", "ogg", "pipe:1"]
    return subprocess.check_output(command, input=samples.tobytes())


def probe(path, samples, loop):
    command = [os.environ.get("FFPROBE", "ffprobe"), "-v", "error", "-show_entries",
               "stream=codec_name,sample_rate,channels,duration", "-of", "json", str(path)]
    streams = json.loads(subprocess.check_output(command))["streams"]
    info, = streams
    if (info["codec_name"] != "opus" or int(info["sample_rate"]) != RATE
            or info["channels"] != samples.shape[1] or float(info["duration"]) <= 0):
        raise ValueError(f"{path}: {info}")
    decoded = subprocess.check_output([os.environ.get("FFMPEG", "ffmpeg"), "-v", "error",
                                       "-xerror", "-i", str(path), "-f", "f32le", "pipe:1"])
    audio = np.frombuffer(decoded, dtype="<f4").reshape(samples.shape)
    peak = np.max(np.abs(audio))
    jump = np.max(np.abs(audio[-1] - audio[0]))
    if not (.008 < rms(audio) < .3 and peak < 1 and (not loop or jump < .015)):
        raise ValueError(f"{path}: rms={rms(audio)} peak={peak} jump={jump}")
    print(f"{path.stem:28s} {len(audio)/RATE:7.3f}s {path.stat().st_size:7d} B "
          f"peak {peak:.3f} rms {rms(audio):.3f} join {jump:.5f}", flush=True)


def render(name, category, loop, gain, synth, *args):
    # Key each stochastic instrument separately by clip, independent of render order.
    global rng
    rng = np.random.default_rng(zlib.crc32(name.encode()))
    samples = master(synth(*args), category, loop)
    path = ROOT / (name + ".ogg")
    payload = encode(samples, {"music": 144, "ambience": 96, "foley": 72}[category])
    if not payload or (category == "foley" and len(payload) > 10240):
        raise ValueError(f"Unexpected size for {name}: {len(payload)}")
    path.write_bytes(payload)
    probe(path, samples, loop)
    return dict(id=name, file=path.name, category=category, loop=loop, gain=gain)


# Regional score. The four-note call (tonic, step, fifth, third) changes
# mode and instrument as the skiff travels. All times in the score are
# quarter notes, including the two groups of three eighths at Solmere.
def part(mix, beat, voice, notes, level, pan, echo=0):
    for start, pitch, length in notes:
        at = .028 + start * beat + rng.uniform(-.009, .009)
        gain = level * rng.uniform(.91, 1.06)
        sound = voice(pitch, length * beat)
        mix.put(at, sound, gain, pan)
        if echo:
            mix.put(at + echo * beat, sound, gain * .22, -pan * 1.6)
            mix.put(at + echo * beat * 2, sound, gain * .08, pan)


def reed(note, seconds):
    """Hollow stopped pipe, with a noisy tongue and slow pitch settling."""
    t = clock(seconds)
    air = noise(t, 480, 2350, 1.6)
    flutter = np.sin(TAU * rng.uniform(4.3, 5.2) * t) * rise(t / .34)
    wind = 1 + .003 * flutter - .024 * np.exp(-33 * t) + .0018 * noise(t, 2, 14)
    p = TAU * hz(note) * np.cumsum(wind) / RATE
    wood = np.sin(p) + .068 * np.sin(2 * p) + .23 * np.sin(3 * p + .4)
    wood += .064 * np.sin(5 * p) + (.062 + .13 * np.exp(-28 * t)) * air
    return wood * (1 + .044 * flutter) * gate(t, min(.095, seconds / 4), min(.16, seconds / 3))


def horn(note, seconds):
    return ensemble(note, seconds, True)


def bow(note, seconds):
    """Solo line with two octaves of upper partials and a rosin attack."""
    t = clock(seconds)
    vibrato = np.sin(TAU * rng.uniform(4.7, 5.5) * t + rng.uniform(0, TAU))
    drift = .0039 * vibrato * rise(t / .21) + .0012 * noise(t, 3, 12)
    p = TAU * hz(note) * np.cumsum(1 + drift - .012 * np.exp(-26 * t)) / RATE
    out = np.zeros_like(t)
    for k in range(1, 15):
        f = hz(note) * k
        body_gain = 1 + .44 / (1 + ((f - 485) / 170) ** 2)
        out += body_gain * np.sin(k * p + .18 * k) / (k ** 1.18 * (1 + (f / 2600) ** 3))
    out += (.039 + .064 * np.exp(-20 * t)) * noise(t, 490, 3400)
    return out * gate(t, min(.12, seconds * .26), min(.18, seconds * .31))


def mallet(note, seconds, glass=False):
    """Undercut rosewood bar or glass key, with a soft felt hammer."""
    t = clock(seconds)
    frequency = hz(note) * rng.uniform(.9994, 1.0006)
    ratios = (1, 2.003, 5.42, 8.76) if glass else (1, 3.98, 9.91, 13.1)
    out = .12 * noise(t, 630, 3500) * np.exp(-130 * t)
    for ratio, amp in zip(ratios, (1, .27, .14, .059)):
        p = TAU * ratio * frequency * t
        decay = (1.35 + ratio * .8) if glass else (3.4 + ratio * 1.5)
        out += amp * (np.sin(p) + .21 * np.sin(p * 1.002)) * np.exp(-t * decay)
    return out * gate(t, .0026, min(.13, seconds / 3))


def celesta(note, seconds):
    return mallet(note, seconds, True)


def bronze(pitch, seconds):
    """Split modes of a cast bell, with a low hum and a tierce."""
    t = clock(seconds)
    modes = (.5, 1, 1.19, 1.503, 2.004, 2.675, 3.017, 4.12, 5.44, 6.72)
    out = .18 * noise(t, 225, 3250) * np.exp(-47 * t)
    for k, (ratio, amp) in enumerate(zip(modes, (.57, 1, .26, .21, .58, .12, .17, .11, .13, .06))):
        p = TAU * pitch * ratio * t
        decay = (1.9 + .66 * ratio ** 1.39) / seconds
        split = 1 + (.004 if k % 2 else -.0028)
        out += amp * (np.sin(p) + .37 * np.sin(p * split)) * np.exp(-decay * t)
    return out * gate(t, .004, min(.37, seconds * .3))


def brush(seconds, low, high, attack, release, texture=1):
    t = clock(seconds)
    return noise(t, low, high, texture) * gate(t, attack, release)


def chimes(mix, at, pitches, level):
    mix.put(at, brush(.73, 1650, 7800, .34, .39), level * .19, -.46)
    for j, pitch in enumerate(pitches):
        sound = celesta(pitch, rng.uniform(1.37, 2.55))
        mix.put(at + .082 * j + rng.uniform(.01, .06), sound, level / (1 + .21 * j), -.54 + j * .23)


def chamber(mix, amount, decay):
    """Circular convolution keeps the long, darker part of a hall across the join."""
    audio = mix.finish(.15)
    mono = np.fft.rfft(audio.mean(axis=1))
    t = clock(decay)
    for channel in audio.T:
        ir = noise(t, 185, 3450, .76) * np.exp(-6.9 * t / decay) * gate(t, .099, .17)
        ir /= np.linalg.norm(ir)
        channel += amount * np.fft.irfft(mono * np.fft.rfft(ir, mix.frames), mix.frames)
    return audio


def sanctuary(beat, mix):
    # Gmaj9, A/G, Bm7, D/F#, Em9, Aadd9, G/B, D6, G, A/G, D, G6/9.
    bars = [
        (43, 55, 62, 71, 78), (43, 57, 64, 73, 76), (35, 54, 62, 69, 74),
        (42, 57, 62, 69, 76), (40, 55, 62, 71, 78), (45, 57, 61, 71, 76),
        (47, 55, 62, 67, 74), (38, 57, 66, 71, 74), (43, 55, 62, 71, 79),
        (43, 57, 64, 73, 76), (42, 57, 62, 69, 74), (43, 55, 64, 69, 74),
    ]
    shapes = [(0, 1, 2, 3, 4, 2), (0, 2, 1, 4, 3, 2), (0, 2, 3, 4, 2, 3)]
    for i, chord in enumerate(bars):
        start = i * 3 * beat + .034
        strings(mix, start, 3 * beat, chord[:2], .092)
        for j, degree in enumerate(shapes[i % 3]):
            if j == 5 and i in (3, 7, 11):
                continue
            at = start + j * beat * .5 + rng.uniform(.001, .021)
            mix.put(at, pluck(chord[degree], 2.39), (.79, .53, .42, .58, .41, .32)[j],
                    -.43 + degree * .16)
        if i % 2 == 0:
            mix.put(start + 1.51 * beat, brush(.31, 980, 5300, .089, .22), .034, .58)
    part(mix, beat, flute, [
        (.45, 67, .5), (1, 69, .44), (1.5, 74, .94), (2.5, 71, .52),
        (3, 73, 1.45), (4.5, 76, .52), (5, 73, .8), (6, 71, 1.85),
        (8, 69, .46), (8.5, 66, .56), (9, 69, 1.81),
        (12, 71, 1.4), (13.5, 74, .5), (14, 78, .97), (15, 76, 1.34),
        (16.5, 73, .42), (17, 74, .48), (17.5, 76, .44), (18, 79, 1.42),
        (19.5, 78, .47), (20, 74, 1.05), (21, 71, .91), (22, 69, 1.27),
        (24.5, 67, .42), (25, 69, .41), (25.5, 74, .94), (26.5, 71, .54),
        (27, 73, 1.37), (28.5, 71, .46), (29, 69, .94), (30, 66, .94),
        (31, 69, .87), (32, 74, 1.06), (33, 67, 2.33),
    ], .248, .23)
    part(mix, beat, reed, [(7, 62, 1.4), (9, 57, 1.3), (10.5, 62, 1), (11.5, 66, .5),
                           (12, 64, 2), (21, 62, .83), (22, 66, .88), (23, 64, .72),
                           (24, 62, 1.4), (31, 62, 1.8), (33, 59, 2.35)], .107, -.43)
    for at, keys in [(2.64, (81, 85, 88, 93)), (11.4, (83, 86, 90)), (23.3, (93, 90, 86, 83, 81))]:
        chimes(mix, at * beat, keys, .065)
    return chamber(mix, .144, 2.42)


def tambourine():
    t = clock(.24)
    jingles = noise(t, 3200, 9200, .26) * (.54 + .46 * np.sin(TAU * 43 * t) ** 2)
    for freq in (2930, 3850, 5600, 6790):
        jingles += .18 * np.sin(TAU * freq * rng.uniform(.96, 1.04) * t)
    return jingles * np.exp(-19 * t) * gate(t, .006, .033) + .41 * tap(t, 238, 29)


def market(beat, mix):
    bars = [
        (38, 50, 57, 62, 66), (45, 52, 57, 61, 64), (35, 54, 59, 62, 66),
        (43, 50, 55, 59, 62), (42, 50, 57, 62, 66), (40, 52, 55, 59, 64),
        (43, 50, 55, 59, 62), (45, 52, 57, 61, 64), (38, 50, 57, 62, 66),
        (47, 55, 59, 62, 67), (45, 52, 57, 61, 64), (38, 50, 57, 62, 66),
    ]
    for i, chord in enumerate(bars):
        start = i * 4 * beat + .034
        strings(mix, start, 4 * beat, chord[1:4], .091)
        for pulse, note in [(0, chord[0]), (2, chord[2] - 12)]:
            mix.put(start + beat * pulse, pluck(note, 1.36), .88, -.08)
            mix.put(start + beat * pulse, drum(), .214 if pulse == 0 else .138)
        # Downstroke catches the wound strings, upstroke brushes just the top pair.
        for pulse, level in [(0, .33), (1, .48), (1.54, .24), (2.54, .31), (3, .46), (3.53, .24)]:
            if i % 4 == 3 and pulse > 3:
                continue
            up = pulse % 1 != 0
            notes = chord[:2:-1] if up else chord[1:]
            for j, note in enumerate(notes):
                at = start + beat * pulse + .014 * j + rng.uniform(0, .006)
                mix.put(at, pluck(note, .42 if up else .86, True), level, -.47)
        for j in range(8):
            if j in (2, 6) or i in (3, 7, 10) and j % 2:
                mix.put(start + (j * .5 + .023) * beat, tambourine(), .115 if j % 2 == 0 else .056, .45)
        for j, degree in enumerate((2, 3, 4, 3) if i % 2 else (4, 2, 3, 4)):
            if j != 2 or i % 4 in (1, 3):
                mix.put(start + (.54 + j) * beat, pluck(chord[degree] + 12, .73, True), .41, .54)
    part(mix, beat, horn, [
        (0, 62, .9), (1, 64, .43), (1.5, 69, 1.36), (3, 66, .88), (4, 64, 2.46),
        (7, 61, .83), (8, 59, 1.46), (9.5, 62, .48), (10, 66, 1.81), (12, 67, 2.35),
        (15.5, 57, .41), (16, 62, 1.34), (17.5, 66, .43), (18, 69, 1.6),
        (20, 71, .91), (21, 67, .9), (22, 64, 1.6), (24, 62, 1.41), (25.5, 59, .49),
        (26, 55, .91), (27, 59, .85), (28, 57, 2.8), (31, 61, .84),
        (32, 62, .91), (33, 64, .45), (33.5, 69, 1.29), (35, 66, .92),
        (36, 67, 1.4), (37.5, 71, .46), (38, 74, 1.71), (40, 73, 1.42),
        (41.5, 69, .42), (42, 64, 1.76), (44, 66, .89), (45, 62, 1.71),
    ], .318, .09)
    part(mix, beat, flute, [
        (5, 69, .96), (6, 73, .55), (6.56, 76, .37), (7, 73, .92), (8, 71, 1.2),
        (13, 74, .95), (14, 71, .47), (14.5, 69, .4), (15, 67, .78), (16, 66, .89),
        (21, 71, 1.32), (22.5, 74, .42), (23, 76, .92), (24, 79, 1.46),
        (29, 76, .9), (30, 73, .88), (31, 69, .93), (32, 74, 1.72),
        (39, 79, .95), (40, 76, 1.82), (42, 73, 1.67), (44, 74, 2.1), (47, 69, .76),
    ], .155, -.26)
    return mix.finish(.207)


def saltwater(beat, mix):
    # A Dorian. The sixth appears first in the subsiding half of the ostinato.
    bars = [
        (33, 52, 57, 60, 67), (38, 50, 57, 62, 66), (43, 50, 55, 59, 64),
        (33, 52, 57, 60, 64), (42, 52, 57, 60, 64), (38, 54, 57, 62, 69),
        (40, 52, 55, 59, 62), (43, 50, 57, 59, 67), (33, 52, 57, 60, 67),
        (38, 50, 57, 62, 66), (40, 52, 55, 59, 64), (33, 52, 57, 60, 64),
    ]
    for i, chord in enumerate(bars):
        start = i * 3 * beat + .034
        # The F# under the fifth bar is the passing bass of a D9 inversion.
        for j, note in enumerate((chord[0], chord[1], chord[3], chord[4])):
            t = clock(3 * beat + .84)
            tide = .72 + .28 * np.cos(TAU * (t / (3 * beat) - .46 - .09 * j))
            mix.put(start + j * .058, ensemble(note, len(t) / RATE) * tide,
                    .225 if j == 0 else .109, (0, -.54, .31, .62)[j])
        pattern = (1, 2, 4, 3, 2, 4) if i % 2 == 0 else (1, 3, 4, 2, 4, 3)
        for j, degree in enumerate(pattern):
            if i % 4 == 3 and j >= 4:
                continue
            at = start + j * .5 * beat + rng.uniform(.002, .018)
            mix.put(at, mallet(chord[degree], .94), (.32, .168, .18)[j % 3], -.32)
            if j in (1, 4) or i in (5, 6, 9) and j == 3:
                mix.put(at + .019, celesta(chord[degree] + 12, 1.67), .103, .49)
        wash = brush(2.32, 235, 3800, 1.04, 1.26, 1.5)
        mix.put(start, wash, .037, .51 if i % 2 else -.51)
        mix.put(start + beat * 1.5, drum(), .112)
    part(mix, beat, flute, [
        (0, 69, .88), (1, 71, .47), (1.5, 76, .9), (2.5, 72, .46),
        (3, 74, 1.49), (4.5, 78, 1.22), (6, 76, 1.38), (7.5, 71, 1.3),
        (9, 69, 1.93), (14.5, 69, .43), (15, 74, 1.45), (16.5, 81, .93),
        (17.5, 78, .46), (18, 79, 1.9), (20, 76, .88), (21, 74, 1.4),
        (22.5, 71, .91), (23.5, 67, .42), (24, 69, 2.48),
        (27.5, 69, .44), (28, 71, .44), (28.5, 78, 1.39), (30, 76, 1.3),
        (31.5, 74, .94), (32.5, 71, .43), (33, 69, 1.85),
    ], .19, -.12, .75)
    part(mix, beat, bow, [(6, 55, 2.2), (9, 57, 1.21), (10.5, 60, 1.48),
                          (12, 64, 1.39), (13.5, 60, 1.32), (15, 57, 2.24),
                          (24, 60, 1.42), (25.5, 64, 1.31), (27, 62, 2.34),
                          (30, 59, 1.48), (31.5, 55, 1.38), (33, 57, 2.7)], .093, .36)
    for at, pitch, pan in [(.06, 57, -.52), (11.8, 64, .58), (23.9, 57, -.63), (32.9, 64, .48)]:
        mix.put(at * beat, bronze(hz(pitch), 4.65), .071, pan)
    return chamber(mix, .208, 3.2)


def canopy(beat, mix):
    # E pedal, close F against the open fifth. F# only in the Aeolian reply.
    chords = [(40, 47, 55), (40, 48, 53), (36, 43, 52), (40, 47, 55),
              (33, 45, 52), (38, 45, 54), (40, 48, 53), (40, 47, 52)]
    for i, chord in enumerate(chords):
        start = i * 4 * beat + .026
        strings(mix, start, 4 * beat, chord, .128)
        mix.put(start, bow(chord[0], beat * 4.25), .127, -.1)
        if i % 2 == 0:
            mix.put(start, ensemble(28, beat * 8 + .46), .094, .05)
        # Leaf rattles come in pairs on different sides of the trail.
        for j, pulse in enumerate((.47, 1.79, 2.54, 3.72)):
            at = start + beat * pulse
            pan = (-1) ** (i + j) * .63
            mix.put(at, brush(.35, 560, 4600, .13, .22, 1.45), .048 if j % 2 else .029, pan)
            for _ in range(13):
                grit = brush(rng.uniform(.016, .07), 1630, 6700, .008, .016)
                mix.put(at + rng.uniform(0, .25), grit, rng.uniform(.009, .026), pan)
        for j, pulse in enumerate((0, 1.5, 2.83) if i % 2 else (0, 2.5)):
            mix.put(start + beat * pulse, mallet(chord[j], .73), .245 - .053 * j, .3)
            mix.put(start + beat * pulse + .008, tap(clock(.264), hz(chord[j]) * 2.01, 24), .114, -.43)
    part(mix, beat, reed, [
        (.5, 64, .89), (1.5, 65, .41), (2, 71, 1.39), (3.5, 67, .49),
        (4, 65, 1.85), (6, 64, .92), (7, 60, .74), (8, 59, 1.46),
        (9.5, 60, .43), (10, 64, 1.8), (12, 59, 2.26),
        (16.5, 64, .84), (17.5, 69, .92), (18.5, 72, 1.47),
        (20, 74, 1.43), (21.5, 69, .44), (22, 66, 1.64),
        (24, 65, .96), (25, 64, .91), (26, 60, 1.34), (27.5, 59, .54), (28, 64, 2.42),
    ], .247, .18, .77)
    part(mix, beat, flute, [(5.5, 72, .46), (6, 69, 1.3), (7.5, 65, .46), (8, 64, 1.36),
                            (13.5, 71, .4), (14, 76, .71), (14.8, 79, .37), (15.25, 76, .7),
                            (21, 74, .9), (22, 78, .49), (22.5, 76, .42), (23, 74, .93),
                            (28, 71, .45), (28.5, 67, 1.17), (30, 64, 1.46)], .101, -.43, .56)
    return chamber(mix, .235, 3.35)


def undercroft(beat, mix):
    # A distant bow sustains the room while the harp leaves whole beats open.
    for i, root in enumerate((38, 34, 41, 36, 38, 31, 34, 33)):
        at = i * 4 * beat + .05
        strings(mix, at, 4 * beat, (root, root + 7), .113)
        if i in (0, 3, 4, 7):
            mix.put(at, bronze(hz(root + 12), 4.58), .142, -.39)
        for pulse in ((0, 2.56) if i % 2 == 0 else (1.47,)):
            stone = tap(clock(.47), hz(root + 19), 13) + .22 * brush(.47, 138, 620, .004, .46)
            mix.put(at + beat * pulse, stone, .14, .42)
            mix.put(at + beat * (pulse + .39), stone, .045, -.56)
    part(mix, beat, pluck, [
        (0, 50, 3.3), (.53, 57, 2.76), (1.5, 62, 1.9), (2, 64, 1.87),
        (3, 69, 1.86), (4, 65, 2.68), (5.5, 58, 2.51), (7, 53, 2.25),
        (8, 53, 3), (8.5, 60, 2.85), (11, 64, 2), (12.52, 55, 2.66),
        (13.5, 60, 2.41), (16, 50, 3), (16.5, 57, 2.65), (17, 62, 2.32),
        (19, 69, 2.25), (20, 67, 2.53), (21.5, 62, 2.46), (23, 58, 2.37),
        (24, 46, 2.9), (24.5, 53, 2.3), (26, 65, 2.3), (28, 52, 2.5),
        (28.52, 57, 2.61), (30, 64, 1.8),
    ], .465, .32, .75)
    part(mix, beat, reed, [(5, 53, 2.4), (8, 57, 2.92), (12, 55, 1.42), (13.5, 52, 1.89),
                           (16, 50, 2.12), (18.5, 52, 1.23), (20, 58, 2.71),
                           (24, 57, 1.25), (25.5, 53, 1.57), (28, 52, 2.61)], .106, -.19)
    for at, pitch in [(2.88, 69), (10.63, 72), (18.95, 69), (27, 65)]:
        mix.put(at * beat, bell(pitch, 4.62), .071, .59)
    return chamber(mix, .373, 4.8)


def timpani(note, seconds):
    t = clock(seconds)
    p = TAU * hz(note) * (t + .0044 * (1 - np.exp(-48 * t)))
    head = np.zeros_like(t)
    for ratio, amp in [(1, 1), (1.51, .52), (1.99, .32), (2.43, .22), (2.92, .17)]:
        head += amp * np.sin(ratio * p) * np.exp(-t * (2.7 + 1.56 * ratio))
    head += .48 * noise(t, 96, 2380) * np.exp(-33 * t)
    return head * gate(t, .0034, .14)


def belfry_rhythm(mix, beat, i, chord):
    start = beat * 4 * i + .024
    phase = 1 if i < 4 else 2 if i < 8 else 3
    root, fifth, third, top = chord
    strings(mix, start, beat * 4, (root, third, top), .083 if phase < 3 else .132)
    if i in (0, 2, 4, 7, 8, 10, 12, 14):
        mix.put(start, bronze(hz(root + 12), 3.74), .287, .23 if i % 4 else -.23)
    # A dotted brass figure against eighth-note spiccato.
    for j, note in enumerate((root, fifth, third, root, fifth, third, fifth, top)):
        at = start + j * beat / 2
        accent = j in (0, 3, 6)
        mix.put(at, bow(note + 12, .213), .176 if accent else .113, -.48)
        if accent or phase == 3 and j == 4:
            mix.put(at, horn(note + (12 if j in (0, 3) else 0), .39 if accent else .19), .288, .26)
            mix.put(at + .012, horn(root, .31), .221, -.21)
        if j in (0, 4) or (phase >= 2 and j in (3, 7)) or (i in (3, 7, 15) and j > 4):
            mix.put(at, timpani(root if j in (0, 4) else fifth, .89),
                    .45 if j == 0 else .29 if j == 4 else .18, -.07)
        if phase == 3 and j in (2, 6):
            mix.put(at, drum(True), .195, .23)
            mix.put(at + .011, brush(.15, 750, 5200, .006, .144), .093, .25)
    if i in (3, 7, 11, 15):
        for j in range(8):
            mix.put(start + (2 + j * .25) * beat, timpani(fifth, .49), .05 + .019 * j, .14)
        mix.put(start + beat * 2.3, brush(1.43, 2100, 8100, beat * 1.7, .63), .119, -.5)


def bell_archon(beat, mix):
    # Three phases in one loop. Low brass, upper strings, then both in opposition.
    dm, bb, c = (38, 45, 53, 57), (34, 41, 50, 53), (36, 43, 52, 55)
    a, f, gm = (33, 40, 49, 52), (41, 48, 57, 60), (31, 38, 46, 50)
    for i, chord in enumerate([dm, bb, c, a, dm, f, gm, a, dm, bb, f, c, gm, bb, a, a]):
        belfry_rhythm(mix, beat, i, chord)
    part(mix, beat, horn, [
        (0, 50, 1.42), (1.5, 52, .47), (2, 57, 1.41), (3.5, 53, .49),
        (4, 58, 2.82), (7, 57, .88), (8, 55, 1.44), (9.5, 52, .47),
        (10, 60, 1.96), (12, 61, 2.36), (14.5, 57, 1.36),
        (18, 57, 1.33), (19.5, 62, .43), (20, 65, 2.61), (24, 58, 1.32),
        (25.5, 62, .46), (26, 67, 1.82), (28, 64, 1.34), (29.5, 61, .46), (30, 57, 1.87),
        (32, 62, 1.45), (33.5, 64, .48), (34, 69, 1.4), (35.5, 65, .49),
        (36, 62, 2.94), (40, 60, 1.42), (41.5, 57, .47), (42, 65, 1.88),
        (44, 64, 2.41), (47, 60, .85), (48, 58, 1.45), (49.5, 62, .47), (50, 67, 1.89),
        (52, 65, 1.42), (53.5, 62, .44), (54, 58, 1.77), (56, 57, 2.35),
        (58.5, 61, 1.42), (60, 64, 1.44), (61.5, 61, .45), (62, 57, 1.53),
    ], .392, .115)
    soaring = [
        (14, 64, .94), (15, 69, .93), (16, 74, 2.83), (19, 76, .9), (20, 77, 1.47),
        (21.5, 76, .51), (22, 72, 1.76), (24, 70, 1.43), (25.5, 74, .44),
        (26, 79, 1.98), (28, 76, 2.76), (31, 73, .95),
        (32, 74, 1.39), (33.5, 76, .47), (34, 81, 1.48), (35.5, 77, .52),
        (36, 82, 2.32), (38.5, 81, .48), (39, 77, .92), (40, 81, 1.46),
        (41.5, 79, .46), (42, 77, 1.05), (43, 72, .98), (44, 76, 2.34),
        (46.5, 74, .5), (47, 72, .9), (48, 74, 2.44), (50.5, 79, .53),
        (51, 81, 1), (52, 82, 1.91), (54, 81, .96), (55, 77, 1),
        (56, 76, 2.86), (59, 73, 1), (60, 69, 1.42), (61.5, 73, .45), (62, 76, 1.77),
    ]
    part(mix, beat, bow, soaring, .259, -.34)
    part(mix, beat, ensemble, soaring, .209, .46)
    return chamber(mix, .176, 3.11)


# Monster foley is mono so a cue takes on its emitter's position in the game.
def glide(seconds, pitches, attack=.005, release=.061):
    t = clock(seconds)
    frequency = np.interp(t / seconds, np.linspace(0, 1, len(pitches)), pitches)
    p = TAU * np.cumsum(frequency) / RATE
    return (np.sin(p) + .21 * np.sin(2.01 * p)) * gate(t, attack, release)


def impact(seconds, pitch, high):
    t = clock(seconds)
    skin = glide(seconds, [pitch * 1.68, pitch, pitch * .86, pitch * .76], .001, seconds * .4)
    head = noise(t, pitch * 1.4, high, 1.3) * np.exp(-13 * t / seconds)
    return (skin * np.exp(-3.64 * t / seconds) + .69 * head) * gate(t, .0014, .024)


def shards(out, at, span, count, gain, rising=False):
    for _ in range(count):
        u = rng.uniform()
        pitch = rng.uniform(730, 3170) * (.66 + .48 * u if rising else 1)
        t = clock(rng.uniform(.048, .248))
        p = TAU * pitch * t
        glass = np.sin(p) + .39 * np.sin(1.47 * p) + .24 * np.sin(2.51 * p)
        glass += .31 * noise(t, 2190, 8230) * np.exp(-116 * t)
        level = gain * rng.uniform(.27, 1) * (.25 + u if rising else 1 - .66 * u)
        scatter(out, at + span * u, glass * np.exp(-4.2 * t / t[-1]) * gate(t, .001, .017), level)


def hollow_echo(event, t):
    out = np.zeros_like(t)
    if event == "attack":
        scatter(out, 0, brush(.394, 210, 3510, .146, .248), .38)
        scatter(out, 0, glide(.3, [300, 366, 624, 1175], .127, .155), .32)
        for i, note in enumerate((74, 81, 86)):
            scatter(out, .067 + .047 * i, celesta(note, .49), .65 - .1 * i)
        scatter(out, .155, impact(.235, 190, 4240), .54)
    elif event == "hit":
        scatter(out, 0, bell(78, .43, True), .71)
        scatter(out, .008, impact(.21, 278, 4110), .73)
        scatter(out, .042, bell(85.7, .36), .46)
        shards(out, .023, .238, 18, .41)
    else:
        scatter(out, 0, brush(.914, 450, 4130, .17, .738, 1.8), .147)
        for i, ratio in enumerate((1, 1.5, 2.003, 2.992)):
            voice = glide(.91, np.array([590, 586, 546, 442, 292]) * ratio, .051, .708)
            scatter(out, i * .023, voice, .54 / ratio)
        for i, note in enumerate((86, 81, 74, 69)):
            scatter(out, i * .123, celesta(note, .58), .29 - .04 * i)
    return out


def splinters(out, at, span, count):
    for _ in range(count):
        u = rng.uniform()
        pitch = rng.uniform(361, 1770) * (1 - .51 * u)
        t = clock(rng.uniform(.021, .083))
        twig = tap(t, pitch, 3.8 / t[-1])
        twig += .67 * noise(t, 1200, 6060) * np.exp(-6 * t / t[-1]) * gate(t, .0008, .009)
        scatter(out, at + u * span, twig, rng.uniform(.18, .56) * (1 - .58 * u))


def briar_thorn(event, t):
    out = np.zeros_like(t)
    if event == "attack":
        scatter(out, 0, brush(.242, 188, 1970, .157, .085), .46)
        scatter(out, .035, glide(.184, [211, 315, 692, 1253, 555], .1, .047), .35)
        scatter(out, .151, impact(.22, 198, 6940), 1.12)
        scatter(out, .158, tap(clock(.155), 574, 34), .72)
        scatter(out, .172, brush(.333, 815, 5280, .019, .292), .24)
        splinters(out, .167, .241, 23)
    elif event == "hit":
        scatter(out, 0, impact(.356, 104, 1890), .86)
        scatter(out, .012, tap(clock(.287), 217, 11), .79)
        scatter(out, .061, tap(clock(.287), 143, 13), .65)
        scatter(out, .094, mallet(48, .31), .37)
        scatter(out, .034, brush(.302, 309, 2350, .014, .231), .26)
        splinters(out, .003, .127, 11)
    else:
        out += .16 * noise(t, 420, 3340) * gate(t, .04, .63)
        for i, at in enumerate((0, .118, .294, .401, .53, .721)):
            scatter(out, at, tap(clock(.161), 340 - i * 44, 26), .81 - .079 * i)
            scatter(out, at, impact(.198, 166 - i * 15, 1730), .61 - .07 * i)
            splinters(out, at, .135, 14 - i)
    return out


def throat(seconds, pitches, formants, roughness, release):
    """Jittered vocal folds with subharmonics through three vocal tract resonances."""
    t = clock(seconds)
    frequency = np.interp(t / seconds, np.linspace(0, 1, len(pitches)), pitches)
    frequency *= 1 + .018 * np.sin(TAU * 8.6 * t) + roughness * .103 * noise(t, 12, 72)
    p = TAU * np.cumsum(frequency) / RATE
    folds = np.zeros_like(t)
    for k in range(1, 19):
        folds += np.sin(k * p + .08 * k) / k ** .92
    folds *= 1 + roughness * (.52 * np.sin(.5 * p) + .32 * np.sin(.33 * p))
    folds += roughness * .53 * noise(t, 136, 3100) + .044 * noise(t, 530, 3410)
    n = 1 << (len(t) + 1024).bit_length()
    f = np.fft.rfftfreq(n, 1 / RATE)
    shape = .18 / (1 + (f / 2600) ** 3)
    for center, width, gain in zip(formants, (128, 211, 320), (1.3, .85, .56)):
        shape += gain / (1 + ((f - center) / width) ** 2)
    voice = np.fft.irfft(np.fft.rfft(folds, n) * shape)[:len(t)]
    return np.tanh(.94 * voice) * gate(t, .013, release)


def bell_hound(event, t):
    out = np.zeros_like(t)
    if event == "attack":
        scatter(out, 0, throat(.21, [86, 97, 112, 148], (388, 1210, 2610), .87, .04), .69)
        bark = throat(.304, [143, 308, 263, 178, 101, 82], (682, 1390, 2540), .71, .18)
        scatter(out, .144, bark, 1.19)
        scatter(out, .158, impact(.26, 119, 1080), .52)
        scatter(out, .192, bell(74, .44, True), .282)
    elif event == "hit":
        yelp = throat(.341, [303, 598, 575, 389, 227], (831, 1720, 3130), .29, .164)
        scatter(out, .014, yelp, .86)
        scatter(out, 0, impact(.176, 190, 2610), .67)
        scatter(out, 0, bell(82, .304, True), .46)
        scatter(out, .106, bell(86, .328), .34)
    else:
        cry = throat(.833, [254, 367, 345, 283, 292, 194, 131, 98], (445, 958, 2300), .25, .48)
        scatter(out, 0, cry, .78)
        scatter(out, .077, bronze(292, .88), .241)
        scatter(out, .48, brush(.494, 233, 1570, .074, .412), .099)
    return out


def bronze_sentinel(event, t):
    out = np.zeros_like(t)
    if event == "attack":
        scatter(out, 0, brush(.213, 720, 5350, .034, .113), .25)
        scatter(out, .012, glide(.17, [374, 352, 201, 88], .024, .034), .446)
        scatter(out, .039, bell(54, .239, True), .37)
        scatter(out, .143, impact(.42, 84, 2670), 1.33)
        scatter(out, .148, bronze(185, .646), .68)
        scatter(out, .216, bell(60, .51, True), .32)
    elif event == "hit":
        scatter(out, 0, impact(.256, 169, 5170), .88)
        scatter(out, .003, bell(66, .512, True), .85)
        scatter(out, .016, bell(73.31, .49, True), .44)
        scatter(out, .094, bronze(249, .43), .34)
    else:
        # Successive teeth pass the pawl more slowly until the shaft drops.
        for j in range(13):
            at = .016 * j + .00358 * j * j
            tooth = bell(78 - j * 1.63, .132, True)
            scatter(out, at, tooth, .48 - j * .018)
        unwind = glide(.72, [562, 521, 369, 282, 181, 94], .016, .146)
        scatter(out, .014, unwind * (.44 + .16 * noise(clock(.72), 10, 57)), .55)
        for at, pitch, gain in [(.29, 136, .54), (.602, 83, .91), (.741, 102, .52)]:
            scatter(out, at, impact(.302, pitch, 2600), gain)
            scatter(out, at, bell(51, .307, True), .61 * gain)
    return out


def splash(out, start, span, count, level, deep=False):
    for _ in range(count):
        u = rng.uniform()
        freq = rng.uniform(141, 691) if deep else rng.uniform(510, 2660)
        duration = rng.uniform(.048, .154) * (1.3 if deep else .78)
        bubble = droplet(freq * (1.1 - .5 * u), duration)
        scatter(out, start + span * u, bubble, level * rng.uniform(.31, 1) * (1 - .4 * u))


def tide_lurker(event, t):
    out = np.zeros_like(t)
    if event == "attack":
        scatter(out, 0, throat(.39, [82, 102, 148, 77], (512, 1227, 2830), .84, .19), .57)
        hiss = brush(.46, 1560, 6950, .19, .26, .63)
        scatter(out, .016, hiss * (.74 + .26 * np.sin(TAU * 32 * clock(.46))), .37)
        scatter(out, .174, brush(.39, 248, 2690, .038, .341), .41)
        scatter(out, .214, impact(.231, 154, 3720), .93)
        splash(out, .198, .354, 53, .47)
    elif event == "hit":
        scatter(out, 0, impact(.294, 108, 2440), .97)
        scatter(out, .011, tap(clock(.23), 314, 29), .63)
        scatter(out, .026, brush(.245, 241, 3910, .009, .235), .361)
        splash(out, .013, .213, 27, .53, True)
        splash(out, .054, .243, 19, .31)
    else:
        out += .141 * noise(t, 121, 1360, 1.7) * gate(t, .064, .79)
        for i, at in enumerate((0, .096, .224, .392, .574, .795)):
            pitch = 303 - i * 36
            gulp = glide(.203, [pitch, pitch * .76, pitch * 1.54, pitch * 1.71], .018, .147)
            scatter(out, at, gulp, .77 - i * .093)
        splash(out, .023, .811, 76, .35, True)
        splash(out, .054, .547, 21, .22)
    return out


def bell_archon_boss(event, t):
    out = np.zeros_like(t)
    if event == "attack":
        scatter(out, 0, bronze(hz(50), .967), .68)
        scatter(out, .013, impact(.655, 69, 2230), 1.13)
        scatter(out, .019, glide(.73, [132, 66, 49, 41, 38], .003, .545), .67)
        scatter(out, .056, brush(.76, 61, 744, .119, .623, 1.8), .39)
        scatter(out, .17, bronze(hz(57), .733), .26)
    elif event == "hit":
        scatter(out, 0, bell(76, .47, True), .59)
        scatter(out, 0, impact(.283, 189, 4160), .82)
        scatter(out, .016, bronze(hz(62), .611), .49)
        scatter(out, .041, bell(81, .554), .45)
        scatter(out, .066, glide(.21, [585, 877, 1176], .032, .139), .25)
        shards(out, .018, .191, 8, .218)
    else:
        # Swelling tower partials split apart before the masonry comes down.
        for j, note in enumerate((50, 57, 62, 65)):
            swell = bronze(hz(note), .724)
            scatter(out, .055 * j, swell[::-1], .23 + j * .047)
        scatter(out, 0, bronze(hz(38), 1.04), .41)
        scatter(out, .15, brush(.741, 168, 3480, .524, .217), .223)
        shards(out, .287, .48, 47, .361, True)
        scatter(out, .679, impact(.375, 78, 3800), 1.09)
        scatter(out, .682, bell(61, .361, True), .71)
        shards(out, .68, .253, 30, .51)
    return out


THEMES = {
    # Score, tempo, quarter notes, meter, tonality, mood
    "dawnbreak": (sanctuary, 80, 36, "3/4", "G Lydian", "Sunlit, weightless, welcoming"),
    "valdoria": (market, 100, 48, "4/4", "D major", "Brisk, festive, noble"),
    "solmere": (saltwater, 75, 36, "6/8", "A Dorian", "Shimmering, tidal, wistful"),
    "aethelwood": (canopy, 64, 32, "4/4", "E Phrygian/Aeolian", "Hushed, ancient, watchful"),
    "silent_crypt": (undercroft, 72, 32, "4/4", "D minor", "Sparse, subterranean, mysterious"),
    "belfry_boss": (bell_archon, 128, 64, "4/4", "D minor", "Driving, defiant, heroic"),
}
EVENTS = ("attack", "hit", "death")
BANKS = {
    "hollow_echo": (hollow_echo, (.69, .46, 1.01)),
    "briar_thorn": (briar_thorn, (.56, .42, .94)),
    "bell_hound": (bell_hound, (.66, .47, 1.02)),
    "bronze_sentinel": (bronze_sentinel, (.81, .56, 1.07)),
    "tide_lurker": (tide_lurker, (.69, .44, 1.06)),
    "bell_archon_boss": (bell_archon_boss, (1.0, .66, 1.05)),
}


CATALOG = ROOT / "audio_catalog_v2.json"
V2_BUDGET = 9 * 1024 * 1024 // 2


def catalog_v2():
    # Keep SpaceId separate from RegionId. Only the third belfry room has the Archon.
    music, families, clips = {}, {}, []
    for name, (_, bpm, quarters, meter, key, mood) in THEMES.items():
        clip_id = "music_" + name
        file = f"music/{clip_id}.ogg"
        music[name] = dict(id=clip_id, file=file, key=key, bpm=bpm, meter=meter, mood=mood)
        clips.append(dict(id=clip_id, file=file, category="music", loop=True, gain=.8,
                          frames=round(quarters * 60 * RATE / bpm)))
    music["belfry_boss"].update(room=3, monster_family="bell_archon_boss",
                               phase_starts_s=[0, 7.5, 15])
    for family, (_, durations) in BANKS.items():
        families[family] = {}
        for event, seconds in zip(EVENTS, durations, strict=True):
            clip_id = family + "_" + event
            file = f"monsters/{clip_id}.ogg"
            families[family][event] = file
            clips.append(dict(id=clip_id, file=file, category="foley", loop=False, gain=.58,
                              frames=round(seconds * RATE)))
    # MobKind discriminants, including related species sharing a material or voice.
    groups = {
        "hollow_echo": [3, 4, 13], "briar_thorn": [2, 5, 6, 15], "bell_hound": [0, 7, 8],
        "bronze_sentinel": [9, 10, 11, 12], "tide_lurker": [1, 14], "bell_archon_boss": [16],
    }
    by_kind = {str(kind): family for family, kinds in groups.items() for kind in kinds}
    return dict(version=2, sample_rate=RATE, codec="opus", bpm_unit="quarter",
                region_ids={"0": "valdoria", "1": "solmere", "2": "aethelwood"},
                space_ids={"2": "dawnbreak"}, dungeon_ids={"14": "silent_crypt", "16": "belfry_boss"},
                music=music, monster_families=families, mob_kind_ids=by_kind, clips=clips)


def loudness(samples):
    """Measure integrated LUFS and oversampled true peak. Discard the filter output."""
    args = [os.environ.get("FFMPEG", "ffmpeg"), "-hide_banner", "-nostats", "-xerror",
            "-f", "f32le", "-ar", str(RATE), "-ac", str(samples.shape[1]), "-i", "pipe:0",
            "-af", "loudnorm=I=-16:TP=-1.5:print_format=json", "-f", "null", "-"]
    result = subprocess.run(args, input=samples.astype("<f4", copy=False).tobytes(),
                            stderr=subprocess.PIPE, check=True)
    log = result.stderr
    info = json.loads(log[log.rfind(b"{"):log.rfind(b"}") + 1])
    values = float(info["input_i"]), float(info["input_tp"])
    if not np.isfinite(values).all():
        raise ValueError(f"Invalid loudness {info}")
    return values


def tame_peaks(data, ceiling):
    """Linked channels, 4 ms of lookahead, 32 ms recovery, then a soft knee."""
    block = RATE // 1000
    peak = np.maximum.reduceat(np.max(np.abs(data), axis=1), np.arange(0, len(data), block))
    reduction = np.maximum(0, 1 - ceiling / np.maximum(peak, .001))
    envelope = reduction.copy()
    for i in range(1, 5):
        envelope[:-i] = np.maximum(envelope[:-i], reduction[i:] * (1 - rise(i / 5)))
    for i in range(1, 33):
        envelope[i:] = np.maximum(envelope[i:], reduction[:-i] * (1 - rise(i / 33)))
    gain = 1 - .84 * np.interp(np.arange(len(data)), np.arange(len(peak)) * block + block / 2,
                               envelope)
    signal = data * gain[:, None]
    knee = .76 * ceiling
    high = np.abs(signal) > knee
    extra = (np.abs(signal[high]) - knee) / (ceiling - knee)
    signal[high] = np.sign(signal[high]) * (knee + (ceiling - knee) * np.tanh(extra))
    return signal.astype("<f4")


def render_v2(clip):
    global rng
    name = clip["id"]
    rng = np.random.default_rng(zlib.crc32(name.encode()))
    t = np.arange(clip["frames"]) / RATE
    if clip["loop"]:
        score, bpm, *_ = THEMES[name.removeprefix("music_")]
        data = score(60 / bpm, Mix(len(t) / RATE))
        # As in the original masters, leave 32 samples for Opus edge prediction.
        edge = rise((np.arange(192) - 32) / 159)
        window = np.ones_like(t)
        window[:192], window[-192:] = edge, edge[::-1]
    else:
        family, event = name.rsplit("_", 1)
        data = BANKS[family][0](event, t)[:, None]
        window = gate(t, .001, .027)
    if not np.isfinite(data).all() or rms(data) < .001:
        raise ValueError(f"Bad synthesis for {name}")
    samples = (data - data.mean(axis=0)) * window[:, None]
    # Give immediate strikes four milliseconds for codec pre-echo. Windups
    # already have an attack ramp. Keep the same duration, including release.
    if name.endswith("_hit") or name == "bronze_sentinel_death":
        lead = round(RATE * .004)
        samples[lead:] = samples[:-lead]
        samples[:lead] = 0
    return samples


def decode_v2(source, channels):
    args = [os.environ.get("FFMPEG", "ffmpeg"), "-v", "error", "-xerror"]
    if isinstance(source, bytes):
        args += ["-i", "pipe:0"]
        payload = source
    else:
        args += ["-i", str(source)]
        payload = None
    decoded = subprocess.check_output(args + ["-f", "f32le", "pipe:1"], input=payload)
    data = np.frombuffer(decoded, dtype="<f4").reshape(-1, channels)
    if not np.isfinite(data).all():
        raise ValueError("Nonfinite Opus decode")
    return data


def master_v2(clip):
    data = render_v2(clip)
    target = -16 if clip["loop"] else -12
    gain = target - loudness(data)[0]
    ceiling = .805
    # Correct for the actual codec's change in crest factor, including short transients.
    for _ in range(12):
        samples = tame_peaks(data * 10 ** (gain / 20), ceiling)
        payload = encode(samples, 144 if clip["loop"] else 72)
        decoded = decode_v2(payload, samples.shape[1])
        level, true_peak = loudness(decoded)
        if abs(level - target) <= .075 and true_peak <= -1.05:
            return payload
        if true_peak > -1.05:
            ceiling *= 10 ** ((-1.42 - true_peak) / 20)
        gain += (target - level) * (1 if clip["loop"] else 1.53)
    raise ValueError(f"{clip['id']} outside target: {level} LUFS, {true_peak} dBTP")


def verify_clip(clip):
    path = ROOT / clip["file"]
    args = [os.environ.get("FFPROBE", "ffprobe"), "-v", "error", "-show_entries",
            "format=format_name:stream=codec_name,sample_rate,channels,duration", "-of", "json", str(path)]
    info = json.loads(subprocess.check_output(args))
    stream, = info["streams"]
    loop = clip["loop"]
    channels = 2 if loop else 1
    low, high, target = (24, 32, -16) if loop else (.35, 1.1, -12)
    if (info["format"]["format_name"] != "ogg" or stream["codec_name"] != "opus"
            or int(stream["sample_rate"]) != RATE or stream["channels"] != channels
            or not low <= float(stream["duration"]) <= high):
        raise ValueError(f"{path}: {info}")
    audio = decode_v2(path, channels)
    seconds = len(audio) / RATE
    if len(audio) != clip["frames"] or not low <= seconds <= high:
        raise ValueError(f"{path}: expected {clip['frames']} frames, decoded {len(audio)}")
    peak = np.max(np.abs(audio))
    jump = np.max(np.abs(audio[-1] - audio[0]))
    level, true_peak = loudness(audio)
    bad_edge = jump >= .015 if loop else np.max(np.abs(audio[[0, -1]])) >= .01
    if peak >= 1 or true_peak > -1 or abs(level - target) > .1 or bad_edge:
        raise ValueError(f"{path}: {peak=} {jump=} {level=} {true_peak=}")
    size = path.stat().st_size
    print(f"{clip['id']:27} {seconds:7.3f}s {size:7d} B {level:6.2f} LUFS "
          f"{true_peak:6.2f} dBTP peak {peak:.4f} join {jump:.6f}", flush=True)
    return size


def verify_v2():
    catalog = json.loads(CATALOG.read_text(encoding="utf-8"))
    if catalog != catalog_v2():
        raise ValueError("Catalog mismatch")
    paths = {ROOT / c["file"] for c in catalog["clips"]}
    files = {path for folder in ("music", "monsters") for path in (ROOT / folder).glob("*.ogg")}
    if len(paths) != 24 or paths != files or any(ROOT.rglob("*.wav")):
        raise ValueError(f"Check file count, extra WAVs or Ogg paths: {paths ^ files}")
    total = sum(verify_clip(c) for c in catalog["clips"])
    combined = total + CATALOG.stat().st_size
    if combined > V2_BUDGET:
        raise ValueError(f"Catalog exceeds {V2_BUDGET} bytes")
    print(f"{len(paths)} Ogg files {total} B ({total / 2**20:.6f} MiB), "
          f"including catalog {combined} B ({combined / 2**20:.6f} MiB)")


def build_v2():
    catalog = catalog_v2()
    payloads = {}
    for clip in catalog["clips"]:
        print(f"Mastering {clip['id']}", flush=True)
        payloads[ROOT / clip["file"]] = master_v2(clip)
    manifest = (json.dumps(catalog, indent=2) + "\n").encode()
    if sum(map(len, payloads.values())) + len(manifest) > V2_BUDGET:
        raise ValueError("Regional audio exceeds 4.5 MiB")
    for path, data in payloads.items():
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(data)
    CATALOG.write_bytes(manifest)
    verify_v2()


def main():
    ROOT.mkdir(parents=True, exist_ok=True)
    clips = []
    for name, synth in MUSIC.items():
        loop = name != "stinger_victory"
        clips.append(render(name, "music", loop, .8 if loop else .91, synth))
    for name, (synth, seconds, gain) in BEDS.items():
        clips.append(render(name, "ambience", True, gain, ambience, synth, seconds))
    for surface in ("stone", "grass", "wood", "water"):
        for i in range(4):
            clips.append(render(f"step_{surface}_{i+1}", "foley", False, .44, footstep, surface, i))
    for name, gain in CUES.items():
        clips.append(render(name, "foley", False, gain, cue, name))
    manifest = json.dumps(dict(clips=clips, zones=ZONES), indent=2) + "\n"
    (ROOT / "manifest.json").write_text(manifest, encoding="utf-8")
    # Charge the separately budgeted regional expansion only to the v2 gate.
    expansion = {CATALOG, *(ROOT / c["file"] for c in catalog_v2()["clips"])}
    files = [p for p in ROOT.rglob("*") if p.is_file() and p not in expansion]
    size = sum(p.stat().st_size for p in files)
    if size > BUDGET or any(p.suffix == ".wav" for p in files):
        raise ValueError(f"Check audio tree: {size} bytes, {len(files)} files")
    print(f"{len(clips)} clips + manifest, {size} of {BUDGET} bytes")


if __name__ == "__main__":
    if "--verify-v2" in sys.argv:
        verify_v2()
    elif "--v2" in sys.argv:
        build_v2()
    else:
        main()
