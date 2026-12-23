# Architecture

## Signal path

```text
MIDI / automation
      |
91 continuously rotating tonewheels
      |
upper + lower manuals and pedal contacts
      |
independent drawbar buses + foldback + leakage
      |
upper -> T2 matching transformer ----+
                                     +-> vibrato tablets -> scanner/direct --+
lower + pedal -> T1 transformer -----+                                     |
                                                                           +-> V4A sum
percussion amplifier ------------------------------------------------------+      |
                                                                                  v
                                                 preamp + expression + tone + V3B + T3
                                                                                  |
                                                            integrated rotary + output
```

## Boundaries

`rf-organ-dsp` owns the instrument and contains no RackForge ABI knowledge.
`rf-organ-plugin` translates sample-accurate host events, programs and state
into calls on the DSP engine.

The rotary speaker is not a separately installed effect. It is a self-contained Rust
module inside `rf-organ-dsp`, which gives the user one instrument while keeping
the rotating-speaker model independently testable and replaceable.

## Research and production models

The production engine uses bounded recurrences, fixed-size arrays and reduced
models. Higher-cost electromagnetic, circuit and measurement work will live in
future analysis/laboratory crates and produce calibrated coefficients for the
production engine.

The two magnetic states are independent, matching the documented T1 and T2
paths. Percussion does not pass through either matching transformer or the
scanner; it joins the non-vibrato and scanner-return channels at the V4A sum.

The console electronics place the swell network between V4A and V4B.
Two identical low shelves and a treble shelf reproduce the heel-to-toe
ratio of one measured B-3. Each low shelf takes the square root of the
bass and mid gains. Expanding the cascade lets both integrators run at
fixed input levels as the player moves the pedal. The theoretical corner
of a 60 pF section and R34 remains a component diagnostic. The measured
chain calls for a different effective pole. Zero expression character
retains the linear, fully muting option.

After V4B, the AO-28 tone control applies a broad shelf above 200 Hz. A reduced
V3B/12BH7 stage drives T3, whose magnetic state is independent from the T1/T2
input matching transformers. Plugin output level remains outside this physical
console path as a host-facing master control.

## Transformer calibration

One musical `Transformer Drive` / `Transformer Memory` pair sets the character
of all three transformers. Each unit then adds its own bipolar trim, so a
measurement of T1, T2 or T3 can be applied without moving the others; the sum
is clamped to the model range. All trims default to zero, which reproduces the
shared coefficients earlier versions used.

The laboratory renders the upper and lower C/F/dyad triplets at three drawbar
levels, plus an optional T3 injection grid at three injected levels. The manual
triplets measure the combined T2+T3 and T1+T3 paths. T3 is identified only from
the injection captures; the comparator fits T3 first and only then resolves T2
and T1, and reports the manual paths as underdetermined when no injection
triplet exists.

## Vibrato and chorus

The scanner traverses nine terminals along an eighteen-section LC ladder.
It makes one round trip per revolution. The selector maps each depth to
its own tap set. Both switch positions read the same rotor angle.

The B-3/C-3 service manual, section 5-23, describes the chorus output as
the combination of a scanned signal and the voltage across a series
resistor. The model reads the undivided input node before applying any
tap gain. The return is `input - node_1 + scanned_tap`. Vibrato shorts the
22 kΩ resistor and forces node 1 to the input, giving a zero series drop.
Chorus retains the frequency-dependent voltage drop. The former inverse
insertion-loss gain would amplify the combined signal twice and is removed.
The AO-28 drive and recovery stages still need independent measurements.

The two circuits have separate state arrays. Their currents and voltages
occupy different indices. Only paths with nonzero gain run. On a switch
the outputs crossfade for two nominal LC transit times, about 1.61 ms.
A second switch during the fade starts at the current gains. Once a path
leaves the mix its stored charge and previous input are cleared. Bypass
keeps the rotor turning. Upper and lower tablet sends ramp independently
over the same interval. Percussion joins downstream of these switches.

