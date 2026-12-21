# Solvane | English voices and NPC acting

Wave 29.5 covers the 53 existing English clips in [Act I](../lore/ACT_1_STORYLINE_AND_QUESTS.md). The [generator](../../tools/audio/build_npc_voices.py) renders them offline. The client receives the same paths, captions, greeting keys and 30 Hz jaw tracks. Only the optional `acting_cues` object is new. Body and face animation remain future client work.

## Casting the two ends of the rope

The [lore bible](../lore/SOLVANE_LORE_BIBLE.md) gives the Elder and the Bridge Keeper one shared memory. The Elder once mistook an echo for permission to let go. The apprentice survived. Give the Elder time to remember that mistake after “There should be a third.” Let the Keeper take the same time after “There it is.” The first silence is regret. The last is relief.

The table describes performance choices. Age and register are casting directions. All weights are percentages of [Kokoro's English style vectors](https://huggingface.co/hexgrad/Kokoro-82M/blob/main/VOICES.md). Speed and pitch are starting values before line direction.

| Role and unique takes | Blend | Speed / semitones | Direction and space |
|---|---|---|---|
| Elder Bellkeeper, 13 | 48 bm_lewis, 32 bm_george, 20 am_santa | 0.91 / -0.80 | Older British baritone. Lewis anchors the low register, George gives definition and Santa lifts the questions. Speak to one listener. Warm the chest by 2 dB at 205 Hz. Send subdued returns at 23, 43 and 79 ms. |
| Bridge Keeper, 22 | 60 am_fenrir, 40 am_michael | 1.00 / -0.20 | Working-age American warden. Clear calls over spray, a dry joke about the wet glove, then a smaller voice under the bridge. Stone returns at 31 and 68 ms. |
| Tide Cantor, 4 | 47 bf_isabella, 36 bf_emma, 17 bf_alice | 0.92 / +0.15 | British alto with a lighter top. Count a breath, then let the phrase rise and fall. Three faint returns out to 105 ms leave room for the sea. |
| Root Warden, 3 | 72 am_onyx, 28 am_michael | 0.89 / -0.65 | Old, low American bass. Weigh “three” against “one.” Add 1.9 dB at 155 Hz with one quiet grove reflection. |
| Ferrymaster, 5 | 74 af_kore, 26 af_sarah | 0.98 / -0.60 | Seasoned American skipper. Deliver the kitchen joke lightly, then listen for a place being set below the boat. A single quay return. |
| Grove Archivist, 3 | 72 bf_lily, 28 bf_emma | 0.96 / -0.95 | Mature British contralto. Dry patience on the nail, surprise on “growing.” Two short timber reflections. |
| Merchant, 1 | 100 am_puck | 1.04 / +0.35 | Young American man. Brisk, helpful, dry open air. Land the departure instruction on “pier.” |
| Tailor, 1 | 70 af_heart, 30 af_bella | 0.99 / +0.55 | Bright young American woman. Smile through the invitation and lift the wick for inspection. One short shop return. |
| Crypt Keeper, 1 | 40 bf_emma, 60 af_nicole | 1.13 / -0.45 | Hushed adult woman with British diction. Keep the warning close and clear. Three damped stone returns out to 99 ms. |

`bridge_keeper` and `bellkeeper` refer to the same person and the same 22 files. Quartermaster, Forewoman and Bellsmith have no lines in this manifest. Tender and Wax remain caption-only here. Keep new dialogue out of old clip IDs.

## Engine choice and reproduction

[Hexgrad Kokoro-82M v1.0](https://huggingface.co/hexgrad/Kokoro-82M) has Apache-2.0 weights. [kokoro-onnx](https://github.com/thewh1teagle/kokoro-onnx/blob/main/LICENSE) is MIT. The [model-files-v1.1 release](https://github.com/thewh1teagle/kokoro-onnx/releases/tag/model-files-v1.1) contains the v1.0 English graph with floating-point speed and phoneme durations. The earlier export has the same filename and lacks the duration output. The generator checks both SHA-256 digests before inference. No performer recordings, cloned references or speech services were used. The license field names the model license. Build dependencies retain their own licenses.

On an M5 Max, three Elder blends of the opening question took a median 2.14 s in FP32 and 2.37 s in FP16 for about 4.7 s of audio. The comparison used four ONNX CPU threads, precomputed phonemes and a loaded session. FP32 also avoided FP16 kernel warnings. These are local audition timings under variable load. Only the Kokoro exports were timed. [Chatterbox](https://github.com/resemble-ai/chatterbox) offers expressive tags and reference conditioning, [Orpheus](https://github.com/canopyai/Orpheus-TTS) offers emotion tags with a larger language model, and [Piper](https://github.com/OHF-Voice/piper1-gpl) requires per-voice license selection. [MLX Audio](https://github.com/Blaizzy/mlx-audio) is another Apple Silicon runtime. The timed Kokoro export supplies all nine casts and phone alignment with one graph.

Run from the project root on macOS with Python 3.12 and uv available. The subshell removes the isolated environment and model downloads on exit. Only model acquisition and package installation need a network connection.

~~~sh
(
  set -eu
  work=$(mktemp -d /tmp/solvane-voices.XXXXXXXX)
  trap 'rm -r "$work"' EXIT
  export UV_CACHE_DIR="$work/cache"
  uv venv --python 3.12 "$work/venv"
  py="$work/venv/bin/python"
  uv pip install --python "$py" kokoro-onnx==0.6.1 onnxruntime==1.32.0 \
    numpy==2.5.5 scipy==1.18.1 phonemizer==3.6.0 espeakng-loader==0.2.4
  base=https://github.com/thewh1teagle/kokoro-onnx/releases/download/model-files-v1.1
  for asset in kokoro-v1.0.onnx voices-v1.0.bin
  do
    curl -fsSL --retry 2 "$base/$asset" -o "$work/$asset"
  done
  "$py" -B tools/audio/build_npc_voices.py --model-dir "$work"
  "$py" -B tools/audio/build_npc_voices.py --verify
)
~~~

Add `--retake elder_bellkeeper` to the build command to recast that speaker. Keep the reviewed audio and JSON together. Inference and encoder versions can change samples on a fresh take. An unchanged build validates and reuses the frozen files. A clean checkout needs generation because the M4As are gitignored. The audio-only audit uses Core Audio and NumPy, with the existing Blender Python fallback on this Mac.

## From dialogue to jaw motion

1. Read the six greetings and 47 voiced quest beats. Compare lore dialogue and speaker order with the server script. Pronunciation edits such as “Arkon” and “Dawn Clapper” affect synthesis only.
2. Keep the line together in Kokoro. Target 100 or 145 ms at commas and colons, 180 to 525 ms at sentence breaks, and at least 500 ms for ellipses. Kokoro extends available quiet gaps. The Elder targets 410 ms after “boots?” and 520 ms after “third.” The Keeper targets 180 ms before the stripe warning and 525 ms before “I can let go.”
3. Locate the directed word in the timed phonemes. Shape its gain and pitch, lift questions, let solemn sentences fall, and give the Cantor a gentle additional arc. The Elder slows for “That one was yours.” Resample the native 24 kHz voice and phone times on a shared clock. Retake overlong readings at a faster synthesis speed. Keep the existing 1.5 to 6 second window.
4. De-ess the upper band dynamically, roll off below 75 Hz, shape chest resonance and add damped early reflections. Apply gentle saturation to the Elder. Aim at -16 LUFS integrated with gated BS.1770 weighting and a soft peak limiter. Encode AAC-LC mono at 48 kHz and 72 kb/s. Decode, measure again and correct when needed.
5. Group the presented samples into 1,600-sample frames. Zero-pad only the last analysis bin. Combine RMS, spectral centroid and the fraction of energy from 240 to 3,200 Hz. Align approximate phone spans to this envelope, favor vowels and narrow the jaw on consonants, especially b, m and p. Smooth adjacent bins, force silence to zero and round to 0 through 15. The values express jaw aperture only. They cannot encode lip rounding or tongue placement.

## Optional animation contract

Read `voices_meta.json[npc].lines[clip].acting_cues`. The Elder's opening question has this exact object.

~~~json
{
  "emotion": "warm_wisdom",
  "gesture": "open_hand",
  "head_tilt_deg": 4,
  "accent_frame": 33,
  "voice_engine": "Kokoro-82M v1.0",
  "license": "Apache-2.0"
}
~~~

| Field | Meaning |
|---|---|
| `emotion` | `warm_wisdom`, `solemn`, `urgent`, `wonder` or `encouraging`. Select the resting expression and brow movement. |
| `gesture` | `nod`, `open_hand`, `lean_in` or `look_skyward`. One primary action for the line. |
| `head_tilt_deg` | Signed head-local roll in degrees. Positive means toward the actor's right shoulder. The pack uses -6 to +6. |
| `accent_frame` | Zero-based frame of the gesture apex on the same 30 Hz clock. Frame 33 lands at 1.10 seconds on “knocks.” |
| `voice_engine`, `license` | Model and SPDX provenance strings. Neither controls playback. |

### Next client and Blender pass

1. **Rig a neutral reference.** Follow the [Wave 28 jaw and camera plan](WAVE_28_SUCCESSES_ATLAS_AND_CINEMATIC_VOICED_DIALOGUE.md). Test the hinge at 0, 6 and 12 degrees. Attach lower teeth and the center beard tuft to the jaw. Keep moustache and upper teeth fixed. Add brow controls, independent eye aim, head roll, upper-chest lean and a free-hand pose.
2. **Sample the audio clock.** Interpolate adjacent visemes at `elapsedAudioSeconds * fps` and divide by 15. Begin eye aim and brow anticipation about six frames before the accent, reach the gesture pose on the accent, then ease back over nine frames. Clamp the window to the line. Blend a nod through head pitch separately from tilt. Keep the Elder's rope hand and the Keeper's loaded glove constrained.
3. **Direct reactions.** Use soft eye contact for wisdom, still brows for regret, a forward glance for danger, raised inner brows for wonder and a small smile for encouragement. Let the Keeper release tension on “go.” Place the Cantor's count on the free fingers. Keep the Warden's protective hand on the thorn.
4. **Test interruption and accessibility.** Missing cues should leave the old jaw path intact. Clear poses on skip, replay, focus loss, disconnect and combat. With reduced motion, omit tilt, leaning and camera movement. Check mute, subtitles and offline dismissal independently. Never gate a choice or quest event on audio.

## Verification receipt

On 2026-12-21 the previous pack passed its original verifier. The new pack passed `python3 -B tools/audio/build_npc_voices.py --verify` with both the isolated Python and the fallback. A second build reused all 53 takes.

~~~text
53 unique AAC-LC clips, mono 48000 Hz, 71710..71922 bit/s
2302014 B audio, 2363676 B including JSON (2.2542 MiB)
1.550..5.897s, 229.149s total
-16.128..-15.927 LUFS, -2.447..-1.559 dBFS, -1.550 dBTP max
6898 frames at 30 Hz, min correlation 0.987, 53 acting cues
~~~

| Measurement across unique files | Previous macOS speech | Neural cast |
|---|---:|---:|
| Native AAC mono rate and target bitrate | 32 kHz, 28 kb/s | 48 kHz, 72 kb/s |
| Total duration | 235.266 s | 229.149 s |
| Integrated loudness range | -16.119 to -15.903 LUFS | -16.128 to -15.927 LUFS |
| Decoded sample peak range | -4.299 to -2.036 dBFS | -2.447 to -1.559 dBFS |
| Median within-line pitch span | 5.83 semitones | 10.67 semitones |
| Jaw frames | 7,083 | 6,898 |
| Audio only | 1.0050 MiB | 2.1954 MiB |
| Audio plus JSON | 1.0556 MiB | 2.2542 MiB |

Pitch span uses Praat's 10th and 90th percentiles of voiced fundamental frequency per line, with a 60 to 375 Hz search range. It measures variation. Perceived age, emotion and intelligibility still need listening. All 53 takes were auditioned. The final files matched those auditioned byte for byte. An independent FFmpeg 9.0 decode with `ebur128=peak=true` measured -16.1 to -15.9 LUFS, with a maximum -1.6 dBTP.

The pack has 10,999,165 presented samples, 1,520 closed frames and 665 fully open frames. Every track starts and ends closed. All captions, keys, aliases, rates, defaults and filenames matched the original manifest. The largest clip is 57,606 bytes. The local generator allows 64 KiB per clip and 3 MiB including JSON to accommodate the higher bitrate. No client build, distribution sync or in-game playback test was performed in this audio pass.
