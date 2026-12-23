# Rotary Space

This study documents the development bank. The 0.53.4 factory bank
keeps Studio Center, Twin Sides and both Velvet Ensemble programs.
The other comparisons remain available through the lab.

Stage 6 compares five reproducible microphone setups. The reference uses
the default RF-Organ cabinet. All five programs start on Upper B with 888,
C3 on the upper manual, Chorale, drive 0.50 and wet mix 0.82. The first
25 programs and the DSP defaults are unchanged. Keep both outputs connected
when comparing these sounds on a controller.

| Program | Horn | Drum | Early reflections |
| --- | --- | --- | ---: |
| Studio Center | Sides, 15 cm | Front, 35 cm, coincident | 22% |
| Open Drum | Sides, 15 cm | Front, 35 cm, 32 cm apart | 22% |
| Twin Sides | Sides, 15 cm | Sides, 35 cm | 22% |
| Room Arc | Front, 46 cm, 40 cm apart | Front, 35 cm, 32 cm apart | 62% |
| Twin Room | Sides, 15 cm | Sides, 35 cm | 62% |

The side distances start at the cabinet flank. Front distances start at
the rotor axis. Twin Room changes only the reflection amount relative
to Twin Sides. Compare Twin Room with Room Arc to hear the microphone
placements at the same reflection level.
Compare the first three to isolate the effect of the drum microphones.
Motor speeds, radii and the direct contribution stay fixed. The moving
source-to-microphone distances determine the Doppler effect.

## Blind comparison

```sh
cargo run --locked --release -p rf-organ-lab -- rotary-space target/organ-audit/rotary-space
```

Open `twin-room.html` for a three-way comparison of Twin Sides, Room Arc
and Twin Room (A–C). Open `listen.html` for all five programs (A–E).
Both pages use the same matched audio. Each page shuffles the letters
once on load and keeps that key throughout the session. Start at a low volume. Press Play and
switch letters midway through a held chord. Both channels are folded
to their average with Mono. Compare the same instant on the next loop
before drawing conclusions about lost bass or changes in perceived width.
The scope displays the selected clip's sum vertically and difference
horizontally. It reads the decoded samples, before the playback device.
Use Save notes and key before reloading. The JSON contains your text and
the assignment for that session. The page makes no network requests.

- **Slow + C3** starts with the programs as shipped.
- **Slow** repeats the same MIDI without scanner modulation.
- **Speed change** uses one sustained chord with C3. CC1 switches from
  Chorale to Tremolo at 1.6 s and back at 5.5 s.

The native plugin processor warms up for four seconds on each setup.
The page plays 48 kHz stereo PCM from the shared listening lab. Each group
of five has a common loudness target of −23 LUFS with at least 2 dB of
true-peak headroom. All selected sources start together, switch through a
short gain transition and fade over 5 ms at loop edges. The raw stereo
float WAVs preserve the unadjusted gain. See `spatial.csv` for the
gain applied, true peaks and mono changes across three frequency bands.

## Initial observations

On the six-second Slow + C3 passage, the local 0.53.3-dev.6 render gave
the following values. Changes in dB compare the mono average to mean
channel power. The last three columns use the same Welch analysis as
the [cabinet calibration](CALIBRATION.md#cabinet-calibration).

| Program | L/R correlation | Mono dB | 40–800 Hz | 800–2400 Hz | 2400–10000 Hz |
| --- | ---: | ---: | ---: | ---: | ---: |
| Studio Center | 0.988 | −0.03 | −0.02 | −1.32 | −1.53 |
| Open Drum | 0.915 | −0.19 | −0.18 | −2.19 | −1.47 |
| Twin Sides | 0.788 | −0.49 | −0.48 | −2.84 | −2.66 |
| Room Arc | 0.895 | −0.24 | −0.23 | −2.54 | −1.48 |
| Twin Room | 0.779 | −0.51 | −0.50 | −2.68 | −2.88 |

Against Twin Sides, Twin Room's mono loss increases by 0.02 dB overall
and by 0.21 dB in the highest measured band. Its raw output is 0.38 LU
louder on this passage. Use the matched clips for the first comparison,
then try both programs at the same expression setting on the keyboard.

A lower correlation here accompanies stronger channel differences.
It cannot predict preference or realism. These values depend on the
phrase and microphone setup. Choose by ear across slow, fast, stereo and
mono playback. Comparison with matched physical or Nord recordings
remains a separate test.
