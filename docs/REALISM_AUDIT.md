# RF-Organ realism audit

**Baseline** · 0.53.3-dev.1 · Git `9eecef4` · native Rust release build on Windows · 48 kHz unless specified.

## Decision

Keep the generator, contact topology, two manuals, pedalboard, signal routing and separate rotor geometry. Fix the attack, reset and scanner defects before tuning presets. Reconstruct the chorus return, then calibrate the dry console and the rotating cabinet independently. A higher drive setting would conceal errors in how the notes combine.

The reference instrument is a stock electromechanical B-3 with a 122 cabinet. The Stage 4 is a second performance reference. Its published behavior identifies useful listening tests. Its transfer functions, oscillator details and internal signal levels are unknown. There are **no matched hardware recordings** in this comparison. No listening score or percentage of authenticity follows from these tests.

### Reading the evidence

- **Reproduced** means a deterministic test on RF-Organ. Unless explicitly labeled, the result describes this engine alone.
- **Measured comparison** uses published physical measurements reduced in this repository. Several readings come from related consoles or repeated sessions on one instrument.
- **Documented** refers to the original service manual, a manufacturer specification or a paper. **Hypothesis** identifies the test still needed.
- [Provenance](PROVENANCE.md) tracks 133 constants, including 90 provisional, 30 documented, 4 measured, 5 derived and 4 borrowed. This count excludes the information content of data tables. It gives neither an accuracy score nor a priority list.

## 1. Reproduced problems to fix first

The [differential probes](../crates/rf-organ-lab/examples/realism_audit.rs) use the public DSP API. They run outside the audio thread. They print observations instead of asserting that defects must persist. A null residual means identical samples over the specified window.