The ladder is linear and its coefficients never change while audio runs, so
each switch position is discretised once with the trapezoidal rule. Interleaving
the states section by section makes it tridiagonal — a capacitor sees the
currents either side of it, an inductor the voltages either side of it, and
nothing reaches further — so a sample is three multiplications per row for the
explicit half and a forward and back sweep for the implicit one. That solve is
exact rather than truncated, and a test holds it against the dense transition
for a second of impulse response at every supported sample rate.

## Percussion and keying

Percussion is single-trigger, taken from the upper manual's 4' bus for the
second harmonic and its 2 2/3' bus for the third, and it cancels the 1'
drawbar while it is on. At Normal volume it also takes about 6 dB out of the
upper drawbars, which is Hammond's documented figure for the vintage console;
Soft leaves them alone.

The envelope is not a gate. It rises through a short attack instead of
stepping, and the supply it draws from only recovers once every key is up, so
a console played fast and detached delivers less percussion on each note than
one played with gaps. Both time constants are provisional and the laboratory
measures them: the attack in quarter-millisecond windows, the recovery as peak
level against the gap since the last release.

A spring's open or closed state drives a separate electrical gate. The
Key Click control shapes every edge, including the final bounce. Manuals
and pedals share this gate and retain their own mechanical bounce rules.
A manual owns its held count for both leakage and percussion. Panic
clears per-key first-touch flags and pending triggers without rephasing
the generator. Normal release continues to use the contact schedule.

Keying reaches the generator through nine contacts per key, which close over a
few milliseconds with the highest first, and the laboratory times them one
drawbar at a time so the same protocol can be run on a console.

## Cost

A console has 1298 key contacts and almost none of them are doing anything at
any given moment, so the engine scans only the keys whose contacts have not
settled. A settled contact has no delay left to count down, no bounce left and
a gate already at its key's position, so skipping it cannot change the output;
the laboratory confirms that by rendering the whole calibration suite byte for
byte identically across the change.

What remains when nothing is keyed is the generator itself, which is
inherent: the 91 wheels turn whether or not anyone is playing.

## Console stages

V4A, V4B and V3B are single-ended stages, and RF-Organ shapes them as such: a
cubic soft clip whose own distortion is third order, followed by a rational
asymmetric curve whose expansion is second order to the first power of level
and third order to its square. Cascaded, they put the second harmonic well
above the third at normal levels and let the third overtake only when the
drive control is pushed into hard clipping, which is what a single-ended
triode does.

