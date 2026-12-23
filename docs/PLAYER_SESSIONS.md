# Player Sessions

The fifth bank in 0.53.3-dev.4 offers four candidates for playing tests.
The first 21 program IDs, order, settings and state format remain unchanged.
These registrations are original voicings. A preference vote says nothing
about the measured transfer function of a vintage cabinet.

## Listen before looking at the program names

Run the lab from the repository root with a fresh output directory per session.

```sh
cargo run --locked --release -p rf-organ-lab -- player-sessions target/organ-audit/player-sessions
```

Open `listen.html` locally. The page contains all audio. Start at low volume,
use Play loop and switch A/B without restarting the phrase. The page
randomizes style order within each pass and the sides of each pair. It
hides the names until you rate every pair. The source and levels file
contain the key, so leave them closed until the end.

Rate musical preference and perceived realism separately. Use No difference
for a tie and Unsure when you cannot judge. The second pass changes the
material. After the reveal, use the [playing prompts](../README.md#player-sessions)
on the controller at fixed monitor gain. The keyboard vote is optional
and sighted. Leave it at Not played for recordings alone. Save results
downloads a local JSON file with the assignments, choices and notes.
Reloading the page discards unsaved ratings.

Look for agreement across both passages and another performance.
Retain split votes, ties and uncertainty. Keep the original programs
available until players have repeated the comparison with fresh material.

## Replay a controller performance

Append a short MIDI file to the command to add four comparisons at the end.

```sh
cargo run --locked --release -p rf-organ-lab -- player-sessions target/organ-audit/player-take performance.mid
```

Use a type 0 or 1 file with metrical timing, at most 1 MiB, with the last
supported event within 30 seconds. The lab merges simultaneous tracks,
honours tempo changes and replays notes and CC1, CC4, CC11 and CC64 on
channels 1–3. Release the keys before stopping the recording. Playback
ends one second after the last supported event. Remove long lead-ins and
keep program changes and unrelated tracks out of the performance. The
command uses no MIDI ports. Its HTML and raw files include audio rendered
from your performance.

## Signal path and level checks

The lab loads the named program into a fresh native RF-Organ processor,
warms the cabinet for four seconds, then sends identical sample-timed
MIDI through the plugin SDK in 480-frame blocks at 48 kHz. The four
scores exercise percussion retriggering, a gospel slide with CC64,
overlapping chords with CC11 and clipped octaves with CC1.

- `raw/` contains stereo floating-point WAVs with the actual program gains.
- `levels.csv` gives integrated loudness and true peak before and after
  a constant gain per clip. The lab uses the ebur128 crate. Its target
  is −23 LUFS, lowered together for the pair if needed for 2 dB of
  true-peak headroom. The lab checks the result within 0.05 LU per clip.
- Playback uses stereo 16-bit PCM, a 5 ms fade at loop boundaries and
  synchronized sources. A short gain transition smooths A/B switching.
  The meter reads the floating-point signal before that playback step.

Only the first score sets the program output trim. Final gain is rounded
to the control's 0.01 step. The table gives the new program minus its
comparison in LU, before the listening page's separate matching step.

| Program | Comparison | Output | First pass | Second pass |
| --- | --- | ---: | ---: | ---: |
| Club Oak | Jazz Trio | 1.06 | −0.013 | +0.065 |
| Sunday Lift | Gospel Full | 0.87 | −0.005 | +0.068 |
| Night Glass | Ballad Chorus | 1.12 | +0.014 | +0.271 |
| Iron Stack | Full Shout | 1.43 | −0.024 | +0.315 |

The trims are specific to each pair. Different registrations, notes,
expression levels and microphone settings can change both level and peak.
The optional recording and keyboard votes are still needed for a player
evaluation. A comparison to a physical organ requires matched references.
