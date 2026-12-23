# Calibration workflow

`rf-organ-lab` generates deterministic, unnormalised references from the exact
DSP used by the RackForge plugin. It is deliberately written in Rust and does
not embed third-party analysis code.

## What these captures can and cannot tell you

They are rendered from the model, so they compare the model with itself.
That makes them a regression suite: run them before and after a change and
they report what moved, to the sample. It is what they are for and they are
good at it.

What they cannot do is tell you a number is wrong. Every figure below is
whatever the constants produce, so a constant that does not match the
instrument produces a capture that does not match the instrument, and the
comparison still passes.

Two of those were found by reading rather than by rendering, and both had
been through the whole suite:

- the horn turned at the drum's chorale speed, because the 40 rpm in
  Hammond's worked example of a ramp on a digital cabinet was read as the
  horn's slow speed. A measured 147 turns it at 48. Seventeen tests in
  `rotary.rs` and none could see it, because none looked outside;
- `note_off` scheduled the press's contact machinery backwards, giving every
  release a burst of chatter neither open reference produces.

So when a line here says the laboratory measures something, read it as: the
laboratory reports what the model does. Validating that against the
instrument needs a capture of one, and where such a figure exists it is
cited at the constant rather than here.

The suite contains:

```text
cargo run --release -p rf-organ-lab -- render artifacts/calibration
```

- the 91 physical generator frequencies as CSV;
- the generator's taper and eccentricity, measured key by key;
- leakage against the number of notes held;
- direct 888, percussion, scanner C3, Chorale and Tremolo phrases;
- a complete two-manual and pedal-console phrase;
- isolated low-C pedal captures for 16', 8' and both drawbars;
- an eighteen-file two-manual transformer grid: C, F and the C+F dyad at three
  documented drawbar levels, for the combined T2+T3 and T1+T3 paths;
- a nine-file T3 injection grid at three documented injection levels;
- the integrated rotary cabinet impulse response;
- an end-to-end A4 frequency, RMS and peak probe;
- expression gain at 80 Hz, 1 kHz and 8 kHz for six pedal positions;
- AO-28 tone-control response at 100 Hz, 1 kHz and 10 kHz across ±9 dB;
- console harmonic structure against drive at two signal levels, reported per
  harmonic and as total distortion;
- five expression captures with the pedal parked at documented positions;
- direct two-tone transformer difference and third-order product levels across
  five magnetic settings;
- per-unit transformer calibration: the effective drive and memory coefficients
  T1, T2 and T3 receive from the shared character control plus their own trim,
  and the product levels each one produces at three signal levels;
- percussion envelope curves for all four tablet combinations, the attack in
  quarter-millisecond windows, the level the strike takes out of the drawbars,
  and the recovery curve after a release;
- the nine key contacts timed one drawbar at a time, at three velocities;
- 1 kHz scanner carrier and the first three sideband pairs for V1–V3 and
  C1–C3, plus the level a steady tone returns at across the audio band;
- horn and drum rise, fall and brake curves sampled every 10 ms, with the
  measured transition time and the speed range each one crossed;
- pedal harmonic levels for the eight physical contacts, plus the complete
  key-off response through the pedal filter and console electronics;
- a manifest recording version, sample rate and normalization policy.

`measurements.csv` is the compact comparison surface. The detailed
tables retain the underlying curves:

- `generator-taper.csv` plays each manual key alone through its 8' contact,
  which reaches exactly one wheel, and reports that wheel's level against the
  median of the generator together with the sideband a revolution away from
  the tone. The taper column is what a measured console replaces; the sideband
  column is the eccentricity, and at the current provisional depth it sits
  about 42 dB under the tone.
- `generator-leakage.csv` reports leakage against the number of keys held,
  measured at the frequencies of the compartment companions of the wheels
  being keyed. Leakage increases with the number of keys held. Check
  the level after a panic against the same note after a normal release.
- `key-click-response.csv` measures the attack at the factory bounce
  setting of 0.45. Tests also run with bounce disabled.
- `percussion-envelope.csv` records all four tablet combinations;
- `percussion-recovery.csv` records the peak of a strike against the gap since
  the last release, which is how fast detached playing loses the effect;
- `keying-contacts.csv` records, for each drawbar contact and three
  velocities, when it closes relative to the key, the energy in the first
  10 ms against the steady tone, and that steady level. Opening one drawbar at
  a time is what makes the same measurement possible on a console;
- `scanner-sidebands.csv` records carrier level in dBFS and the first three
  sideband pairs in dBc. One scanner revolution travels out to the ninth
  terminal and back, so the modulation is not a sinusoid and the pairs do not
  fall off like a single-tone vibrato. At V3 the carrier is close to its first
  Bessel null — the taps span the whole 0.85 ms ladder, which is about 2.7
  radians of phase at 1 kHz — so the sidebands stand above what remains of it.
- `scanner-line-response.csv` records the level a steady tone returns at, in
  five bands and over a whole number of rotor revolutions, for each of the six
  positions. It shows the ladder's own lowpass corner near 7 kHz and the
  residual level difference between the vibrato and chorus positions.
- `rotary-rotor-response.csv` records actual and target rotor speeds, in both
  hertz and rpm, through all three transitions: slow to fast, fast to slow and
  fast to a stop. Each one starts from a settled rotor, so the measured time is
  comparable with the figure a cabinet is specified by. At the middle of the
  acceleration control the horn crosses its 360 rpm range in 1.04 s and the
  drum its 300 rpm range in 2.64 s, the extra 40 ms being the delay before a
  switched mode reaches the motor.
- `pedal-spectrum.csv` records the eight contact frequencies and levels for
  isolated 16' and 8' registrations;
- `pedal-release.csv` records the first 100 ms after releasing the 16' low C.
  This end-to-end response includes the provisional L20 branch, matching
  transformer and console coupling network; it deliberately does not pretend
  that the measured tail belongs to one component in isolation.
- `expression-response.csv` records the swell-section capacitance, R34
  component corner and total gain through the clean console. Subtract the
  fully open reading at the same frequency to isolate the pedal response.