| Finding | Reproduction and result | Cause and next regression test |
|---|---|---|
| **A · Key Click has no effect on the tested manual attack** | Upper 888, MIDI 60, velocity 0.8, 25 ms. Click 0 vs 1 with the [default](../crates/rf-organ-plugin/src/settings.rs#L150) bounce of 0.45 nulls exactly. With bounce 0, the residual is −9.09 dB relative to the full-click attack. | [Contact::tick](../crates/rf-organ-dsp/src/manual.rs#L363) assigns a binary gate during bounce and forces the endpoint on the last bounce sample. The rise then sees no distance left. The [existing probe](../crates/rf-organ-lab/src/analysis.rs#L2333) sets bounce to zero. Separate mechanical closure from the electrical edge response. Test attack and release separately across click, velocity, phase and nonzero bounce. Require monotonic median click-band energy with stable sustained level. Inspect the analogous [pedal path](../crates/rf-organ-dsp/src/pedal.rs#L91) separately. |
| **B · First percussion strike disappears after a cut** | Percussion on, all upper drawbars at 0. Hold a key 250 ms, cut the upper manual, wait 1 s, play MIDI 60. If the cut note was 61 the peak is −43.17 dBFS. If it was 60 the peak is below −300 dBFS. The full engine reset also loses the same-key attack. | [Manual::reset](../crates/rf-organ-dsp/src/manual.rs#L784) leaves the key's touched flag set. [The trigger](../crates/rf-organ-dsp/src/lib.rs#L524) needs a new first contact. Clear the per-key and per-manual transient flags and review percussion_armed on all reset paths. Test MIDI 1/2 CC120 and CC123, host reset, same key and different key. Preserve single trigger during ordinary legato. |
| **C · Leakage accumulates after interrupted chords** | Hold notes 48–55, then reset with or without first sending their releases. The next steady C differs by −23.31 dB RMS relative to the released case at leakage 0.2. With leakage 0 the runs null. This figure measures a difference signal, not a 23 dB jump in loudness. | Manual reset clears gates but leaves [held](../crates/rf-organ-dsp/src/manual.rs#L738) counted. The engine has a separate upper count. Reset both manuals consistently and test repeated panic cycles against a phase-aligned reference. |
| **D · Scanner can replay a stale transient** | Feed C3 a 440 Hz sine with 0.1 peak for 100 ms. Bypass for 1 s with zero input. Re-enable with silence. Peak in the next 10 ms is −19.96 dBFS. Keeping C3 engaged throughout decays below −300 dBFS. | [Off](../crates/rf-organ-dsp/src/scanner.rs#L73) advances angle but freezes ladder memory and previous input. Flush or decay the circuit while retaining rotor phase. Test re-entry into every mode, both silent and under sustained notes. |
| **E · V3 → C3 transition can overshoot** | Sweep 24 switch times on a 440 Hz sine. Maximum output peak in 10 ms relative to the input peak is +14.26 dB for V3 → C3, +1.93 dB for V3 → V3 and +0.12 dB for C3 → C3. This is an isolated module test. | [The ladder](../crates/rf-organ-dsp/src/vibrato_line.rs#L200) indexes currents and voltages differently in 35 and 36 states. [Mode switching](../crates/rf-organ-dsp/src/vibrato_line.rs#L486) reuses the array without translating it. Map physical states and initialize the extra node, or crossfade phase-aligned running paths. Measure overshoot again before attributing the entire spike to state indexing. |

The [MIDI adapter](../crates/rf-organ-plugin/src/lib.rs#L183) routes both panic controllers to the same part reset. A host reset also reapplies the settings. The probes exercise the underlying calls, without a live host, a driver or a controller. Ordinary key release follows a different path. A further review point is the accumulator in [tick_contacts](../crates/rf-organ-dsp/src/manual.rs#L669). Once one key touches, the loop can mark later settling keys as touched in that sample. Use a per-key edge and a separate manual reduction.

## 2. Generator, drawbars and interaction

### Wheels and tuning

[The generator](../crates/rf-organ-dsp/src/tonewheel.rs) keeps 91 shared wheels turning, including during silence. Gear ratios, tooth counts, the top seven 192-tooth wheels, continuous phase, eccentricity and correlated drive variation are meaningful strengths. The nominal table spans 32.692–5924.571 Hz. The isolated A4 check reads 440.00004 Hz. The five-rate survey uses a different probe window and reads about 439.977 Hz. Neither test certifies a complete real generator.

The first 12 wheels carry third and fifth harmonics, the next 12 only a third, and the rest start sinusoidal before modulation and downstream processing. The shared depth and simple profiles leave out individual pickup geometry, harmonic phases and filter condition. Measure partials and revolution sidebands before adding extra noise. The [ISMA study](https://pub.dega-akustik.de/ISMA2019/data/articles/000097.pdf) provides physical mechanisms. Its instrument is a different model, so its numerical values are not a B-3 calibration.

### Taper and foldback · measured comparison

[Wheel and contact tables](../crates/rf-organ-dsp/src/taper.rs) are already active. The sentence in ARCHITECTURE about a flat generator is obsolete. The per-contact mapping covers 61 × 9 paths, including low and high octave foldback. The lab checks that wiring against the data. It does **not** measure the full acoustic output of all 549 combinations.

[Wheel-level comparison](../crates/rf-organ-lab/src/wheel_levels.rs) removes the mean of each curve. Busbar error rounds to 0.00 dB across 91 wheels by construction. The more informative check runs through a key and drawbar using the [Hammond chart and console readings](../crates/rf-organ-lab/data/manual-levels.csv). The 79 paths cover drawbars 1, 2 and 9. They include C-3 and RT-3 data and two sessions on one C-3. They are a separate check of the model, with some shared source instruments. The observed range is a min–max envelope, not a confidence interval.

| Wheel terminals | Mean engine minus reference median | RMS error | Within observed range |
|---|---:|---:|---:|
| 13–24 | +0.06 dB | 0.50 dB | 12/12 |
| 25–36 | −2.39 dB | 2.54 dB | 2/12 |
| 37–48 | +0.08 dB | 3.17 dB | 7/12 |
| 49–60 | −2.34 dB | 2.50 dB | 4/12 |
| 61–72 | +1.79 dB | 1.90 dB | 5/12 |
| 73–84 | +1.73 dB | 1.93 dB | 8/12 |
| 85–91 | +1.86 dB | 2.06 dB | 5/7 |
| **13–91** | **0 by centering** | **2.23 dB** | **43/79** |

The largest residual is −4.09 dB at **terminal 48**, measured via key 29 and drawbar 2, using one-based indices. Terminals 37–48 change sign within a single drawbar. Check the resistance and source impedance data, sample path, tone setting and filter group boundaries before changing a global EQ. Reserve another console or other contacts for confirmation. Fitting the same 79 points would consume this check.

### Chords, common loading and leakage

[Manual mixing](../crates/rf-organ-dsp/src/manual.rs#L744) sums weighted contacts per wheel. The wiring has static taper and gated leakage among compartment companions. The current model has no shared source impedance that changes as another contact engages. The [B-3 service manual](https://www.lost-manuals.com/pdf/hammond--b-3--service--ID201.pdf#page=38) §5-32 explains why the resistance wires limit loading. Nord explicitly describes energy robbing when playing smears in its [overview](https://www.nordkeyboards.com/wt/documents/951/Nord%20Stage%204%20User%20Manual%20v1.6X-Edition-N.pdf#page=9). The mechanism and magnitude in the Nord are unknown.

Upper MIDI 60 at 8′ and lower MIDI 48 at 4′ share one wheel. Simultaneous output vs the aligned sum of isolated notes gives 0.00000 dB with leakage, transformer drive and console drive off. Enabling normal nonlinear stages gives −0.228 dB. This demonstrates downstream compression, without isolating a target for a physical organ. Compare same-wheel and different-wheel chords at matched input levels on hardware before adding a load-dependent term. A global compressor would also change unrelated wheels.

The leakage probe rises from −33.64 to −24.99 dBc between one and eight notes. The count multiplier is linear and changes on note events, including before a slow contact settles. The constant-leakage description in CALIBRATION is outdated. Measure idle noise, companion tones, non-companion crosstalk and chord-size dependence separately. Check manual and pedal paths. The pedal bus does not use the same leakage function.

## 3. Touch, percussion and bass

- **Manual action.** Nine independently scheduled contacts per key, spread, jitter, bounce and release are present. The closure spread in the lab is 4.5 / 3.0 / 1.0 ms for its soft / medium / hard cases. [Scheduling](../crates/rf-organ-dsp/src/manual.rs#L594) imposes a largely fixed order with event-dependent jitter, including on release. Manual release ignores velocity after validation. A single Note On cannot specify travel, partial presses and repeated shallow strokes. [Moro, McPherson and Sandler](https://doi.org/10.1121/1.5003796) found that gesture affects attack beyond velocity. First fix the edge response. Then estimate per-key order, closure spread, release energy and variation over repeated strikes. Test rake, glissando and shallow repeats separately from isolated notes.
- **Percussion.** [The engine](../crates/rf-organ-dsp/src/lib.rs#L524) gates percussion on upper Adjust B, takes 4′ or 2⅔′, cancels 1′ and mixes after the scanner. Normal reduces upper drawbar level by 6 dB and Soft leaves it unchanged. A single shared envelope is appropriate for the original behavior. The [envelope](../crates/rf-organ-dsp/src/percussion.rs#L169) uses a first-contact event and all-keys-up recovery. T60 measured 290 ms fast and 1260 ms slow. Recovery at gaps of 25, 100 and 400 ms was −14.63, −4.93 and −0.54 dB relative to the long-gap reference. These are test outputs. Compare against real repeated strikes, including 1′ triggering, the borrowed harmonic's return, percussion level with different registrations, and a chord rolled over 5–50 ms. Keep Nord's optional polyphonic percussion separate from the vintage behavior.
- **Registration.** Both manuals implement two adjustable sets and nine preset keys plus cancel. Verify registration changes under held chords, including transitions into and out of upper B with percussion enabled. The contact topology differs from selecting a full plugin program. [Registration code](../crates/rf-organ-dsp/src/manual.rs#L800).
- **Pedalboard.** [25 keys and eight contacts per key](../crates/rf-organ-dsp/src/pedal.rs#L25), four buses and two drawbars feed T1 with the lower manual. The 700 Hz one-pole low bus and the 0.028 bus gain are provisional. The isolated low-C 16′ second harmonic measures +4.44 dBc vs the fundamental. Key-off reaches 99.9% cumulative energy in 23.5 ms. Compare a late-console pedal assembly across its range before changing either. The physical sustain pedal controls rotary speed on CC64 by default. CC11 drives swell. Neither is the pedalboard.
- **Host.** [The adapter](../crates/rf-organ-plugin/src/lib.rs#L512) handles parameters, MIDI 1 and MIDI 2 per frame and folds to mono with a half sum. Measure key-to-audio delay from the actual KeyLab through the host separately. Nord's selectable high trigger acts at the physical key. An audio plugin cannot time-travel before the first input event. Report key-to-event and event-to-audio independently.

## 4. Scanner and chorus · highest-priority timbral finding

The LC solver, 18 sections, depth taps, rotating interpolation and common phase provide a useful basis. The [DAFx circuit paper](https://dafx16.vutbr.cz/dafxpapers/38-DAFx-16_paper_54-PN.pdf) models the network. [Hammond §5-23](https://www.lost-manuals.com/pdf/hammond--b-3--service--ID201.pdf#page=38) distinguishes the modulated line voltage from the unmodulated voltage across the series resistor. Both contribute in chorus.

In RF-Organ, [the switch](../crates/rf-organ-dsp/src/vibrato_line.rs#L486) changes the ladder input impedance, then returns the scanned taps times makeup. [Routing](../crates/rf-organ-dsp/src/lib.rs#L596) supplies no additional unmodulated path for that selected manual. The direct bus can contain the *other* manual. This distinction matters even when V and C have different output levels.

| 1 kHz stimulus | V lower first sideband | C lower first sideband | V / C carrier levels |
|---|---:|---:|---:|
| Depth 1 | −8.379 dBc | −8.379 dBc | −7.61 / −8.78 dBFS |
| Depth 2 | −0.374 dBc | −0.374 dBc | −12.76 / −13.93 dBFS |
| Depth 3 | +18.970 dBc | +18.970 dBc | −30.65 / −31.82 dBFS |

**Interpretation.** At this frequency, switching to C changes level but leaves all three measured sideband pairs relative to the carrier within 0.00001 dB of V at the corresponding depth. This is a strong sign that the unmodulated contribution is missing. V3 and C3 can still differ on music through frequency-dependent attenuation and phase. Inspect the reference node, polarity, series-resistor voltage, scanner loading and recovery amplifier before choosing a blend. A fixed 50/50 mix is not justified. Compare dry, V1–V3 and C1–C3 at several notes and frequencies, retaining absolute carrier and complex sideband data wherever phase is available.

The V1 gain at 5 kHz spans **6.06 dB** across 32–192 kHz, including −1.34 dB at 44.1 kHz and +0.58 dB at 48 kHz. At the nominal 7117.6 Hz corner the spread is 4.78 dB. These are distinct from the passing 1 kHz sideband check. Evaluate a higher fixed internal rate against CPU budget and phase delay. Do not optimize one frequency at the expense of vibrato depth.

## 5. Console electronics

| Component | Implemented and observed | What is still missing |
|---|---|---|
| T1, T2 and T3 | [Separate magnetic states](../crates/rf-organ-dsp/src/transformer.rs#L94), drive, bias, memory and trims. Baseline two-tone difference and third-order products measure −44.79 and −33.48 dBc. | An effective nonlinear curve is underdetermined from the master output. Check frequency-dependent response under changing source loads. Fit T3 only with a separately identified reference, otherwise report the two combined paths. |
| AO-28 | [Asymmetric V4A, V4B and V3B](../crates/rf-organ-dsp/src/electronics.rs#L245), coupling and tone. At drive 0.32 with a 1 kHz sine the H2–H5 THD moves from 0.40% at 0.025 peak to 3.60% at 0.25. | Calibrate input voltage, bias, frequency response and distortion by level. The dedicated scanner amplification and recovery are approximated by gain. A positive tone boost is an extension. Use the vintage range in reference comparisons. |
| Swell | Three-band compensation between stages with smoothing. At half travel the lab reports −7.24 / −8.62 / −7.75 dB at 80 Hz / 1 kHz / 8 kHz. | Test heel, toe, intermediate gains, spectral tilt, transitions and retained bass under real pedal motion. The model tends to silence at zero. Record the actual heel floor before deciding its value. |

## 6. Leslie 122 and recorded perspective

The figures below describe the audit baseline. See the [cabinet calibration](CALIBRATION.md#cabinet-calibration) for the revised drive reference, oversampling comparison, rotor reversal, switching and mono tests in 0.53.3-dev.3.

- **Amplifier and crossover.** [The amplifier](../crates/rf-organ-dsp/src/leslie_amp.rs) includes input roll-off, push-pull clipping and coupling-capacitor recovery. The lab reports 22 ms recovery. The reference 888 phrase peaks at 0.20483 at cabinet input. Its relationship to grid voltage is chosen, so calibration of the console must precede final cabinet-drive tuning. Output transformer, speaker impedance vs frequency and the individual drivers' measured responses are outstanding. The passive crossover is modeled with a fixed load.
- **Aliasing under stress.** With an isolated 5.5 kHz sine of 0.2 peak into the amp, the 9.5 kHz component at 48 kHz measures −54.35 dBc at drive 0.5 and **−27.15 dBc** at drive 1. The seventh harmonic at 38.5 kHz folds there. At 96 kHz the same bin falls to −100.60 and −78.10 dBc. This input deliberately concentrates the energy of a full phrase into one high tone. It is a stress indicator, with no direct claim about audible alias level on music. Check high drawbars, dense chords and the driven presets against a band-limited high-rate render. Prototype 2×/4× local oversampling if needed, compensating its delay before dry/wet mixing.
- **Rotors.** Independent horn and drum with speed changes, braking, angle, inertia-like ramps and supply selection. At 60 Hz, slow 48/40 rpm and fast 400/340 rpm. Rise 1.04/2.64 s, fall 1.24/3.64 s. The speed references include a 147 and a 122XB. They do not characterize one specific vintage 122. Measure acceleration and deceleration per rotor, including reversal halfway through a ramp. Nord offers independent speed/acceleration settings. RF exposes a shared acceleration control over separate curves.
- **Radiation and reflections.** [Moving paths](../crates/rf-organ-dsp/src/rotary.rs#L1188) handle propagation delay, level and Doppler, plus frequency shaping and early reflections. The measured horn deviation exceeds the simple geometry estimate by 14.50 cents in magnitude, versus −0.63 cent for the drum. This is an internal comparison. A rotating filter can also change phase. [Smith et al.](https://dafx.de/papers/DAFX02_Smith_Serafin_Abel_Berners_doppler_leslie.pdf) describe measured angular filters. Prioritize horn and drum impulse responses by angle and static low-frequency spill over extra motion controls.
- **Microphones and blend.** Distances, offsets, capsule types, spacing and sub contribution exist. Default cabinet wet fraction is 0.82. The [final mix](../crates/rf-organ-dsp/src/rotary.rs#L1333) includes 18% undelayed console output by amplitude when engaged. For a cabinet-only mic comparison use 100% wet, then separately audition the factory blend in stereo and mono. Measure correlation, spectral cancellation and gain during Off/Brake switching. Preserve creative mixing as an option. Nord advertises a [vintage 122 with close and distant positions](https://www.nordkeyboards.com/products/nord-stage-4/). Those are useful reference scenes.

## 7. What the Stage 4 adds as a target

Use the [Nord manual, pp. 9, 18–21 and 58](https://www.nordkeyboards.com/wt/documents/951/Nord%20Stage%204%20User%20Manual%20v1.6X-Edition-N.pdf) and [specifications](https://www.nordkeyboards.com/products/nord-stage-4/specifications/) as descriptions of visible behavior. The C2D lineage does not identify a specific B-3 serial number or its DSP implementation.

| Nord behavior | RF-Organ assessment |
|---|---|
| Clean / Vintage 1 / Vintage 2 | RF has individual parameters. Build coherent profiles only after listening tests on complete registrations, retaining consistent level and control range. |
| Smears, foldback, key click, selectable trigger | Foldback and mechanical action exist. Resolve click/bounce, test shared loading and measure actual controller latency first. |
| Single trigger and optional Poly | Preserve the vintage shared envelope. Consider Poly separately as a performance feature. |
| Close / distant cabinet, drive and rotor settings | Group existing geometry parameters into reproducible scenes calibrated against the same source. |
| B3 Bass, two layers and other organ types | A 25-key vintage pedal path already exists. Layer management and unrelated organ types are separate product decisions. They do not determine B-3 fidelity. |

## 8. Work order and acceptance criteria

1. **Restore reliable controls.** Turn A–E into regression tests. Require no retained signal after a silent bypass, correct percussion on the next key after a cut, and no retained key count. Confirm no discontinuity under real-time switching with sustained C3/V3 chords. Sweep click at default bounce on both manuals. Check MIDI 1, MIDI 2 and host reset.
2. **Rebuild and measure chorus.** Verify the circuit reference and dry contribution before tuning. Capture scanner off, V3 and C3 first. Use the middle of long notes and preserve the transients separately. Compare carrier and sideband ratios across notes, then compare the same passages level matched.
3. **Calibrate the dry console.** Investigate wheel residuals and common loading, measure percussion recovery, then fit preamplifier and expression. Keep held-out keys, chords and another session for validation. Re-run hardware-independent tests after each change.
4. **Calibrate the complete cabinet.** Set a documented input/output gain reference, measure static drivers, horn/drum directivity and ramps, and test anti-aliasing under musical load. Verify both 100% wet and default blend. Recheck mono and stereo.
5. **Curate playable profiles.** Use randomized blind comparisons at matched loudness, preserving a second raw set for gain analysis. Separate judgments about authenticity, preference and playability. Keep the instrument-specific profile that wins on held-out phrases, including a real controller performance.

### Minimum capture session

Use recorded line outputs or existing properly recorded sessions. Keep mic geometry, console model/year if known, Nord OS, pedal curve, programmed drawbars, gain, sample rate and electrical supply in a session sheet. Never mix an acoustic cabinet recording with a direct-console test. Disable downstream EQ, compression, delay and reverb. Archive raw stereo takes at the same rate and untouched gain. A mechanical B-3 needs a player or a controlled mechanical action. MIDI can repeat the phrases on Nord and RF. Log onset alignment, stroke class and repeated takes for the B-3.

| Take | Settings and material | Discriminator |
|---|---|---|
| 01 Dry | 008000000, 888000000, 888888888. Isolated notes in bass, middle, top and at foldback boundaries. Hold at least 3 s. | Sustained partials, per-key levels, noise floor and beating. |
| 02 Contacts | Repeat the same key 20 times per gesture, slow press, ordinary detached, hard palm and glissando. Include releases. | First 10 ms, click spectrum, inter-contact timing and variation. |
| 03 Shared load | Single notes, held octaves, unrelated intervals, then 2/4/8-note clusters. Repeat upper 8′ C4 plus lower 4′ C3. | Shared vs unrelated wheel growth and leakage. Preserve gain. |
| 04 Percussion | Upper B, normal/soft, fast/slow, second/third, 1′ only and 888. Gaps 0/25/50/100/200/400/800 ms. | Cancellation, attenuation, attack, decay, legato and recharge. |
| 05 Scanner | Cabinet bypassed. Same notes and 888 chord through Off, V1–V3 and C1–C3 for 5 s per position. | Carrier, sidebands, modulation rate, phase and switching artifacts. |
| 06 Swell | Same chord at heel, quarter, half, three quarters and toe, then a slow sweep. | Frequency-dependent attenuation and nonlinear gain staging. |
| 07 Cabinet | Sustained low and high registers, stop, slow, fast, slow, brake. Hold each for 10 s. Repeat with clean and pushed drive, near and far. | RPM, ramp curves, Doppler, distortion, stereo image, mono compatibility. |
| 08 Music | Dry jazz trio, gospel smear, soft legato and hard rock chords. Use fresh material for the final listening test. | Identify what listeners can distinguish at equal loudness and what matters under the fingers. |

The existing [comparison tool](CALIBRATION.md) accepts a specific capture layout. Its fixtures and reference schema must match. Use separate analysis for free performances and tests without the prescribed injection signals. A Nord capture can establish a Nord delta, never the true B-3 circuit values.

## 9. Reproduction and limits

Run from the repository root with `CARGO_INCREMENTAL=0`. Use a new output directory for a different revision.

```sh
cargo test --locked --release --workspace --no-fail-fast
cargo test --locked --release -p rf-organ-lab -- --ignored
cargo run --locked --release -p rf-organ-lab --example realism_audit
cargo run --locked --release -p rf-organ-lab -- render target/organ-audit/render
cargo run --locked --release -p rf-organ-lab -- wheel-levels target/organ-audit/wheel-levels
cargo run --locked --release -p rf-organ-lab -- leslie target/organ-audit/leslie
cargo run --locked --release -p rf-organ-lab -- sweep target/organ-audit/sweep
cargo run --locked --release -p rf-organ-lab -- sensitivity target/organ-audit/sensitivity
```

- 87 DSP, 64 lab, 41 plugin and 13 UI tests passed. The extra full-rate lab test also passed. The render produced 56 WAV files. The tests establish consistency. They left the differential findings above undetected.
- All 11 sweep metrics passed from 32 to 192 kHz. The separate V1 high-frequency measurement shows why this cannot establish full rate invariance. Rotary benchmark on this machine achieved 20.5× real time at 48 kHz and 5.0× at 192 kHz. No RackForge host, WebAssembly load, live input latency or callback deadline was benchmarked.
- The 85-parameter sensitivity survey ranks pedal bus gain (8.75 dB), amp grid calibration (8.49 dB) and manual bus gain (8.15 dB) highest over their chosen spans. These are changes under perturbation, **not** errors vs hardware. The broad assumed ranges affect the ranking.
- Numeric evidence is in `render/measurements.csv`, `render/scanner-sidebands.csv`, `render/scanner-line-cutoff.csv`, `render/console-distortion.csv`, `wheel-levels/wheel-levels.csv`, `leslie/leslie-amp.csv`, `sweep/` and `sensitivity/`. For wheel bands, subtract keys_median_db from engine_keys_db per terminal, then compute the mean and the square root of the mean squared difference. Values use the displayed CSV precision.
- [Research bibliography](RESEARCH.md) and [third-party data credits](../THIRD_PARTY_NOTICES.md) document the historical references. The service manual and measurements take precedence over assertions in comments or stale architecture prose.
