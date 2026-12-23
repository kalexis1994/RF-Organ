# RF-Organ

![RF-Organ instrument](package/branding/banner.png)

RF-Organ is a tonewheel organ for RackForge inspired by the Hammond B-3 and Leslie rotary speakers. It has upper and lower manuals, a pedalboard and a rotary cabinet. The drawbars set the mixture of harmonics. Scanner vibrato and chorus add motion before the sound reaches the cabinet.

## Install

RF-Organ is included in the RackForge Standard bundle. To install it separately, download `RF-Organ.rfplugin` and choose **Install plugin** in RackForge's **Plugin Manager**. [Download RF-Organ](https://github.com/kalexis1994/RF-Organ/releases/latest)

## Start playing

Open **RF-Organ** in PLAY and pick one of its 42 factory programs.

- **Straight 888** gives you the sound of the first three drawbars with a direct signal.
- **Chorale 888** adds C3 scanner chorus and slow rotary movement.
- **Jazz Trio** gives you soft third-harmonic percussion and a registration for left-hand bass.

Pull the lower-pitched drawbars for body and bring in the higher ones for bite. Use percussion for an accent at the start of a phrase. With the cabinet engaged, switch from **Chorale** to **Tremolo** during a held chord to hear the rotors speed up.

### Player Sessions

The fifth bank adds four performance profiles. Switch between each pair with the same expression setting. Each new program keeps the default rotary pedal behavior.

| Program | Compare with | Try playing |
| --- | --- | --- |
| Club Oak | Jazz Trio | Release all keys before a short pickup, then connect the next two notes. Listen for the percussion returning. |
| Sunday Lift | Gospel Full | Hold a wide chord, tap the speed pedal and open the swell. Listen for the top voices as the horn speeds up. |
| Night Glass | Ballad Chorus | Overlap two soft chords with the swell halfway open. Listen for the attacks under C2 chorus. |
| Iron Stack | Full Shout | Alternate clipped fifths with sustained octaves and switch from fast to slow. Listen for the bass under drive. |

The [listening protocol](docs/PLAYER_SESSIONS.md) covers the blind comparisons, raw renders and MIDI performance import.

### Rotary Space

The sixth bank keeps the same 888 registration, C3 chorus and slow cabinet
across five microphone setups. Try **Studio Center** for the original drum
pickup, **Open Drum** for a spaced front pair, **Twin Sides** for opposing
microphones or **Room Arc** for stronger reflections. **Twin Room** combines
the opposing pairs with Room Arc's reflections. Hold the same chord
and tap the speed pedal to hear the horn and drum change speeds.

The [Rotary Space comparison](docs/ROTARY_SPACE.md) includes a blind
listening page with a mono switch and three synchronized passages.

### Rotary Character

**Character Central** and **Character Twin** each offer Organic, Bloom,
Velvet, Ensemble, Fusion and Velvet Ensemble. The last program sends
the three Ensemble voices through the Velvet amplifier setting. Compare them
with the original Studio Center and Twin Sides programs using the
[synchronized listening room](docs/ROTARY_CHARACTER.md).

## Connect a controller

| MIDI | Assignment |
| --- | --- |
| Channel 1 | Upper manual |
| Channel 2 | Lower manual |
| Channel 3 | Pedalboard |
| CC11 | Expression pedal |
| CC1 | Chorale below 64 and Tremolo from 64 |
| CC64 | Switch rotary speed with a pedal press or hold it to stop the rotors by default |

Use the on-screen drawbars to shape each manual independently. The **Sustain Pedal** setting changes what CC64 does.

## License

RF-Organ is distributed under GPL-2.0-or-later. [License](LICENSE) · [Notices](THIRD_PARTY_NOTICES.md)