- `tone-control-response.csv` records gain relative to neutral at three
  frequencies for five control positions, isolating the post-V4B shelf.
- `console-distortion.csv` records the first four harmonics and total
  distortion of a 1 kHz tone through the console stages, for five drive
  settings at a quiet and a loud level. The second harmonic leading the third,
  and growing with the first power of level while the third grows with its
  square, is the signature of the single-ended stages; a reference console
  measured the same way is what would replace their provisional constants.
- `transformer-intermodulation.csv` drives the reduced magnetic model with
  523.3 Hz and 698.5 Hz and reports both their 175.2 Hz difference product and
  their 348.1 Hz third-order product.
- `transformer-calibration.csv` records, for each of T1, T2 and T3 and for
  three drive trims, the effective coefficients that unit receives, the
  coefficients the other two keep, and the products measured at the three
  documented levels.

## What the two intermodulation products mean

The reduced magnetic model is an odd nonlinearity: a linear input stage, a
symmetric saturation and a linear mix. An odd system produces no genuine
second-order product, so the model's own 175.2 Hz difference product is a
floor, not a signal. At C5/F5 the reading in that bin is dominated by window
leakage from the real fifth-order product at 3f_C - 2f_F = 172.9 Hz: doubling
the analysis window drops the 175.2 Hz reading by about 20 dB while 172.9 Hz
and 348.1 Hz stay put.

Fitting therefore uses the third-order product at 2f_C - f_F = 348.1 Hz, which
the model does produce (about -33 dBc at the baseline character) and which
grows monotonically with drive. The difference product is still reported for
both model and reference, because a real transformer with asymmetric hysteresis
does produce one: a reference capture whose difference product sits far above
the model's floor is evidence that the reduced model is missing the asymmetry,
not evidence of a mis-set coefficient.

These values describe the current model; they are regression baselines, not
claims about a particular historical console. A coefficient becomes calibrated
only when its probe is compared with a documented reference capture.

Levels must not be normalized before comparison. Align reference captures by
their first contact transient, preserve the recording gain, and record the
microphone angle and distance. Coefficients derived from a measurement belong
in a reviewed source file together with the measurement identifier, equipment
chain and fitting error.

Keep the sample rate at 48 kHz for baseline comparisons. Frequency error is
reported in cents, percussion decay as T60, scanner sidebands relative to the
measured carrier, and rotor transition times in seconds. When a model change is
intentional, compare both the scalar summary and the associated curve before
accepting a new baseline.

## Comparing reference captures

Reference WAV files use the same names as the generated scenarios. A directory
may contain only the scenarios available from a session; at least one must be
present. Copy `docs/REFERENCE_CAPTURE_TEMPLATE.txt` to
`reference-manifest.txt` in that directory and complete every required field.
Private measurements may say so in `rights`; they do not need to be committed
or redistributed.

Accepted captures are mono or stereo 48 kHz WAV files using PCM 16/24/32-bit
or IEEE float32 samples. The comparator intentionally rejects other sample
rates instead of silently resampling them, and rejects non-finite float data.

```text
cargo run --release -p rf-organ-lab -- compare \
  artifacts/calibration \
  path/to/reference-captures \
  artifacts/comparison
```

`capture-comparison.csv` aligns each pair at its first transient while keeping
the original amplitudes. It reports:

- reference-minus-model onset offset;
- absolute model and reference RMS levels;
- model-minus-reference level, peak and crest-factor deltas;
- correlation between 10 ms RMS envelopes;
- model and reference mid/side stereo width and their delta.

When isolated pedal captures are present, comparison also writes:

- `pedal-spectrum-comparison.csv`, with model/reference dBc and error for all
  eight physical harmonics;
- `pedal-fit-candidates.csv`, with relative gain multipliers for each resistor
  bus and a provisional L20 effective-cutoff starting point.

When a transformer dyad is present, its complete single-C, single-F and C+F
triplet is required at that level. `transformer-intermodulation-comparison.csv`
subtracts the two single-note powers from the dyad in each measured bin and
reports model/reference dBFS, dBc and error for both the difference and the
third-order product. Upper captures measure T2+T3, lower captures measure
T1+T3, and the injection captures measure T3 alone.

`transformer-fit-candidates.csv` turns those measurements into coefficients.
For each path it searches the drive trim whose model prediction best matches
the reference across the available levels, and reports the candidate trim, the
effective drive it implies, the RMS and worst residual, and a self-check: how
far the short fitting probe lands from the model's own four-second captures at
zero trim, which bounds how much of a residual belongs to the probe rather than
to the reference.

The order is deliberate. T3 is fitted first, and only from injection captures.
T2 and T1 are then fitted from the upper and lower captures with T3 held at
that value. Without an injection triplet the manual paths stay
`underdetermined-requires-t3-injection` and no number is produced: two combined
paths cannot separate three transformers. Only the drive trim is searched; the
memory coefficient barely moves these products and stays where the character
control puts it until a measurement that separates it exists.

A synthetic reference set with known coefficients validates the chain:

```text
cargo run --release -p rf-organ-lab -- render artifacts/synthetic \
  --transformer-drive-trims 0.10,-0.15,0.20
cargo run --release -p rf-organ-lab -- compare \
  artifacts/calibration artifacts/synthetic artifacts/fit-check
```

recovers T1 = 0.100, T2 = -0.150 and T3 = 0.200 with residuals below 0.01 dB.
The flag exists for exactly this check; the calibration render uses no trim,
and the value used is recorded in `manifest.txt`.

Bus candidates are normalized to an unaffected anchor inside the same
registration, so recording gain cancels out. They are fitting aids rather than
replacement resistor values. The L20 candidate uses the noise-corrected
end-to-end key-off response and must be reviewed jointly with the matching
transformer and console coupling network.

Every comparison writes `reference-quality.csv`. It checks capture duration,
clipped samples, pre-onset noise and steady-state SNR, note-on/note-off timing,
and early/late tuning drift for the isolated pedal registrations. A failing
pedal capture remains visible in the comparison reports but is barred from
`pedal-fit-candidates.csv`; warnings remain eligible and are tagged in each
candidate row.