The pedal affects the drive into V4B and V3B. Character changes the
heel gain and the curvature of the pedal travel. An additional low cut
and a treble shelf between V3B and T3 represent the full-swell response.
Their placement is provisional. The observed transfer includes every
stage from A to G. Refitting both taper tables accounts for the part of
this response already contained in Hammond's busbar readings. See the
[dry-console protocol](CALIBRATION.md#dry-console-calibration).

## Generator

The 91 wheels turn continuously. The shipped TAPER and KEY_TAPER tables
set their levels and the attenuation of each key contact. Each wheel
also carries a once-per-revolution level change for
the eccentricity Hammond documents, at a rate of its tone divided by its tooth
count — about 16 Hz at the bottom of the generator and 31 Hz at the top.

Leakage follows the compartments the service manual describes: four wheels to a
compartment, grouped by tooth count, so a wheel hears up to three companions
rather than one partner. The table is built at compile time because the keyed
path reads it every sample.

## Rotary cabinet

The cabinet has its own amplifier, and the organ reaches the rotors through
it: a balanced input, a 12AU7 pair driving two 6550s in push-pull with no
feedback around the output transformer, and a passive crossover after it, as
the schematic of the 122's main amplifier draws them. The input's 0.001 uF
against its series resistors and volume rheostat rolls the top off near
9 kHz; each 6550's plate is fed back to its own grid through 390 k and
0.0047 uF, which lifts the bass about three and a half decibels below 60 Hz;
and driven past the 25 V its cathodes bias the grids at, the grids conduct,
the pair clips symmetrically - the third harmonic leads, the second all but
cancels - and the 0.1 uF coupling capacitors charge and push both tubes
towards cutoff, letting go over the 22 ms they and the 220 k grid leaks set.
The crossover is the schematic's two second-order sections, the woofer's near
620 Hz and the horn's near 1 kHz, into drivers taken as their nominal
16 ohms.

How hard the console drives it is a control, as it is on a cabinet, where the
amplifier's volume rheostat and the connector kit set it. At its middle, the
calibration's 888 chord at full expression reaches the grids' conduction and
no further; louder registrations go past it. The host's output level now
comes after the cabinet, so it no longer changes how hard the amplifier is
driven.

The amplifier runs at 4x through 48 kHz, 2x above 48 through 96 kHz
and the host rate above 96 kHz. Each linear-phase polyphase FIR pass
costs six host frames when active. The horn, drum and stationary woofer
subtract the combined delay from their propagation time before the
reflection taps. The delay line needs at least one sample. Paths shorter
than 13 frames therefore arrive late when oversampling is active. The
direct console keeps its original timing.

The first sample after reset uses the requested mix immediately. Live
mix edits and switches through Off slew at one full scale per 5 ms.
Reversing a switch resumes from the current blend. The cabinet keeps
running in Off so returning to it preserves rotor and amplifier state.

The horn turns counter-clockwise and the drum clockwise, at 400 and 340 rpm
fast and 48 and 40 rpm slow on a 60 Hz supply.
Each rotor has its own rise, fall and brake time, and a
time means what Hammond says it means: the seconds needed to cross the whole
speed range. The rate is therefore what stays constant, so braking from the
slow speed takes a tenth of the time braking from fast does, and the drum takes
several times longer than the horn either way. A mode switch waits briefly
before the rotor responds, as a relay and a clutch do.

The package's icon, banner and splash are artwork of a console organ and a
rotating-baffle cabinet rather than the drawings a script used to make. The
host decodes each of them before it will install a package and is strict about
how - exact dimensions, eight bits, RGB or RGBA, no palette - so the only way
to make a photograph small there is to give it less to encode. Posterising to
six bits a channel does that without a visible seam in the gradients, where
five bits blotches them, and takes the three from 3.2 MB to 1.7 MB. The script
that drew the old ones is kept and now refuses to overwrite them.

The surface is lettered in two typefaces carried with the plugin rather than
fetched, because a webview inside a host need not have a network and a panel
whose lettering depends on whether it does is not a panel. Both are under the
SIL Open Font License and both licences ship beside them.

The plugin comes with forty programs in eight banks, listed in the order
a player would reach for them. Console holds five setups that show what the
instrument does: a straight registration, the chorus and slow cabinet, the
percussion switch, the adjust keys and the pedals. Jazz & Blues and Gospel &
Rock hold seven and three ways of playing, each a registration together with
the percussion, vibrato, cabinet and drive that go with it; those
registrations are the ones players commonly quote for the style rather than
figures from a document. Tone Colours holds six whose registrations are quoted
digit for digit from the published table of drawbar registration patterns for
the four families a pipe organ is built from; the stop names on them are the
pipe organ's own and are older than any tonewheel instrument. What surrounds
each registration is this project's arrangement, and the provenance of the
figures is in THIRD_PARTY_NOTICES.md, which is where trademarks live: nothing
the package carries to a host names one, and a test now holds that. A program
that places the horn's microphones itself was voiced on a spaced pair in
front of the cabinet and keeps it; every other one takes the studio
placement. Player Sessions appends four performance profiles with their own
post-cabinet trims. The [listening lab](PLAYER_SESSIONS.md) renders the
production processor through its MIDI and program-loading interfaces.
The [Rotary Space bank](ROTARY_SPACE.md) holds the console and motor
settings fixed while varying the cabinet pickup. The two
[Rotary Character banks](ROTARY_CHARACTER.md) isolate moving first returns,
scanner blending, cabinet drive and pre-amplifier ensemble on two of those
pickups. The listening tests share the MIDI renderer, level matching and
stereo PCM encoder.

The play surface is four tabs behind one strip that never leaves: output,
expression and the rotary switch, which are what a player reaches for without
looking. The tabs are radio inputs and their panels are siblings of them, so
switching pages is a stylesheet rule and no script runs - and, more to the
point, every control stays in the document whichever tab is showing. The
surface binds each parameter to an element by name and cannot carry on without
one, so a control that left the page would take the whole panel down; a test
holds the packaged page against that list rather than leaving it to be found
by opening the plugin.

The manuals carry their two drawbar groups side by side under the key that
chooses between them, as the console does. The drawbars are drawn as drawbars:
a slotted tab in a groove, painted in the console's own three groups - brown
for the two sub harmonics, white for the octave-related ones, black for the
mutations - and pulled downwards for eight, which is the direction a player
pulls them. The art is inline SVG in the stylesheet, so the shapes can be read
and changed where they are used, and the control underneath stays a plain
range input that a keyboard and a screen reader already know how to drive.

The play surface also draws the cabinet from above. It does not animate on a
timer: it runs a second copy of the engine's own rotor model, clocked by the
browser rather than by the audio device, so the speeds, the ramps and the stop
angles it shows are the ones the audio is using. Its frame follows the
microphones, so moving them back zooms out instead of pushing them off the
edge. The parameter table the surface validates against is the engine's, not a
copy of it; a range that moves in the DSP moves there too.

## Version 0.53.0 limitations

- The sustain pedal stops the rotors after one second held, which is the
  figure Hammond documents for one of its own clones; another of its
  products uses one and a half, and the original console had no pedal for
  this at all - its speed switch was a lever under the lower manual.
- The wheel levels and the key tapering are fitted to published readings of
  real consoles, which are a population of instruments and not one: the
  model sounds like their median, not like any console in particular.
- The cabinet amplifier follows the published schematic, and where its drive
  sits by default - the edge of breakup for an 888 chord at full expression -
  is a judgement rather than a measurement.
- The studio microphone placement and the jazz, blues, gospel and rock
  registrations are common practice, not figures from a document.
- The contact bounce decays at setBfree's restitution of 0.5, and the rate
  both models share, 1302 Hz of bounces, is that project's number rather
  than one measured here. Where either came from is the keyboard-action
  study behind a paywall; what is established is that a bounce must lose
  energy, not by how much.
- The horn and drum speeds are the spread of published measurements across
  cabinets rather than one cabinet's. `rotary.rs` carries which.

- The classic B-3 pedal contact and resistor-panel topology is present. The
  L20 pedal-filter coefficient and console matching-network constants remain
  provisional; musical pedal sustain is intentionally absent because it is a
  feature of later digital Hammond instruments, not the electromechanical B-3.
- Percussion routing follows the AO-28 schematic and Hammond's documented
  console behaviour, but its decay times, attack and recovery are provisional:
  the manufacturer publishes no figures in seconds for them.
- The percussion supply is discharged by the first contact a key touches,
  which is what Hammond describes, so a slower press starts its decay further
  ahead of the harmonic bus it is heard through and delivers less. The
  mechanism is there and measured; the amount is not, because it is set by the
  contact spread, and this model's widest spread is eight milliseconds against
  a decay of about a second - 0.05 dB, where Hammond describes losing most of
  the tone. That gap is a statement about the contact model rather than the
  percussion, and the percussion is now the way to measure it: a console
  recorded at several touches gives the spread directly, without the keyboard
  action study that sits behind a paywall.
- Each manual carries the two adjustable drawbar groups the console has,
  reached through the adjust keys: "The adjust keys, A# and B, are connected
  by flexible wires ... to the corresponding nine drawbars", and "In each case
  the A# adjust key controls the left hand group of drawbars for that manual".
  The cancel key is silence rather than a neutral position, because "as there
  are no wires connected to these busbars, a preset or adjust key must be
  depressed before any circuit can be completed". The key sits in series with
  the busbars, so a held note changes colour when the key changes.
- The percussion follows the B adjust key, which is what "percussion is
  available only on the upper manual and only when the 'B' preset key is
  depressed" says. Everything the percussion does to the drawbars goes with
  it, including the six decibels the Normal volume takes out of them: Hammond
  describes the effect as borrowing the harmonic from the drawbar "and
  returning part of the signal to the same drawbar", and that borrowing runs
  through the same key. The availability is stated; this consequence of it is
  an inference from the circuit the manual describes, and the laboratory
  reports it as an exact zero rather than as a small number.
- The nine preset keys carry the standard console registrations, one panel
  per manual as on the instrument, where the panel "is divided into two sets
  of nine bars, each connected to a separate matching transformer". The
  registrations are documented rather than measured: the service manual names
  the booklet they are printed in instead of reproducing it, and the two
  sources used agree digit for digit, with one attributing them to a Hammond
  playing guide. What the laboratory measures is the wiring rather than the
  numbers - that every one of the eighty-one wires per manual arrives at the
  level its printed digit stands for.
- The panel is fixed. On the console it is not: "preset combinations may be
  changed at will by removing the console back". Making it movable would mean
  a hundred and sixty-two more values, which belong in a stored panel rather
  than in automatable parameters, and that is a choice about what a plugin's
  parameters are for rather than a claim about the instrument.
- The twelve keys can be played as well as chosen. On the console they sit in
  the octave below each manual's sixty-one, so on a controller long enough to
  reach them they are MIDI 24 to 35 on that manual's channel, in the order they
  are laid out. A note there is the Preset Key parameter set from the keyboard
  rather than a controller beside it: the same parameter through the same
  door, so the registration changes in the block it arrives in, the surface
  reads the key back on its next poll - the host builds what the surface shows
  from the plugin's own parameter values - and a saved project keeps it. A key
  latches, as the service manual says one does, "released only when another is
  depressed", so its note-off is ignored. What the host cannot do yet is hear
  the change as it happens: the plugin interface carries parameter values in
  but not out, so a key pressed from the keyboard is not written into an
  automation lane.
- The key click is Hammond's own control and not an added noise: the contact
  gate ramps instead of stepping, so turning the click down slows the attack
  with it, which is what the XK-7 manual describes. Both ends are documented
  and the length of the gentle one, ten milliseconds, is not. The control is
  cubed because the audible range is at the abrupt end; a console sits at the
  abrupt end, so nothing already measured moves.
- Contact timing is a provisional deterministic model. The published keyboard
  action study is behind a paywall, so the laboratory measures the spread and
  the click rather than claiming a fitted one. What a press spreads on its own
  reaches eight milliseconds; Hammond's own contact delay, which is documented
  with a ceiling of 725.6 ms, is a separate control starting at zero. At that
  ceiling the percussion measures 15.3 dB down, which is the behaviour the
  percussion page describes and which eight milliseconds cannot produce.
- The AO-28 component values are not available: the schematic in the service
  manual reachable from `docs/RESEARCH.md` is a scan that does not survive
  character recognition, and its parts list covers assemblies rather than
  resistors and capacitors. Every console stage constant is therefore
  provisional. The three stage asymmetries are scaled together by a character,
  the same arrangement the matching transformers use, and the comparator fits
  that character from a bench injection. How the three divide the asymmetry
  between them is not visible at the output and is reported as
  underdetermined until there is one. With one, each stage takes a trim off
  that character and the comparator fits the three separately - again the
  arrangement the matching transformers use, and again the answer is only as
  separate as the measurement was.
- The wheels' levels and the manuals' key tapering come from published
  readings of real consoles rather than from this project. A busbar sits on a
  matching-transformer tap of a fraction of an ohm, so a wheel drives a
  current into it - V / Z straight onto it, V / (Z + R) through a tapering
  wire of R ohms - and that is the whole model. Each wheel's V / Z is fitted
  to Hammond's B-3 Table V and six consoles read straight off a busbar, with
  the engine's own console response measured and taken out; each contact's
  Z / (Z + R) comes from the tapering wires of five measured manuals and the
  impedance three consoles show when the same wheel is read open-circuit,
  onto a busbar and through a key. That impedance scale is the one fitted
  number, and it comes out at 45, 49 and 53 ohms on the three, and predicts
  each one's key readings as well from the other two's as from its own.
- The check is the readings that were not fitted: Hammond's second chart and
  six consoles read through one key and drawbar per wheel. Played through the
  same keys and drawbars, the engine lands 2.2 dB rms from their median, about
  the spread between the consoles themselves; with every wheel and contact at
  unity it stood 4.5 dB away. A test holds it under 2.5 dB. The same readings
  settled the wiring: all 549 manual contacts reach the wheel five measured
  manuals wire them to, foldback included.
- What the model leaves out: the impedance is a magnitude, not a phase; each
  wheel's is the median of three consoles; and the levels say how the wheels
  and contacts stand against each other, not how loud anything is. So the
  wheel taper is scaled to give the pedals' 16' fundamentals, which have no
  key taper, the power they had before, and the key taper to give an 888
  registration the power it had; the stages after them were set by those
  levels. The percussion, which leaves through the same key contacts, came out
  2.2 dB stronger, and is left there because that is where its path puts it.
- The comparator can still fit the wheel taper from a chromatic recording of a
  console; fitting the model against itself returns the shipped table.
- Leakage grows faster than what is played, at a rate that is a control of
  its own, which is how Hammond describes it. Measured against the notes that
  caused it, the leakage climbs 7.2 dB between one note and eight; with the
  rate at zero it stays within 1.5 dB, which is where this was before. The
  steepness is provisional.
- The drive is resiliently coupled at every joint, which is what the service
  manual describes, so the shaft does not turn perfectly evenly and the 91
  wheels geared to it stray together. The depth, the rate the motor's coupling
  swings at and where the coil springs resonate are all provisional; what is
  not provisional is that it reaches every wheel at once, which the laboratory
  measures as a correlation of 0.9998 between two notes an octave and a half
  apart. Per-assembly scatter is not modelled: the 48 assemblies are built the
  same way, so they are one filter rather than 48 identical ones.
- The six transition times are provisional, though inside the documented
  range; before 0.21.0 the horn ramped in 0.35 s, which is under the 0.8 s
  floor a cabinet can manage. Placement and stop angle are no longer
  abstractions: both are in the units Hammond specifies them in.
- Each pair of microphones has its own distance, spacing and offset, which is
  how Hammond lists them, and can be moved to the cabinet's flanks instead of
  standing in front of it. Out there the width does nothing, because the
  cabinet is what separates the two, and the distance measures out from the
  flank; how wide the cabinet is, which decides where the flank is, is
  provisional. The bass a capsule gains for being close therefore
  belongs to the pair rather than to the output channel: each pair has its own
  corner, set by its own distance.
- The horn's pair, the drum's pair and the woofer each have their own volume
  in decibels, which is the set Hammond documents. What is still an
  approximation is above them, not among them: the drum's microphones are
  weighted by how squarely the port faces each of them with a pair of
  provisional numbers, and the horn's by a tone shelf with four more.
- The woofer's own bass does not enter a rotor. It reaches the four
  microphones along paths that do not turn, mostly the drum's pair and a
  quarter as much the horn's, so raising it makes the cabinet's sweep
  shallower rather than deeper: 13.7 dB of it becomes 5.1 dB with the woofer
  fully open. How much less the horn's pair hears, and where the level sits by
  default, are provisional.
- The two capsules differ in two ways that are not the same kind of thing. A
  directional capsule lifts the bass as it nears a source, at a corner the
  distance sets and by an amount the pattern scales, which is derived and
  bounded rather than chosen - the bound stands in for the roll-off a real
  capsule has underneath it. The presence and the top that tell a dynamic
  capsule from a condenser are provisional, because no capsule is named
  anywhere we can cite. Each pair has its own capsule, and the presence and
  the top are applied to that pair before the pairs are summed.
- The array starts where a cabinet is usually miked in a studio: a condenser
  pair on the horn at the cabinet's two sides, 15 cm out from its flanks, and
  a single dynamic microphone on the drum close to the front - a pair with no
  spacing is one microphone. That shape is common practice; the numbers are
  an engineer's choice and are provisional. Until state version 23 the
  default was a spaced pair in front of each rotor with one shared capsule,
  and an older state is read over that placement, so nothing already saved
  moves.
- The rotors are belted to alternating-current motors, so the supply sets
  every speed they reach: on 50 Hz the cabinet turns at five sixths of its
  rated speeds and reaches them sooner, because the belt ramps at the rate it
  always did over a shorter range. The console's generator does not follow
  that switch and stays at concert pitch, which is a choice and not a
  consequence: a Hammond sold into a 50 Hz market was geared to play at pitch
  there, and modelling a console running flat on the wrong supply would be a
  separate thing to build.
- A stop has to end at the documented angle and take the documented time, and
  a rotor slowing at a fixed rate cannot do both, because the angle it covers
  is whatever its speed makes it. What the engine holds fixed is the time and
  the endpoints; what it bends is the shape of the deceleration, over a range
  that keeps the speed falling and positive. From the fast speed that window
  always contains the angle, so the brake time is exactly the documented one.
  From a slower speed it sometimes does not, and then the stop takes as long
  as reaching the angle needs - up to about two seconds from Chorale - which
  is a departure from a constant rate that the laboratory reports rather than
  hides.
- The line uses linear input interpolation and one to six trapezoidal
  steps per host frame. The host rate still sets the scanner clock.
  The five-rate V1 survey reports a 1.00 dB spread at the nominal corner
  and 0.63 dB at 5 kHz. See [Calibration](CALIBRATION.md).
  The rotor rate of 6.9 Hz, linear plate overlap and scanner recovery
  remain empirical targets. The software fade keeps switching bounded.
- Contact bounce, matching-transformer, console tube-stage, expression-network
  and rotary constants are provisional.
- The transformer cores lean, so both intermodulation orders are present. How
  far they lean is provisional and puts the second-order product about eleven
  decibels under the third at the baseline character; the fit still works on
  the third, which is the dominant and better conditioned of the two, and the
  laboratory reports the spacing between them for a bench to contradict. See
  `docs/CALIBRATION.md`.
- The cabinet amplifier's component values are the schematic's; the valves'
  gains, plate resistance and cutoff come from their published curves and are
  provisional, as are the console's source impedance into the cabinet and the
  drivers' impedance. The sensitivity survey puts every one of those under
  0.4 dB except the drivers' (2.3 dB, through the crossover's Q) and the
  6550's cutoff (1.7 dB); the drive itself moves the sound by 8.5 dB across
  its span, which is why it is a control. The output transformer, the plate
  supply's sag and the drivers' own responses are not modelled; this
  schematic's supply is a diode bridge with a choke and an OC3-held screen
  rail, so there is little sag to leave out. The drive is the plugin's
  Cabinet Amp Drive parameter, saved with state version 22; older states load
  with it at the anchor.
- Cabinet reflections and angle-dependent filters are present, but
  their coefficients are not yet fitted to multi-angle cabinet measurements.
- The microphones are placed geometrically, in centimetres, and the delay,
  level, direction and Doppler all come from the length of the line between a
  rotor's mouth and each microphone. The radius each mouth turns at is not
  documented anywhere we can cite, so 18 cm for the horn and 12 cm for the
  drum are defaults for two controls rather than constants, on their own
  model page, because that is what an unmeasured quantity should be. The
  laboratory measures the deviation they produce against the deviation the
  geometry predicts, and the drum lands within a cent of it. The horn does
  not, by about 15 cents at the default placement, because its rotating tone
  shelf modulates phase as well as level; that is a property of the shaping,
  not of the path, and the shaping is still provisional.
- The engine is measured as sample-rate invariant from 32 to 192 kHz. A fully
  engaged console runs about 15.2x real time at 48 kHz and 3.8x at 192 kHz on
  the development machine. What remains is mostly the generator itself, which is
  inherent: 91 wheels turn whether or not anyone is playing.
