# Second Brass, the manual

*First there is a hymn, slowly, on the way there. Then somebody hits a cymbal with a screwdriver and everybody goes home dancing.*

This is for whoever plays it. How it is built is in the [README](../README.md); what was measured and what was made up is in the [engineering record](ACOUSTICS.md).

![Second Brass](screenshot.png)

## What is it, exactly?

A New Orleans street band, the modern kind: trumpets, trombones, a tenor saxophone, a sousaphone, a snare drummer and a bass drummer with a cymbal on top of his drum. There are no samples in here. There are lips. They are pushed open by a breath, the pressure runs down one, three or five metres of brass, some of it comes back from the bell and pushes them again, and if all of that agrees with itself there is a note. If it does not, there is another note, which is also how the real thing works.

What makes a brass band sound like one is loudness, and loudness is not a volume control. Sound travels a little faster where the air is already squeezed, so in a long tube the crest of a strong wave catches up with the trough in front of it, and what went in as a hum comes out as a blade. Play softly and these are warm instruments. Play hard and they tear. That is the same air doing it, not a filter that follows your velocity.

The rest is people. They come in a little late, except for the one who has the tune. They reach for a note from below, disagree about where it is and then agree, fall off it at the end, sing into the horn, and shake it when the crowd likes them. None of them is on the grid. You will find a control for that too, and you may turn it down, but then you will have bought a brass band and asked it to be a synthesizer.

## Installing