The current gates fail captures below 3.2 seconds, with any sample at or above
0.9999 full scale, SNR below 20 dB, event timing more than 100 ms from the
protocol, tuning more than 50 cents away, or pedal drift above 5 cents.
Warnings begin at 40 dB SNR, 20 ms event error, 10 cents absolute tuning or
1 cent drift.

The three pedal captures use low C (MIDI 24), begin at 250 ms, release at
3 seconds and leave all other drawbars closed. Files `07`, `08` and `09` select
16' only, 8' only and both drawbars respectively. Match that protocol when
recording a reference console.

## Transformer reference protocol

Files `10` through `27` use only the 8' drawbar and MIDI C5/F5 (72/77). Each
triplet is single C, single F and the C+F dyad. Record the three triplets of
the upper manual first, then the three of the lower manual. The three levels
are 8' drawbar positions 4, 6 and 8, one 6 dB step apart:

| files | manual | level | 8' drawbar |
| --- | --- | --- | --- |
| 10-12 | upper | low | 4 |
| 13-15 | upper | nominal | 6 |
| 16-18 | upper | high | 8 |
| 19-21 | lower | low | 4 |
| 22-24 | lower | nominal | 6 |
| 25-27 | lower | high | 8 |

Begin at 250 ms, hold for at least 2.5 seconds, release at 3 seconds and
capture four seconds total. Use full expression, Normal volume,
maximum-bandwidth AO-28 tone, and disable percussion, vibrato and rotary
rotation. Preserve one recording gain across all eighteen files and do not
normalize them: the drawbar step is the measured quantity.

Files `28` through `36` are the optional T3 injection grid, three triplets at
injected levels one 6 dB step apart. They are the only captures that separate
T3 from T1 and T2. The model renders them as the two tones through the output
transformer alone at 0.045, 0.09 and 0.18 full scale, gated like a keyed note
with a 5 ms ramp.

**Bench work, qualified technicians only.** Injecting a signal ahead of T3 and
recording the documented G-G output requires opening a powered AO-28, which
contains hazardous voltages. It must be done only by a qualified tube-equipment
technician, only through a correctly rated isolated differential interface, and
the injected level in volts must be recorded in the manifest `notes` field: the
fit maps a level to a coefficient, so an undocumented injection level makes the
candidate meaningless. Do not defeat the console's grounding or attach ordinary
audio equipment to internal terminals. Microphone captures of files `10`
through `27` remain useful for end-to-end comparison but cannot isolate
T1/T2/T3 from the cabinet and room.

An RF-Organ-generated calibration directory may be used as the reference for a
self-check without an external manifest. Comparing a directory with itself must
yield zero deltas and envelope correlation 1.0 for all thirty-seven WAV files,
and every fit candidate must come back at a zero trim.

## Percussion reference protocol

Files `37` through `40` record percussion on the upper manual with drawbars
888 and nothing else out, the third harmonic selected, middle C (MIDI 60),
contact at 250 ms and release at 3 seconds. The four files are Normal/Fast,
Normal/Slow, Soft/Fast and Soft/Slow, and they must share one recording gain:
the level difference between a Normal and a Soft file is itself the
measurement of the documented drawbar cut.

The 888 registration leaves the 2 2/3' bus empty, so the third-harmonic strike
stands alone in the spectrum at the generator frequency of that bus and its
decay can be read directly. `percussion-comparison.csv` reports, for model and
reference, the steady drawbar level at the fundamental, the strike level
against it in dBc, and the decay time. The decay is fitted between 5 and 25 dB
below the peak and extrapolated to 60 dB, because a real capture rarely has
60 dB of clean decay; what sits in the bin once the strike has gone is
subtracted in power first, so a leaky generator or a noisy room does not stop
the fit.

`percussion-fit-candidates.csv` needs no search: the decay time, the strike
level and the drawbar cut are exactly what the measurement produces, so the
reference value is the candidate. The drawbar cut it reports is the end-to-end
one, measured through the matching transformer and console, and comes out
slightly under the 6 dB the tablet takes at the manual.

## Dry console calibration

Use the release lab from the repository root. Neither command opens a
device. The first exercise bypasses scanner and cabinet. The second
checks both levels before proposing replacements for the taper tables.

```sh
cargo run --locked --release -p rf-organ-lab -- dry-console target/dry
cargo run --locked --release -p rf-organ-lab -- wheel-levels target/wheels
```

### Reference and limits

