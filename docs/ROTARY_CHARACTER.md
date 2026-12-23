# Rotary Character

Stage 7 compares five provisional voicings against two unchanged references.
The first 30 programs retain their IDs, order and settings. Character Central
starts from Studio Center. Character Twin starts from Twin Sides. Both use
Upper B, 888, C3 and Chorale with 82% cabinet mix. The same variant has the
same controls and output trim in both banks. These are listening experiments.
There is no measured Nord or physical cabinet reference in this comparison.

## Listening room

```sh
cargo run --locked --release -p rf-organ-lab -- rotary-character target/organ-audit/rotary-character
```

Open `listen.html` locally. Start at low volume. A is always the original.
B through F use a shuffled key that stays fixed across both perspectives
and all three passages until reload. Change letters or select Central or
Twin while a chord rings. Mono folds the channels together. Save notes and
the key before closing the page.

- **Slow + C3** starts with one held upper note and then a chord. Compare
  pitch movement with the bass and upper harmonics held in context.
- **Expression** opens CC11 from 38 to 127 over 1.6 seconds, holds until
  3.3 seconds and then closes. Compare the grain at the loudest point.
- **Speed change** accelerates at 1.6 seconds and returns to Chorale at
  5.5 seconds. Listen for movement that stays independent of motor speed.

The lab renders at 48 kHz through the native production processor, with
four seconds of warm-up. Stage 7 orders the individual note events by frame
before rendering the spread chord. The old Stage 6 slow score interleaved
note-offs with later note-ons, so compare within this session. The speed
change references match the earlier raw renders exactly.

## Controls and signal path

| Program | Wall Motion | Scanner Bloom | Cabinet Amp Drive | Ensemble Mix | Output Level |
| --- | ---: | ---: | ---: | ---: | ---: |
| Reference | 0 | 0 | 0.50 | 0 | 0.72 |
| Organic | 0.96 | 0 | 0.50 | 0 | 0.76 |
| Bloom | 0 | 0.42 | 0.50 | 0 | 0.72 |
| Velvet | 0 | 0 | 0.74 | 0 | 0.99 |
| Ensemble | 0 | 0 | 0.50 | 0.39 | 1.03 |
| Fusion | 0.68 | 0.24 | 0.66 | 0.26 | 1.04 |

- Wall Motion adds an image pickup across the opposite wall for each
  microphone. The square footprint uses the existing cabinet width.
  Independent rotor angles change path lengths and source directivity.
  This first return taps the crossover feeds and bypasses the capsule
  filters. The original three fixed returns stay in place.
- Scanner Bloom transfers part of each chorus setting to the corresponding
  vibrato circuit at the same scanner phase. Off and V1–V3 keep their
  existing behavior. The scanner switch fade handles changes.
- Velvet pushes the existing nonlinear amplifier. Output Level follows
  the cabinet, so the trim preserves the drive response.
- Ensemble Mix uses three modulated fractional reads from one mono
  history at the cabinet input. The three independent rates are 0.61,
  0.96 and 1.67 Hz. Stereo comes from the microphones. Neither this
  send nor the wall return feeds the direct branch.
- Wall Motion and Ensemble Mix follow the existing cabinet mix slew.
  History is fixed-size and cleared on reset. State version 25 appends
  indices 98–100. Earlier states default all three controls to zero.

## Level checks

The program trims use the mean loudness difference at the original 0.72
output across both perspectives and all three passages, rounded to the
nearest 0.01 in linear gain. The largest remaining difference from the
corresponding reference in the dev.7 renders was 0.93 LU. Live levels
depend on the registration, expression and performance.

The page separately matches all twelve renders of each passage to a
common level using one gain per clip. The local dev.7 run measured
−23.00 LUFS across 36 clips, a highest true peak of −10.825 dBTP and
a maximum broadband mono loss of 0.81 dB. See `spatial.csv` for levels
and stereo metrics, and `raw/` for float WAVs including program trims
before listening-room normalization.