Take the archive for your system from the [releases page](https://github.com/nagualcode/secondbrass/releases).

| System | What to do |
|---|---|
| macOS (Apple Silicon) | Unzip and run `./install.sh`, or copy `Second Brass.component`, `.vst3` and `.clap` into `~/Library/Audio/Plug-Ins/Components`, `/VST3` and `/CLAP`. The plug-ins are not notarised: if macOS objects, `xattr -cr "$HOME/Library/Audio/Plug-Ins/Components/Second Brass.component"` (and the same for the other two; the script does it for you) |
| Windows (x86_64) | Copy `Second Brass.vst3` to `C:\Program Files\Common Files\VST3`, or `Second Brass.clap` to `C:\Program Files\Common Files\CLAP` |
| Linux (x86_64) | Copy `Second Brass.vst3` to `~/.vst3`, or `Second Brass.clap` to `~/.clap` |

In Ableton Live it appears under Plug-ins → Jardim Sonoro → Second Brass. There is also a standalone application, for people with understanding neighbours.

## First Sunday (in five minutes)

Key names here count middle C as C4, which is note 60. Ableton Live calls the same key C3; if in doubt, go by the numbers.

1. Load it. You get **Straight to Tape**: three trumpets, four trombones, a tenor, a sousaphone and two drummers in one room, close to the microphones, and a machine that is driven a little too hard. That is a brass band as it sounds on a record. For the street, take the next preset.
2. Press middle C. That is everybody, in octaves. Hit it harder. That is everybody, meaning it.
3. Play a chord. The trumpets take the top, the trombones the bottom, the tenor what is left. Nobody stands around: with one key all of them play it, with three they share.
4. Hold the chord and press one more key above it. The nearest voice goes there and takes the note along; let go and it comes back. That is how you play a tune over a chord with one hand.
5. The left hand: from E1 (28) up to the split there is a sousaphone, one note at a time. Below it are the drums: bass drum on C1 (24), snare on D1 (26), the screwdriver on the cymbal on D♯1 (27), and on C♯1 (25) everybody who walks behind the band claps.
6. Push the mod wheel. First a vibrato, and past the middle they shake. Lean on the keys (aftertouch) and they start to growl.
7. Hold the soft pedal (CC 67) and let go of a chord. It falls down the stairs.
8. Click on a trumpeter in the picture. He goes home. Click on the hole he left and he comes back, no questions asked.

Then drop one of the MIDI files in [`tunes/`](../tunes) on the track. They are written for the channels below and play the whole band. *Burgundy Street, Lights Down* takes five minutes and lets everybody in one after the other: first a bass drum, in the end all of them, and in between nothing but hands and a cowbell.

## One keyboard, nine people

**Keyboard** decides what the keys mean.

| Keyboard | Keys |
|---|---|
| Band | up to D♯1 (27) drums, E1 (28) to the split sousaphone, from the split up all the horns |
| Horns | all horns, everywhere |
| Trumpets, Trombones, Tenor, Sousaphone | that section alone |
| Drums | General MIDI, more or less |

With **Channels** on, these MIDI channels go straight to a section, whatever Keyboard says. Every other channel follows Keyboard.

| Channel | 2 | 3 | 4 | 5 | 6 | 10 |
|---|---|---|---|---|---|---|
| | trumpets | trombones | tenor | sousaphone | all horns | drums |

The two drum maps:

| | Band, left end of the keyboard | Drums, and channel 10 |
|---|---|---|
| Bass drum | C1 (24) | 36 |
| Bass drum, left in the head | B0 (23) | 35 |
| Shell | – | 41, 43 |
| Snare | D1 (26) | 38 |
| Rim shot | A♯0 (22) | 40 |
| Side stick | G♯0 (20) | 37 |
| Press roll, as long as a breath | A0 (21) | 45, 47 |
| Cymbal, screwdriver | D♯1 (27) | 46, 51, 59 |
| Claps | C♯1 (25) | 39 |
| Cymbal, held | F0 (17) | 42, 44 |
| Cymbal, hit properly | F♯0 (18) | 49, 52, 55, 57 |
| Cymbal, on the dome | – | 53 |
| Cowbell | G0 (19) | 56, 67 |
| Cowbell, with the hand on it | D♯0 (15) | 68 |
| Tambourine | E0 (16) | 54 |

**What the hands and feet do**

| | |
|---|---|
| Velocity | Strength of the breath: louder, and brighter because louder |
| Pitch wheel | Bend, as far as Bend says |
| Mod wheel (CC 1) | Vibrato up to the middle; past it, a shake: up to the next note the horn has and back, the faster the further |
| Aftertouch, channel or per key | Growl |
| Breath, expression (CC 2, 11) | The breath itself. A wind controller works; so does an expression pedal. Ignored until it is moved for the first time |
| Sustain (CC 64) | Keeps the notes |
| Soft pedal (CC 67) | What is let go of falls |

## The picture

Seven houses, and the band in front of them.

- **A person** plays, or has gone home. Click to change that. The pale ones are free seats: up to four trombones and three trumpets, and eight people who clap.
- **The disc** on each wall is the mixer. Up and down is loud and soft, left and right is left and right. The star next to the bass drummer is his cymbal. The cowbell goes with the snare, the tambourine with the people who clap.
- **What grows out of the bells** is sound. It is as large as it is loud.
- **The lettering on the sousaphone** is where the name of the band goes. It is the only advertising there is.

The colours belong to the place: paper for the studio, night for the club, noon for the street, concrete for the bridge.

| | | |
|---|---|---|
| ![Club](screenshot-club.png) | ![Bridge](screenshot-bridge.png) | ![Studio](screenshot-studio.png) |

## The cut-outs, explained

Every control is a piece of cut paper that shows what it does. Two rules hold for all of them:

- **The dot can be moved.** So can the whole drawing: take hold of it and pull.
- **Every name can be dragged like a knob**: up is more. Hold Shift for small print, double-click for the factory setting.

What has gone pale does nothing just now. The window takes any size; small ones show one group at a time.

**Keys**

| Control | The drawing | What it does |
|---|---|---|
| Keyboard | a word | See above. |
| Voicing | five dots on a string, or one | **Section**: all horns share the keys you hold. **Solo**: one player to a key, whoever it suits best. |
| Overlap | an arc, or a stack | **Slur**: a key pressed over a held one is where the nearest voice goes next, on the same breath. **Stack**: every key finds players of its own. |
| Octaves | a large dot and a small one | Horns that double a note take the octave that suits them. Off, all of them play the key you pressed. |
| Split | two halves of a keyboard | The lowest key of the horns, in Band. |
| Bend | a bow | Range of the pitch wheel, 1 to 12 semitones. |
| Channels | piano keys, one of them red | MIDI channels go to sections, see above. |
| MPE | a hand | One channel per note, with a bend (48 semitones) and a pressure of its own. Channels is off meanwhile. |

**Playing**

| Control | The drawing | What it does |
|---|---|---|
| Blow | a sun | Everybody plays harder, or softer, than your velocities say. From Whisper to On fire, and with all that it changes in the sound. |
| Tongue | a round thing that grows a point | How a note begins: breathed, or spat. |
| Slide | the way between two notes | How long a slur takes. Trombones take longest; it is their job. |
| Scoop | the way into a note | How many notes start below themselves, and how far. Most never do; the others mean it. |
| Fall | the way out of it | Where a note goes when you let go. |
| Vibrato, Rate | a wave: its height, and further along its length | In cents either side, and times a second. It starts when the note has settled. |
| Growl | teeth | A voice in the throat, next to the note and never quite in tune with it. |
| Swell | a bar that grows | Hit, drop back at once, and grow. Hold the chord and wait for it. |
| Loose | six squares, more or less in line | How far from each other they are, in time, in tune and in temper, and how much a held note trembles; and how well those behind them clap together. At 0 nobody has ever been nervous. Between 35 and 60% they are as far apart as a good band on a good day. |
| Air | a cloud | Breath that did not become a note. |
| Brass | a wave leaning forward | How much a loud wave steepens on its way down the tube. 100% is the horns as built. At 0 the air has forgotten how. |
| Aim | a bell, from the front to the side | Where the bells point: at you, past you, aside, up the street. |
| Pitch | a tuning fork | Concert pitch, 415 to 466 Hz. |

**Drums**

| Control | The drawing | What it does |
|---|---|---|
| Bass | a hoop | Tuning of the bass drum, in semitones. |
| Muffle | a drum with something in it | Something in it. At 0 it rings for three seconds, as built; at 100% it is a thud. |
| Snare | a small drum | Tuning of the snare. |
| Wires | wires | At 0 they are thrown off, and it is a small drum. From there, loose to tight. |
| Cymbal | rings | How long it rings. |

**Place**

| Control | The drawing | What it does |
|---|---|---|
| Place | a word | **Studio**, **Club**, **Street** (wooden houses on both sides) and **Bridge** (the concrete over the avenue where every parade stops to hear itself). |
| Room | an arch | How much of it you hear. |
| Distance | somebody on a road | From arm's length to the end of the block. |
| Glue | two circles that overlap | What a record does to a band: a compressor over all of them, and a machine that takes the points off the peaks. Denser and louder. At 60% it is a record. |
| Output | a ladder; the long rung is 0 dB | Final level. Above 0 dB it goes into the Glue, below it takes down what comes out. |

## The presets

| Category | |
|---|---|
| **Second Line** | The whole band: on a record, on the route, eight deep, under the overpass, in a small bar at one in the morning, two hours in, and lighter on its feet |
| **On the Way There** | The slow ones: the hymn before the turn, a low choir, one player to a key |
| **Sections** | Horns only: stabs, the hit that drops and grows, shakes, gravel, long tones |
| **One at a Time** | One trumpet, one trombone, the tenor, the sousaphone, the two drummers |
| **Far Out** | Further away than advised |

A preset sets everything, the people included.

## Recipes

- **The hit.** Swell at 100%, Tongue high, a chord held for a bar. Let go with the soft pedal down.
- **A riff that sounds like six people.** Section, Octaves on, one finger, short notes, Loose around 40%. One finger is the point: they play in octaves, they come in one after the other, and nobody is late enough to be blamed.
- **A slow hymn.** Slow Walk. Four voices, legato, so that every change is a slur. The inner voices move by themselves if you move one key at a time.
- **Call and answer.** Channel 2 for the trumpets, 3 for the trombones. Give each the last note of the other.
- **The beat.** Bass drum on one, and then not where you expect it: a bit after two, on the "and" of three, and hard on four. Cymbal in straight eighths against it, snare pressing rolls between them. Somewhere between straight and swung; if you can name the subdivision, it is wrong.
- **The place where the drums stop.** C♯1 on every beat, and nothing else but the cowbell in sixteenths: open where it matters, with a hand on it (D♯0, or 68) where it does not. Then one line for the trumpets, and wait before anybody answers.
- **A sousaphone that does not sound like a bass.** Leave gaps. They have to breathe.

## Questions occasionally asked

**Why is it so loud?** It is a brass band.

**Why did the note crack / land somewhere else?** You asked for something at the edge of the instrument, or changed your mind in the middle of it. The lips had an opinion.

**Can I have only the brass from this and my own drums?** Send both drummers home, or set Keyboard to Horns.

**Can each section have its own track?** One instance per section, or one instance and MIDI channels 2 to 6. There is one stereo output.

**Why does the second trumpet come in late?** He does that. Loose at 0 makes him stop.

**Does it swing?** You do.