[Marc Michalzik, Das Hammond-Technikhandbuch Teil 2, Fig. 174](https://www.bymm.de/documents/00/Hammond_Technikhandbuch_Teil2_V2_20.pdf#page=155)
shows the A-to-G response of B-3 #74763 at 50 mV RMS, pedal fully closed
and fully open. The cursor gives a difference of 39.432 dB at 1016.05 Hz.
The other targets are approximate readings from the plotted traces.
Use the precision in the CSV to reproduce differences between software
builds. The graph cannot resolve hundredths of a decibel.

The digital proxy uses V4A through V3B followed by T3. Set bass and
tone neutral, console drive 0.32, transformer drive 0.38, hysteresis 0.32
and expression character 0.55. The physical measurement includes other
components and cannot identify the individual stages. The preamp fit
covers 20 Hz to 10 kHz at 48 kHz. Its placement and extrapolation above
that band are provisional.

- `preamp-levels.csv` sweeps 5 to 80 mV RMS using one level convention.
  Section 21.3 reports typical distortion around 1% at 40 mV RMS, with
  about 1.3% in one measurement. The lab solves for the digital peak
  producing 1% at 1 kHz with the pedal open, summing H2 through H20.
  This gives 0.05324 peak. It defines the horizontal scale for the
  bench. It cannot validate the distortion curve, absolute conversion
  to volts or bias of individual valves. The plugin keeps its gain
  controls. No laboratory conversion runs in the audio callback.
- `swell.csv` measures the fully open response relative to 1 kHz and
  each position relative to fully open at the same frequency. Each
  sinusoid settles for 250 ms before a 250 ms Hann projection. At the
  cursor the model gives −39.26 dB. The five check frequencies have
  RMS deviations of 0.38 dB open and 0.66 dB for heel relative to toe.
  The latter peaks at 1.32 dB at 5 kHz. These checks reuse the same
  graph. A second session and a continuous pedal recording remain due.
  A separate regression checks rising output at 17 positions per tone.
- For the heel fit use 20, 50, 100, 200, 1016.05 and 10000 Hz. The two
  low sections share a pole at 54 Hz and a combined bass gain of 0.52525.
  The mid and treble asymptotes are 0.00858 and 0.02695. The high shelf
  pole is at 8300 Hz. These numbers are for character 0.55. Gains
  interpolate from the floor toward unity with the existing provisional
  travel curve. Character zero preserves a linear control and silence at
  zero. Use output level zero for a mute independent of expression.
- At the toe the existing DC blocker is followed by a 45 Hz high-pass
  and a 12500 Hz shelf with a 10% direct share. This captures the
  additional bass attenuation and avoids removing the key attack.
  The 8-foot taper regression now measures the clean preamp separately
  at each carrier. The key-click test keeps its original 15 dB minimum.

### Generator and chords

The busbar measurements include the preamp. Recalculate both `TAPER`
and `KEY_TAPER` after response changes using `wheel-levels`, rebuild
and run it again. The first pass proposes tables for the new response
and reports measurements of the current tables. The second checks the
tables actually shipped. The 91 busbar levels reproduce the median by
construction. The independent path through 79 key contacts still differs
by 2.23 dB RMS with 43 inside the published ranges. These contacts have
not been used to correct the residuals, although some source instruments
overlap with the impedance data.

`key-residuals.csv` varies one impedance at a time while holding the
centering and wire fixed. Only 31 of 79 ranges span zero error. Terminal
48 has a 24 ohm wire and 29.704 ohm median source. Its −4.09 dB residual
becomes −1.09 dB even at 85.64 ohms. Preserve this discrepancy for
measurements through another contact and on another instrument.

`shared-load.csv` compares the RMS of the two manuals played together
against the aligned sum of separate renders. In the linear engine
there is no shared-source loss. With drive, MIDI 60 on upper 8-foot and
48 on lower 4-foot give −0.22 dB. Changing the lower note to 55 gives
−0.07 dB. The two-wire column is a hypothetical resistive source feeding
two parallel branches. It omits additional contacts and reactive loads.
It predicts −2.82 dB on the shared pair. This is a testable hypothesis
only. No automatic attenuation has been added. Match input levels on a
real console before inferring source loading from output compression.

### Percussion recovery

`recharge.csv` fixes the second strike at three seconds and moves the
first release, keeping generator phase identical across ten gaps. Use
the first 50 ms peak relative to the 1600 ms gap. Both third/fast on C4
and second/slow on G4 give −14.51, −4.95 and −0.31 dB after 25, 100
and 400 ms. The earlier render probe varies generator phase. Its results
are useful for comparison but include that variation.

[Chapter 18](https://www.bymm.de/documents/00/Hammond_Technikhandbuch_Teil2_V2_20.pdf#page=142)
estimates visible decay against a held tone. The 0.6 and 1.8 second
figures describe neither a measured T60 nor capacitor recharge. Keep
the provisional recharge time until repeated strikes with known release
gaps and a separate legato control can be compared.

## Expression reference protocol

Files `41` through `45` park the swell pedal at five documented positions —
one eighth, one quarter, one half, three quarters and fully open — with every
upper drawbar out and two keys held two octaves apart, C3 and C6. That
registration puts energy on the 16' bus of the low key and on the 8' and 1'
buses of the high one, so one capture can be read at a low, a middle and a
high frequency. All five share a recording gain, and every reading is relative
to the fully open capture, so the gain of the session cancels.

`expression-comparison.csv` reports each band at each position for model and
reference. `console-fit-candidates.csv` then fits the one coefficient the
model exposes for this network: how much of the pedal's attenuation the middle
band takes compared with the ends.

That fit is biased and says so. The estimator evaluates the console
electronics alone, while a capture also carries the matching and output
transformers, whose compression moves with level and therefore with the pedal.
The comparator fits the model's own captures first, where the answer is known,
and reports the offset as `estimator_bias` before taking it back off the
reference fit. Comparing a directory with itself returns the model's own
coefficient exactly, with the bias visible beside it — presently -0.12, which
is how much the transformers move the answer.

## Cabinet calibration

Run the six repeatable diagnostics at 48 kHz with the release lab.

```text
cargo run --locked --release -p rf-organ-lab -- leslie artifacts/leslie
```

### Amplifier and gain

For 0.53.3-dev.3 the dry 888 phrase at full expression reaches 0.20263
peak at cabinet input, after removing the lab's 0.72 output multiplier.
Drive 0.5 maps that peak to a nominal 25 V grid swing at 123.3775 V per
engine unit. This is a chosen operating point. The filters and soft knee
still affect the output. At this setting the peak gain in
`leslie-amp.csv` is −1.50 dB. The quiet-tone gain recovers to within
one third of its initial shortfall in 20 ms, measured in 2 ms windows
after clearing the loud burst from both FIR histories. The RC time
constant in the circuit remains 22 ms.

`leslie-bandwidth.csv` tests a 0.2 peak sine at 5.5 kHz and two chords
at drives 0.5 and 1. The upper registration uses 000 008 888 and MIDI
76, 80, 83. The dense registration uses all nine drawbars at eight and
MIDI 41, 48, 53, 57, 60, 63, 67, 74. Both paths start with the same
192 kHz console render. The lab applies an independent 257-tap, 22 kHz
Blackman-windowed sinc decimator before the host-rate amplifier and
after the reference amplifier. It aligns the real-time FIR latency and
compares the middle 250 ms of each half-second chord.

| Probe at 48 kHz | 203e3af half drive | New half drive | 203e3af full drive | New full drive |
| --- | ---: | ---: | ---: | ---: |
| 9.5 kHz spur relative to sine (dBc) | −54.35 | −105.69 | −27.15 | −84.76 |
| Upper chord RMS residual (dB) | −29.65 | −66.04 | −29.13 | −47.80 |
| Dense chord RMS residual (dB) | −41.55 | −71.93 | −38.06 | −57.22 |

The 9.5 kHz bin catches the folded seventh harmonic. The chord error
includes amplitude, filtering, phase and nonlinear differences against
each build's own high-rate circuit. These figures quantify numerical
agreement and cannot establish similarity to a physical amplifier.

### Radiation, motion and mono playback

- `leslie-directivity.csv` freezes each rotor at four angles after
  spinning up. It reports the actual angles, with reflections disabled,
  minimum drive and isolated horn, drum and stationary spill. At 800 Hz
  facing forward, horn and drum gains are −4.00 and −3.74 dB. At 5 kHz
  the horn falls 12.76 dB from front to back. These values include the
  crossover and pickup geometry. The coincident omni pair is 1.2 m
  from the pivot. The [122A recording study](https://kronland.fr/wp-content/uploads/2008/06/Perceptual-Simulation-of-Moving-Sources.pdf#page=5)
  informed the distance choice. Cabinet and pivot distances differ.
- `leslie-reversal.csv` records both speeds every 10 ms. The command
  returns to Chorale 1.3 s into acceleration at 400 and 185.35 rpm.
  Both rotors are back at 48 and 40 rpm when Brake starts at 3.5 s.
- `leslie-stereo.csv` compares the default array with two front omni
  pairs at 1.2 m and 30 cm spacing, each at 82% and 100% wet. The
  scenes vary capsule pattern and spacing as well as distance. Use the
  888 phrase and two-second versions of both chords. Compare (L+R)/2
  power to mean channel power overall and in three bands using 4096-point
  Hann windows with 50% overlap. At 82% wet with the default array in
  Tremolo, 888 loses 0.008 dB overall versus 0.89 dB on the upper chord.
  The latter loses 2.67 dB from 2.4 to 10 kHz. Overall correlation can
  hide cancellation in a quieter band.
- `leslie-switching.csv` measures a continuous 1 kHz sine in 1 ms
  windows during Off, Brake and Off. At 100% wet, the settled Brake
  gain is −4.07 dB at this angle. Off returns to unity within 5 ms.
  The final column measures the largest adjacent mono step relative to
  the input peak, including the normal slope of the sine.

For physical calibration, retain raw gain, angles and microphone geometry
along with matched console and cabinet takes. The speaker impedance,
driver responses and motor curves still need measurements on the same
cabinet. Keep a separate performance for validation.

## Rotary geometry protocol

`rotary-doppler.csv` and the `doppler-` and `arrival-` rows of
`measurements.csv` come from a probe that feeds one steady tone into the
cabinet, demodulates each output channel against that tone, and reads the
pitch deviation off the drift of the resulting phase. It reports, for each
rotor, the deviation it measured and the deviation the geometry predicts: the
exact one, from differentiating the path length around a full turn, and the
far-field one, which is the tangential speed of the mouth over the speed of
sound. The difference between the two channels' phases, at a known carrier, is
how much longer the sound took to reach one microphone than the other.

The drum is the clean test, because it reaches the microphones through a gain
and nothing else. At the default placement - a cardioid pair 35 cm out and
30 cm apart - it measures 21.06 cents up and 20.96 down against a predicted
21.70, and an arrival span of 539 microseconds against a predicted 551: a
shortfall of under a cent, which is the tenth of a rotation the deviation is
averaged over plus the delay line's linear interpolation. The prediction
itself was checked against an independent calculation of the same integral.

The horn measures 39.9 up and 53.0 down against the same predicted 38.5. The
excess and the lopsidedness are not the path; they are the tone shelf that
turns with the horn. Weighting a signal's low and high halves differently is a
shelving filter, and moving those weights as the rotor turns moves its phase,
which reads as pitch. It is not wrong for a horn to do this - a real one is
brighter on axis, and that colour has to be minimum-phase - but the weights
themselves are invented, so the size of the effect means nothing yet. It grows
as the microphones come closer, because the angle they see the mouth through
swings harder. What the
probe establishes is that the underlying deviation is the geometry's, and that
anything on top of it is the shaping's.

To measure a real cabinet against this, put a spaced pair at a measured
distance in front of it, play a steady tone well above 800 Hz for the horn and
well below it for the drum, and report peak deviation in cents. The radii are
the quantity to solve for: a horn whose mouth turns at radius r sweeps
1200*log2(1 + r*omega/c) cents at angular speed omega.

## Rotor stop protocol

`rotary-stop-angle.csv` and the `stop-` rows of `measurements.csv` come from
stopping the cabinet at six aimed angles, from both running speeds, and
reading where each rotor came to rest against where it was sent. The worst
error is 0.03 degrees, and a stop from the fast speed takes 2.44 seconds,
which is the drum's documented brake time plus the documented relay delay.

From the slow speed the same stops take between 0.32 and 1.99 seconds, and
that spread is the point rather than a defect. The deceleration is shaped, not
rated: the speed still falls from where it was to nothing, but along a curve
whose area is the angle that lands the mouth where it was asked to stop. The
shape can cover between a third and two thirds of what a rotor at that speed
would cover in that time, which from the fast speed is always enough to
absorb up to half a turn of adjustment. From the slow speed the rotor is only
covering a thirtieth of a turn while it stops, so an angle most of a turn away
cannot fit, and the only honest choice left is to take longer. Hammond
documents the brake time as the time to stop from the fast speed, so that is
where it is held exactly.

To measure a real cabinet against this, stop it repeatedly from each speed
with the angle set to the same value and photograph or mark where the horn
ends up. What matters is the spread across repetitions, not the absolute
angle, since zero here means the mouth facing the microphones.

## Woofer and capsule protocol

The `sweep-depth-`, `proximity-` and `capsule-` rows of `measurements.csv`
separate what the woofer does from what the capsules do.

A 200 Hz tone through a cabinet at tremolo sweeps 13.7 dB with the woofer
silent and 5.1 dB with it fully open. That direction is the whole point: the
woofer's bass never enters a rotor, so adding it adds a steady sound to a
moving one and the sweep gets shallower. A model that deepened it would have
the woofer inside the drum.

Moving the pair from 150 cm to 15 cm raises a 50 Hz tone by 13.3 dB with an
omnidirectional capsule and 2.5 dB more than that with a figure of eight. The
first figure is geometry - a stopped mouth ends up almost against the capsule -
and the second is the proximity effect, which is why it is derived from the
distance and the pattern rather than dialled in. It is bounded, and that bound
is provisional: a real capsule rolls off below its proximity rise and this one
simply stops rising.

A dynamic capsule reads 2.0 dB below a condenser at 10 kHz and 0.8 dB above it
at 4 kHz. Both numbers are provisional and describe no particular microphone.
To measure this properly you would need to know which two Hammond modelled.

## Percussion touch protocol

The `percussion-touch-` rows of `measurements.csv` press one key at four
velocities and report each peak against the briskest. The model currently
gives 0.00, 0.03, 0.05 and 0.03 dB, which is to say almost nothing, and the
reason is worth reading rather than fixing by hand.

The supply is discharged by the first contact the key touches and the tone is
heard through the harmonic buses' contacts, so what a press loses is the time
between those two. This model's widest spread is eight milliseconds and the
slow decay is about a second, so eight milliseconds costs 0.05 dB - the
arithmetic agrees with the measurement, and both agree that the contact spread
is the thing that is too narrow.

Hammond describes a press slow enough to hear "only the end of the decay or no
sound", which at that decay needs hundreds of milliseconds between the first
contact and the harmonic bus - and the same manual's contact page publishes a
delay control with a ceiling of 725.6 ms, which is where those hundreds of
milliseconds come from. The `percussion-delay-` rows wind that delay in and
report -3.5, -9.4 and -15.3 dB at a quarter, a half and all of it. The last is
the sentence about a slow press, measured.

So this is an independent handle on the contact spread: record a console at
several touches, read the percussion peak against the briskest, and the delay
that explains the curve is the delay. It costs a recording rather than access
to the keyboard action study that sits behind a paywall.

## Preset panel

`preset-panel-response.csv` plays one note under each of the nine preset keys
of each manual and reads the level of all nine buses, against the same note
played with every drawbar out. Dividing by that reference takes each wheel's
own level out of the answer, so what is left is the ratio the printed digits
ask for.

| manual | worst error on a drawn wire | loudest pushed-in wire |
| --- | --- | --- |
| upper | 0.000053 dB | -114.90 dB |
| lower | 0.000094 dB | -114.90 dB |

That is eighty-one wires per manual, each arriving at the level its digit
stands for to within a ten-thousandth of a decibel, and every wire the panel
does not reach absent rather than quiet.

This is a wiring check and not a calibration. The digits themselves are
documented rather than measured - the service manual names the booklet they
are printed in instead of reproducing it - so what can be verified here is
that the table reaches the audio unchanged, which is exactly what it verifies.
Measuring the digits would mean recording a console whose panel is known not
to have been rewired since it left the factory, and the panel is the one part
of the instrument the manual invites the owner to change.

## Preset and adjust keys

`registration-response.csv` presses each of the modelled reverse-colour keys
with a different registration on each adjust key, so that each group's tone is
a frequency the other cannot produce. What it reports is how much of the other
group is present, which under a key wired to one group is none of it.

| key | own tone | other group | other over own |
| --- | --- | --- | --- |
| cancel | silence | silence | -300 dB |
| A# adjust | -25.21 dBFS | -191.24 dBFS | -166.04 dB |
| B adjust | -25.20 dBFS | -192.99 dBFS | -167.79 dB |

These are not fits. The cancel row is the model's silence floor, which is what
"no circuit can be completed" has to produce, and the two adjust rows are
numerical noise: the other group is not attenuated, it is not connected.

`switch-held` presses the A# key, holds a note, and presses B halfway through
without lifting it. The B group's tone rises 140.7 dB across the switch, which
is the difference between absent and present. The adjust key is in series with
the busbars, so this is the behaviour rather than a courtesy.

The percussion rows took two attempts. Comparing the two keys directly, with
the percussion on under both, reported 2.42 dB - the percussion is a fraction
of a peak that is mostly the tone at 888, so most of what it adds does not
show up in a peak. Rendering each key twice, with the percussion switched on
and off, asks the question that was meant: what does the tablet do under this
key?

| key | percussion on | percussion off | what the tablet did |
| --- | --- | --- | --- |
| B adjust | -19.32 dBFS | -15.74 dBFS | -3.58 dB |
| A# adjust | -15.74 dBFS | -15.74 dBFS | 0.00 dB |

Under the A# key the answer is an exact zero, and that exactness is the point:
the tablet is not made quiet under the wrong key, it is out of circuit. Under
the B key the tablet costs 3.58 dB on balance, which is the six decibels the
Normal volume takes out of the drawbars less what the percussion itself adds
back at the onset.

## Key click

`key-click-response.csv` keys one note at four settings of the click control
and reports the arrival against the tone that follows it. The model gives
-0.88, -0.19, 5.68 and 20.99 dB, which is the curve the XK-7 manual describes:
at zero the arrival is no louder than the tone's own motion, and at the top it
is plainly a click.

Two measurements were wrong before this one was right, and both were wrong in
ways worth keeping written down.

The first read spectral bands at 7, 9 and 11 kHz, on the reasoning that a step
has energy up there and a ramp does not. It reported the gentle arrival as the
louder one. That is not a bug in the model: a four millisecond ramp applied to
a tone is an amplitude modulation, and modulating a tone splatters it further
than the leftover energy of a step amounts to that far up. A band above the
signal measures whatever is loudest in the band, which need not be the thing
being asked about.

The second measured the jump from one sample to the next, which is the right
quantity - a tone's own jump is bounded by its frequency, and a contact
arriving adds the whole of whatever the wheel was at - but keyed the note on
the first rendered sample. A discontinuity needs something before it to be
discontinuous with. The probe now renders five milliseconds of silence first,
and the same estimator then reports the same event at both ends of the
control.

So what the table above is, is the largest sample-to-sample jump in the first
ten milliseconds, against the largest jump in the settled tone a quarter of a
second later. Both ends of the control are documented; the ten milliseconds
the gentle end takes is not, and is provisional.

## Vibrato line protocol

`scanner-line-cutoff.csv` reads the line's gain at four frequencies at each of
the five supported rates. Three are inside the band the organ uses and the
fourth is the corner the components put at 7117.6 Hz, which is derived and not
fitted: a constant-k section of 500 mH and 4 nF turns over at one over pi root
LC.

The old host-rate-only integration moved the corner by 4.78 dB and
5 kHz by 6.06 dB. Prewarping just the corner moved the vibrato sideband
by 8.7 dB. The current solver subdivides the interval into the nearest
whole number of steps to 192 kHz, bounded to 1–6. It interpolates the
input linearly, solves the ladder and reads one output per host frame.
It adds no buffering. At 32, 44.1, 48, 96 and 192 kHz the maximum
V1 spread over the four probe bands is 1.01 dB, rounded up. The
regression limit is 1.2 dB. The rate sweep checks C3 and V3 separately.

The series return affects carrier strength. With the 1 kHz probe at
48 kHz, lower first sidebands for V1–V3 are −8.40, −0.37 and +19.01 dBc.
C1–C3 give −19.75, −15.72 and −14.29 dBc. These distinguish the two
circuits and do not establish a match to a particular B-3.

For an octave check, use a fresh scanner for each sine and position at
48 kHz. Start the unit sine 100 ms before the measurement with phase
zero at the start of the window. Project two seconds of output through
a periodic Hann window onto the carrier and the tones 6.9 Hz either
side of it. Divide each amplitude by half the window sum. Bypass
returns a carrier at 0 dB. The table gives the lower sideband relative
to the carrier in dBc. The upper sideband is within 0.02 dB of it.

| Input Hz | V3 | C3 | C3 before the change (bcfbbd1) |
|---:|---:|---:|---:|
| 110 | −18.04 | −28.92 | −18.04 |
| 220 | −12.52 | −23.91 | −12.51 |
| 440 | −4.45 | −17.16 | −4.45 |
| 880 | +12.91 | −12.33 | +12.97 |
| 1760 | −6.42 | −24.83 | −6.09 |
| 3520 | +11.11 | −20.63 | +8.47 |

At 880 Hz the C3 carrier moved from −18.74 to −3.69 dB relative to
the input. Both carrier and sideband strength contribute to the
ratio. Compare them separately when console recordings are available.

Run `cargo run --release -p rf-organ-lab --example realism_audit` to
repeat the [baseline probes](REALISM_AUDIT.md). Check bypass silence,
the V/C transient, identical same-key percussion after reset, and a null
leakage difference. Ignore the amp alias and source-loading numbers for
this change. They belong to separate calibration work.

## Transformer order protocol

The `difference-product` and `third-order-product` rows of `measurements.csv`
report both intermodulation orders at five characters. At the baseline they
come to -44.8 and -33.5 dBc: the symmetric saturation leads and the core's
lean sits about eleven decibels under it.

Only the spacing is a claim. Both products rise together with drive, so a
bench that measures them on a real transformer at two levels pins the lean
without having to match absolute levels: it is the distance between the orders
that the asymmetry sets, and the drive character that sets how far up the pair
sits. A test holds the ordering at three characters - second present, second
under third, and not so far under that the core is effectively symmetric.

The fit still works on the third-order product. It is the dominant and better
conditioned of the two, and moving it to the second would trade a measurement
that works for one that is eleven decibels quieter.

## Console stage protocol

`console-injection-*.wav` are three bench signals: a 1 kHz tone at a quarter
of full scale into the preamplifier's own input, with the tone control flat
and the pedal wide open, at no drive, at the baseline drive and hard. Play the
same tone into a real AO-28 at its input, record its output, and
`rf-organ-lab compare` writes `console-stage-comparison.csv` and
`console-stage-candidates.csv`.

The fit searches for the stage character whose second harmonic matches the
reference, by rendering the injection at each candidate and comparing - the
model is the only thing that knows what a character does, so the fit asks it
rather than inverting a formula that could drift away from the engine. The
model against itself returns 1.000000 with 0.000000 dB of error, and a
character the model is not using comes back out of the fit to within 0.05,
which is the check that matters: an identity alone would also pass for a fit
that always answered with the model's own value.

The clean injection is in the comparison and out of the fit. A stage with no
drive has no curve to be lopsided about, so it says nothing about asymmetry
and would only pull the fit toward noise.

Telling V4A, V4B and V3B apart needs a reading taken at each. A tone into the
input passes through all three and comes out once, so
`console-stage-v4a-*.wav` and its two companions inject at one stage's grid and
read at its plate, at the baseline drive and hard. Do the same on a real
AO-28 - the tone into that stage's grid, the probe on its plate - and the fit
gives that stage a trim off the shared character.

The model's own stage injections read -32.0, -39.2 and -49.6 dBc at the
baseline, which is the three asymmetries falling stage by stage as the
provisional constants have them. Fitting those back returns no trim at all on
any stage, and a trim the model is not using comes back within 0.05 on the
stage it was put in while the other two stay at zero. That last part is what
injecting per stage buys: a reading taken at the output would have smeared one
stage's trim across all three.

Stages with no injection in the reference say so rather than being fitted from
the chain.

## Taper protocol

`generator-taper-sweep.wav` holds every key of the upper manual in turn on the
eight foot alone, 200 ms each with 50 ms of silence after it, with everything
that could colour one key differently from another switched off. Record a
console playing the same thing and `rf-organ-lab compare` writes
`taper-comparison.csv` and `taper-fit-candidates.csv`: one line per wheel, the
level to put in `crates/rf-organ-dsp/src/taper.rs`, and a status saying
whether that wheel was readable at all.

The fit divides the reference by the model rather than by a flat line. That is
the whole of its correctness: the transformers, the tube stages and the tone
control colour every wheel too, and they are already in the model's reading,
so dividing them out is what leaves the generator. A test renders the sweep,
fits it against itself, and requires every wheel to come back at 1.000000 -
if the fit returned the console's frequency response instead, that test would
fail, and the table would have quietly acquired the whole signal chain.

Wheels the sweep cannot reach are left alone rather than guessed: the eight
foot covers the wheels the manual's keys name and no others, and the candidate
file says so per wheel. Wheels that read more than 12 dB above or 20 dB below
the middle of the sweep are refused, because a generator that far out needs a
service call rather than a table entry.

## Leakage protocol

The `leakage-` rows of `measurements.csv` play one, two, four and eight notes
and report, for each, the companions' level against the played wheels' own:
-28.2, -26.8, -24.5 and -21.0 dBc. What matters is that those four differ.
Leakage that merely followed the notes would keep the same level against them
and the four would be one number, which is what this reported before the rate
existed.

A real console gives this up easily. Play one note, record; play eight,
record; measure each compartment companion against the wheel that keyed it.
The difference between the two chords is the rate, and it is the only quantity
here that is not already provisional - the steepness RF-Organ uses was chosen
to sit in the middle of its control.

## Drive protocol

`drive-wobble.csv` and the `wobble-` rows of `measurements.csv` hold two notes
an octave and a half apart, demodulate each against its own wheel's frequency,
and read the pitch off the drift of the resulting phase. With the drive held
perfectly steady the estimator reports 0.04 cents of movement, which is its
own noise; with the drive as modelled it reports 2.90 cents on the lower note
and 2.86 on the upper. The shaft's own state goes through the same three poles
and the same block average and comes to 2.86, so what reaches the audio is
what the mechanism says it did, to within a percent and a half. Comparing
them any other way is a trap: an estimator narrow enough to be quiet reads
the once-per-revolution part away, and the missing part then looks like a
fault in the model rather than in the ruler.

That those two agree is the measurement that matters. A generator whose wheels
drifted on their own could produce any amount of wobble on each note
independently; one whose wheels are geared to a single shaft has to move them
in the same proportion at the same moment. The two tracks correlate at 0.9998.
The amount is provisional. The togetherness is the documented structure, and
it is what a real generator should be checked against: record two widely
spaced notes at once and correlate their pitch tracks, rather than measuring
either alone.

## Supply protocol

The `fifty-hertz-` and `supply-ratio` rows of `measurements.csv` settle the
cabinet on each supply and read the speeds off it. On 50 Hz the horn runs
333.3 rpm fast and 33.3 slow against its rated 400 and 40, and the drum 283.3
against 340: a ratio of 0.8333 for both, which is 50 over 60 and nothing else.
There is no fitting here and no measurement to compare against, because there
is nothing provisional in it - a synchronous motor's shaft speed is the
supply's frequency over its pole pairs, and the ratio follows.

What is worth measuring on a real cabinet is the part this does not claim:
whether a given cabinet was re-belted for its market, and what its motors
actually reach under load, which is not exactly the synchronous speed.

## Sample rate and cost

Every other probe in this document runs at 48 kHz. The sweep checks that the
engine means the same thing at the rest of the supported range:

```text
cargo run --release -p rf-organ-lab -- sweep artifacts/sweep
```

`sample-rate-invariance.csv` measures one quantity per subsystem — generator
tuning, chord level, percussion T60, V3 and C3 sidebands, horn rate and 63%
transition, expression and tone gain, transformer third-order product and pedal
key-off time — at 32, 44.1, 48, 96 and 192 kHz, and reports the worst deviation
from the 48 kHz column against a per-quantity tolerance. A quantity that drifts
with the rate is a coefficient written in samples where it belongs in seconds or
hertz, so the command exits non-zero and names it. At 0.16.0 all eleven hold:
the largest deviations are 10 ms on the percussion T60, which is one analysis
window, and 0.05 dBc on the scanner sideband, which the LC ladder reproduces at
every rate.

`performance.csv` walks five loads at each rate, each adding one subsystem to
the one before it — an idle generator, then thirteen keys held across both
manuals and the pedals, then percussion, then both manuals switched into the
vibrato line, then the rotary cabinet — and reports the real-time factor, the
cost per sample and what each subsystem adds. Subtracting one row from the
previous one is what makes it a guide for where optimisation is worth
spending.

The first breakdown paid for itself immediately. The idle generator cost
2058 ns per sample, three quarters of a fully engaged console, and it cost the
same at every sample rate — the mark of work that does not depend on the audio.
It was the contact scan: 549 manual contacts, 549 more on the lower manual and
200 on the pedals, all ticked every sample whether or not anything was
happening to them. Keys now drop out of the scan once their contacts settle,
which is exact because a settled contact's gate already sits where its key put
it. Idle fell to 612 ns per sample and the fully engaged console went from
7.4x to 19.1x real time at 48 kHz, and from 1.8x to 4.3x at 192 kHz, with the
whole calibration suite rendering byte for byte identically.

Solving the vibrato ladder directly rather than through a truncated transition
later took it from 359 to 230 ns per sample at 48 kHz, and from 510 to 224 at
192 kHz, where the cost of an exact solve does not grow with the rate. The
scanner's measured sidebands moved by a thousandth of a decibel, which is what
replacing an approximation with the thing it approximated should look like.

Placing the microphones geometrically in 0.24.0 left the cost where it was:
the rotary load adds under 20 ns per sample at every rate, because a path
length is four multiplications and a reciprocal square root with no division
in it.

Those numbers describe one machine and one build; they are a regression signal,
not a specification.

The full survey is also available as
`cargo test --release -p rf-organ-lab -- --ignored`. Ordinary test runs keep the
cheap half of it, which covers the console stages without rendering the
generator.

The generated `artifacts/` directory is intentionally ignored by Git. Curated
measurement data should only enter the repository with clear redistribution
rights and provenance in `THIRD_PARTY_NOTICES.md`.
