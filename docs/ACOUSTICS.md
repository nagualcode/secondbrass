# How it works, and how we know

The engineering record: what is computed, where each number comes from, how the
result compares with recorded players, and what was tried and dropped. What is
still approximate is in the [roadmap](../ROADMAP.md).

Every claim carries a label:

| Label | Meaning |
|---|---|
| **[MEASURED]** | Measured by us, on a recording or on the engine |
| **[ART]** | From a paper or a textbook, see [§13](#13-sources) |
| **[PAT]** | From a patent |
| **[MAN]** | From a maker's catalogue |
| **[INFER]** | Deduced from the above |
| **[DESIGN]** | A decision, not a fact |

```text
 key ─► who plays it ─► player ─► lips ⇄ cup ─ throat ⇄ tube ⇄ bell ─► street ─► glue ─► out
                        (tongue,   (one     (two lumps)  (delay) (16 + 14
                         breath,    mass)                         resonances)
                         arm)      reed ⇄ mouthpiece ⇄ cone ⇄ holes
                                   stick, mallet, screwdriver ⇄ skins, wires, bronze
```

Contents: [1 The band](#1-the-band) · [2 The tube](#2-the-tube) ·
[3 The bell](#3-the-bell) · [4 The lips](#4-the-lips) ·
[5 The loud wave](#5-the-loud-wave) · [6 Finding the mouths](#6-finding-the-mouths) ·
[7 The tenor](#7-the-tenor) · [8 The drums](#8-the-drums) ·
[9 The players](#9-the-players) · [10 The street and the balance](#10-the-street-and-the-balance) ·
[11 Checks](#11-checks) · [12 What it costs](#12-what-it-costs) ·
[13 Sources](#13-sources) · [14 Tried and dropped](#14-tried-and-dropped)

## 1. The band

A present-day New Orleans brass band is eight to ten people: two or three trumpets,
two or three trombones, a tenor saxophone, a sousaphone, a snare drum and a bass
drum. The published stage plot of one of them lists two trumpets, two trombones,
tenor, sousaphone, bass drum and snare; that is the line-up a new instance starts
with [ART]. The bass drummer has a cymbal on top of the drum and plays it with the
other hand and a screwdriver; before that it was a coat hanger [ART].

## 2. The tube

| As built | Trumpet | Trombone | Sousaphone | |
|---|---|---|---|---|
| Pitch | B♭ | B♭ | BB♭ | |
| Bore | 11.7 mm (.459") | 12.9 mm (.508") | 18.6 mm (.734") | [MAN] |
| Bell | 123 mm (4⅞") | 203 mm (8") | 660 mm (26") | [MAN] |
| Length | 1.35 m | 2.78 m | 5.62 m | [INFER] |
| Cup: width, depth, throat | 16.2, 11.8, 3.7 mm | 25, 23.5, 6.6 mm | 32.6, 36, 8.4 mm | [MAN] |
| Resonances 2 to 8 against the harmonic series, cents | +15 +13 +22 +16 −3 −17 −6 | +8 +8 +9 +26 0 +7 +7 | −1 +1 +17 +18 +9 +1 −4 | [MEASURED] on the bore |

The makers publish bores, bells and mouthpieces, not tapers. Those were found the
way a maker finds them: `tools/bore.py shape` moves the lead pipe, the cylinder
and the flare about until the resonances line up. The trombone is the small tenor
that people carry in a parade, not the wide one of an orchestra.

`tools/bore.py` cuts a bore into slices of two or three millimetres, gives each
its friction and its loss of heat to the wall (Kirchhoff), lets the wavefronts
bulge in the flare, and multiplies them together [ART]. In the plug-in the
cylinder is a delay of the right length with its losses taken together at the
end; a longer slide or a pressed valve loses more treble than bass, which is a
shelf that moves with the tube. The sousaphone has no cylinder to speak of behind
the valves: it is a cone 3.8 m long, a delay with one more reflection at its
narrow end [ART].

Cup and throat are two lumps, air that is squeezed and air that is pushed,
trimmed until the horn seen from the lips has the peaks of the whole bore. That is
their weak point: the trumpet's own 4th and 5th resonances end up 65 and 50 cents
high, where the bore has them 22 and 16. The player puts it right with the length
of the tube ([§11](#11-checks)).

Above some pitch (1.6 kHz for trumpet and trombone, 550 Hz for the sousaphone) a
throat is no longer short, and waves pass it as waves: a double zero in what goes
down the tube, not in what the lips feel.

## 3. The bell

What a wave meets at the beginning of the flare depends on its length: long ones
turn round, short ones walk out, and those in between take their time. Both
halves of that come from the bore, the open end after Silva and others (Levine
and Schwinger beyond their range) [ART]:

- **what comes back** is fitted by 12 to 16 poles and has to be right in phase,
  because the lips play against it;
- **what gets out** is fitted by 14, as pressure at one metre averaged over all
  directions.

The fit is vector fitting (Gustavsen and Semlyen) [ART], and each pole runs as a
rotation, exact at any sample rate. Two patents do the same with other means: a
truncated infinite response for the slow swell of a bell's reflection [PAT US
6,284,965], and a bell as a filter in a loop with a lip model [PAT US 5,272,275].

**A sampled resonance is not a resonance.** Taken sample by sample, each pole
answers a little too much at the bottom, and fourteen of them together let bass
through a trumpet's bell that never left a trumpet: up to 28 dB too much at 200 Hz.
Each pole now gives back at 0 Hz exactly what it added. The recordings showed it;
no test had [MEASURED].

What a microphone in front of the bell hears is not the average over all
directions, and the rest of the model has its own faults. Ten numbers per horn,
dB at ten frequencies, the same for every note and every strength, stand for all
of that (`COLOUR` in `tools/bore.py`) [MEASURED, [§6](#6-finding-the-mouths)].

## 4. The lips

One mass on a spring, pushed open by the breath: the outward-striking lip of
Elliott and Bowsher, with one degree of freedom [ART].

```text
h″ + (ω/Q) h′ + ω² (h − h₀) = ω² g (p_mouth − p_cup)          the gap h
u  = w h √(2 |Δp| / ρ)                                         a jet through it
```

It is solved with the cup it fills, in closed form, at 96 kHz (88.2 for hosts in
that family). When the lips meet, the spring gets stiffer; it does not stop them.
Four horns run side by side in one register.

Nothing tells them to buzz. They do because of what comes back from the bell, near
the resonance of the tube that they are closest to, a little above their own
frequency. That is also why a lip that is slightly off gets another note entirely,
and why a table of which key goes on which resonance is part of the instrument
(`mouth.rs`): 2 to 6 for a trumpet up to F5, 7 and beyond above it.

| At the middle of each range, mf | Trumpet | Trombone | Sousaphone | In papers [ART] |
|---|---|---|---|---|
| Breath | 6.2 kPa | 2.9 kPa | 3.1 kPa | 2.5 to 5 kPa, trumpet |
| Gap at rest | 0.09 mm | 0.25 mm | 0.83 mm | 0.29 mm, trumpet; 0.5 mm, trombone |
| Q | 10 | 7 | 12.5 | 7, trombone |
| Width | 6.2 mm | 9.9 mm | 15 mm | 12 mm, trombone |
| Lips against the note | 0.84 | 0.84 | 0.84 | below it, for lips that open outwards |

The numbers came out of [§6](#6-finding-the-mouths); the last column is there to
see whether a mouth could look like that. The trumpet's gap is a third of the
published one, under more breath.

From some height on (B♭5 for the trumpet) a bell sends too little back for the lips
to lean on, and the lips have to know the note by themselves; the table called
`alone` says from where and how well.

## 5. The loud wave

Air that is squeezed is hotter, and sound is faster in it. In a long narrow tube
at fortissimo the crest of a wave catches up with the trough in front of it, and
what leaves the bell has a corner: that is the blare. The lips were filmed at
extremely loud playing, and it is not in them [ART, Stevenson and others 2009;
Msallam and others 2000].

A crest of 1 kPa arrives this much sooner than silence would:

| Trumpet | Trombone | Sousaphone |
|---|---|---|
| 25 µs | 53 µs | 63 µs |

(γ+1)/2 times the path over ρc³, with the path shrunk where the tube is wide [ART].
On its way out the wave passes sixteen short sections; in each, every sample moves
by as much as it is high (Lax and Wendroff), and the walls take a little of the
edge off, which keeps the corner from ringing [ART, after Cooper and Abel, and
Berjamin and others]. Only the wave that goes out does this; the one that comes
back is weak, and is let off [DESIGN].

**Brass** on the panel is this distance and nothing else: 0 is a horn in which
sound has one speed.

## 6. Finding the mouths

The lips of recorded players were not measured by anybody. So the model was given
the notes instead: it plays them, the harmonics are compared, the mouth is changed,
and again, a few thousand times per horn (CMA-ES, an evolution strategy), with one
smooth law per number for all notes and strengths of an instrument.

| | Recording | Notes × strengths | What is left, rms per harmonic | |
|---|---|---|---|---|
| Trumpet | University of Iowa, dry room | 8 × pp, mf, ff | 2.2 dB | [MEASURED] |
| Trombone | the same | 8 × pp, mf, ff | 2.4 dB | [MEASURED] |
| Sousaphone | an old tuba, close | 7 × three layers | 3.7 dB | [MEASURED] |
| Tenor | a tenor, close | 17 × two layers | 5.0 dB | [MEASURED] |

"What is left" is after one curve per instrument has been taken out, the `COLOUR`
of [§3](#3-the-bell).

**Is this DDSP?** Differentiable signal processing [ART, Engel and others] was
considered, for two jobs. As a sound, a network that shapes harmonics and noise:
not needed, since what it would have to learn (how loud changes bright, how a note
begins, what a slur does between two notes) falls out of the lips and the tube.
As a way to find numbers, gradients through the model: a horn that jumps from one
resonance to the next has no gradient worth following, which an evolution strategy
does not mind. So there is no network in here, neither in the plug-in nor behind
it.

## 7. The tenor

The same idea turned round: the breath pushes the reed shut. The cone has lost its
tip, and has all its harmonics only as long as somebody puts the air of the tip
back, which is what the mouthpiece is for [ART].

```text
b p′ = u + 2g − p − i       i′ = a p        a = c/x₀    b = x₀/3c     x₀ = 0.24 m
```

`p` in the mouthpiece, `g` what comes back from the holes, `i` the flow into the
mass of air at the narrow end, `u` the jet past the reed.

- **Holes.** A row of open holes sends back what is slower than its corner and
  lets out the rest. One filter of two poles, from 1.1 kHz, that rises with the
  note and a little with strength. What it does not send back is what one hears.
- **Two registers.** Up to B3 the cone is half a wave long. From C4 on a small
  hole near the top spoils the lowest resonance, and the reed takes the octave: two
  notches, one at half the pitch and one at one and a half times it. With the first
  alone, C4 to E4 growled by themselves.
- **Loud** is a stiffer lip on a wider reed under more breath, in the proportion
  that leaves the wave its shape; what is left over makes it brighter. Moving any
  one of the three alone lands in another register.

- **No two fingerings are alike.** The cone has the same hole at every length; a real
  one has other holes open for every key, some of them forked, and the first harmonics
  of one note say little about those of the next. What recorded notes have over the
  model, less what depends on frequency alone, is a table of sixteen harmonics for each
  key, and narrow bands that ride on the harmonics apply it (`fingers.rs`). One more
  number per key makes the note as loud as it was without [MEASURED].
- **The reed speaks at once.** A bore at rest takes four or five periods to build a note
  up, and may try another register first. So a note begins with a third of its own wave
  in the bore already, a push on the breath of 14 ms, and vents that are narrower for the
  first 50 ms [DESIGN].
- **Air** is heard only once the reed cuts it up. A steady jet into the bore hissed
  between the harmonics.

It is still the least exact of the horns. Reed and cone alone are 5 dB off per harmonic
after one curve, and from the softer layer of the recording to the louder one their top
octaves gain 3 to 8 dB less than the real ones do. Note by note, with no curve taken out,
the tenor of 0.1.0 was 8.5 dB off the recorded notes; with its fingerings it is 5.1
[MEASURED]. The table was read from the same notes, so that says how well it is applied,
not how well it was guessed.

## 8. The drums

The engine of [Tambook](https://github.com/nagualcode/tambook), whose own record
explains the skins, the air between them, the blow and the wires. Other drums:

| | As built | |
|---|---|---|
| Bass drum | 24 × 13", two coated heads, felt under the struck one, 70 Hz; a mallet of 170 g | sizes [MAN], pitch [INFER] |
| Snare | 14 × 5½", coated over film, 212 Hz, eight wires; a stick of 20 g effective | [MAN], [INFER] |
| Cymbal | 14", 384 modes after `f = 36 (m + 2n)^1.7`, struck by 16 g of steel | law [ART], numbers [INFER] |
| Cowbell | twelve modes, the two loud ones at 562 and 845 Hz | [INFER] |
| Claps, tambourine | many small collisions at random | [ART, after Cook] |

Octaves against the whole stroke, dB [MEASURED]; T60 in seconds:

| | | 63 | 125 | 250 | 500 | 1k | 2k | 4k | 8k | 16k | T60 |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Snare | ten recorded strokes, three drums | −39 | −18 | −2 | −8 | −15 | −14 | −15 | −17 | −28 | 0.28 at 700 Hz, 0.32 at 6 kHz |
| | model | −21 | −12 | −2 | −7 | −15 | −17 | −14 | −20 | −30 | 0.31, 0.30 |
| Cymbal | six recorded strokes with a stick, two suspended cymbals | −40 | −43 | −17 | −8 | −11 | −7 | −6 | −8 | −13 | 5.8 at 2 kHz, 1.9 at 6 kHz |
| | model | −74 | −38 | −33 | −27 | −13 | −7 | −3 | −6 | −20 | 3.1, 2.5 |

The cymbal is meant to differ: this one is smaller and thicker than what hangs in an
orchestra, it is bolted to a drum, and it is heard from across the street. Its
treble was set on the concerts of [§10](#10-the-street-and-the-balance), since there
is no recording of one by itself that we know of. So was how long it rings: with 1.6
times the first guess, and 4 dB less of it, the whole band moves more like the
recorded ones ([§11](#11-checks)).

Wires at 0 hang 3 mm below the head, which never gets there: a small drum, with 30 dB
less treble a tenth of a second after the stroke [MEASURED].

The recorded bass drums at hand belong to orchestras. What was used instead are bare
strokes in the recorded concerts, before the sousaphone comes in: pitches between
50 and 95 Hz, 10 dB down after 50 to 150 ms, 20 after 100 to 380. The model with its
default pillow: 70 Hz, 134 and 272 ms [MEASURED].

## 9. The players

Everything here is [DESIGN], held against what is known about people playing
together [ART].

| | Trumpet | Trombone | Tenor | Sousaphone |
|---|---|---|---|---|
| A slur of a semitone, of an octave; Slide at 0 | 18, 26 ms | 50, 95 ms | 12, 18 ms | 26, 40 ms |
| The same; Slide at 1 | 60, 160 ms | 170, 420 ms | 50, 140 ms | 90, 220 ms |
| Deepest scoop, in semitones | 1.6 | 3.2 | 2.0 | 1.8 |
| Fall | 9 | 8 | 7 | 9 |

- **Slurs.** A trombone stays on its resonance if the arm can get there, and that
  is a smear. Everybody else, and a trombone with too far to go, takes a step of
  the ladder half way: the horn shuts for some 4 ms, the lips are given the new note
  as if they had just been tongued a little, and there is nothing in between to get
  stuck on. Without that, one slur in nine ended 50 to 130 cents from its note.
- **Attacks.** Lips at rest need time to talk themselves into a note, the low ones
  most of all. The tongue here lets go of lips that are already moving and a tube
  that already holds some of the wave. **Tongue** is how much of it.
- **One note after another.** The tongue comes up first; until it has shut the horn,
  the last note is what is heard, with its own key, tube and strength. Then
  everything changes at once, where nobody hears it. A horn that still rings when
  the next key is pressed is shut in the same way, in 4.5 ms.
- **Nobody is quite still.** Breath and pitch tremble, by much the same in every octave
  from two to forty times a second, as they do in recorded notes that were meant to
  be steady ([§11](#11-checks)). At *Loose* 0 they do not.
- **The ear** corrects a note that is there, never one on its way to another.
- **Late.** By up to 30 ms at the far end of *Loose*, a habit of each player, with a
  little chance on top. Somebody is always on time.
- **Out of tune.** A seat of its own (7 cents, standard deviation), a start that
  misses by 6 to 32 cents depending on *Loose* and is put right in 85 ms, and a mind
  that wanders.
- **Shake.** The lips take a step of the ladder, as in a slur, and the fingers stay
  where they are: as long above as on the note, six to seven times a second. That is
  a fourth low down and a whole tone high up. Where it would be a fifth or more, the
  horn itself is shaken, by a semitone; a tenor has a jaw, for one and a half.
- **Bends.** A bent note is the note that it is bent to, tube, lips and all, and where
  that has a resonance of its own the lips take the step.
- **Falls** go down the ladder without being asked. Lips can be blown ever less and still
  sound; a reed stops, so the tenor goes on blowing and it is what comes out that ebbs.
- **Knobs, wheels and pedals** come in steps and leaps, and people do not: they follow
  in two goes of 7 ms. What only matters when a note begins or ends is left alone in
  between.
- **Growl.** A voice an octave below the note, 4½ % off, that opens and shuts the
  breath. Two pitches in one pipe do the rest.
- **The sousaphone** lets go of a note a little by itself: bass lines are plucked,
  not bowed.

## 10. The street and the balance

Four places, with the engine of Tambook and other shapes [DESIGN]: a studio, a club,
a street between two rows of wooden houses, and the concrete under the interstate,
where parades stop because of what it does to the horns.

| | Studio | Club | Street | Bridge |
|---|---|---|---|---|
| T60, middle | 0.38 s | 0.78 s | 1.15 s | 2.7 s |
| First reflection | 3 ms | 4 ms | 8 ms | 9 ms |

How loud each section stands was set on recorded concerts: nine tunes by four New
Orleans bands, broadcast or taped from the audience between 1993 and 2015. *Dumaine Street Strut* with the first preset, third octaves against
the whole, dB [MEASURED]:

| | 50 | 63 | 80 | 100 | 125 | 160 | 200 | 250 | 315 | 400 | 500 | 630 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Concerts, median | −15 | −17 | −12 | −11 | −14 | −16 | −14 | −14 | −12 | −13 | −13 | −11 |
| Model | −18 | −9 | −12 | −14 | −11 | −10 | −12 | −13 | −13 | −12 | −13 | −13 |

| | 800 | 1k | 1.25k | 1.6k | 2k | 2.5k | 3.15k | 4k | 5k | 6.3k | 8k | 10k |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Concerts, median | −14 | −15 | −15 | −16 | −16 | −17 | −20 | −21 | −21 | −24 | −28 | −32 |
| Model | −16 | −16 | −12 | −17 | −15 | −17 | −20 | −21 | −22 | −24 | −27 | −31 |

2.5 dB rms from 40 Hz to 10 kHz. What stands out is the bass, at 63 and 160 Hz: one
tune has one bass line and one drum, nine have many. The peaks stand 22 dB above the
mean; in the concerts, 12 to 22, some of them through a limiter.

A compressor on the whole and a ceiling that is a straight line up to −3 dBFS. At
88.2 kHz and above the band still plays at 44.1 or 48 and is upsampled.

## 11. Checks

**In tune.** Nothing in the model knows a pitch. `secondbrass-render tune` plays
every key at four strengths and writes down how long the tube has to be; the player
listens to the rest and corrects it. Held notes end within 2 cents of where they
should be: E3 to C♯6 on the trumpet, B1 to D5 on the trombone, G1 to B♭3 on the
sousaphone. Below that the sousaphone is off by up to 4. The tenor is within 2 from
B♭2 up, save a few keys within 4, and within 6 at the bottom [MEASURED].

**On the right resonance.** Every key at eight strengths (the tenor: four), and slurs
of fourteen sizes up to an octave from every other key, at two [MEASURED]:

| | Notes astray | Slurs that end more than 15 cents off |
|---|---|---|
| Trumpet | 0 of 288 | 1 of 400, by 22 cents |
| Trombone | 0 of 336 | 0 of 464 |
| Sousaphone | 9 of 296, D1 to F1, rough rather than wrong | 18 of 380, nearly all below B1, by up to 28 cents |
| Tenor | 0 of 136 | 0 of 408 |

**Nothing ticks.** Above 5 kHz, the seam between two notes against the louder of the
two, dB [MEASURED]. What is left at the far end is not a tick but a smear that
blares half way, or the accent of a tongued note:

| | How many | Median | 9 in 10 below | Worst |
|---|---|---|---|---|
| Slurs, brass | 538 | −1 to 0 | +2 | +12 |
| Slurs, tenor | 408 | +1 | +6 | +11 |
| Tongued on the heels of the last, brass | 282 | +2 to +3 | +8 to +13 | +21 |
| The same, tenor | 408 | 0 | +5 | +12 |
| 10 to 120 ms after the last has stopped, all four | 1704 | −8 to 0 | +7 | +11 |

The same with every knob, wheel and pedal moved all the way at once, in the middle of a
chord and in the middle of a fall, and with drums that are tuned while they ring: tested
on every build.

**Bends and shakes.** Two semitones up, at once, on every key: the new pitch is there within
12 cents after 25 ms on the trumpet, 35 on the trombone and 40 to 70 on the sousaphone,
medians, and what it sounds like then is within 0.7 dB rms of the same note played
straight. On the way the treble sticks out by 5 dB on the trumpet, and by 12 at worst. A
shake has 43 to 50 % of its time on the note itself, and no more treble than the brighter
of its two notes, give or take 4 dB [MEASURED].

**Peaks.** Only the strengths of the harmonics were ever fitted, not how they lie to each
other. How far the crest of the wave stands above its level depends on both, dB within
25 ms, median of held notes [MEASURED]:

| | Soft | Middling | Loud |
|---|---|---|---|
| Trumpet, recorded → model | 7.7 → 8.2 | 8.7 → 8.7 | 8.8 → 11.2 |
| Trombone | 8.6 → 9.5 | 11.2 → 12.2 | 16.0 → 15.7 |
| Old tuba → sousaphone | 8.9 → 11.2 | 11.0 → 12.3 | 12.8 → 13.7 |
| Tenor | | 6.4 → 7.1 | |

The 16 dB of a loud trombone are its shock wave, and nobody had to ask for them.

**A held note is not still.** What changes between two and forty times a second, median
over all notes, mf for the brass [MEASURED]:

| | Pitch, cents | Level, dB | Harmonics 1, 2, 4, 8, dB |
|---|---|---|---|
| Trumpet, recorded | 1.2 | 0.07 | 0.08, 0.08, 0.09, 0.26 |
| model | 1.1 | 0.11 | 0.06, 0.10, 0.17, 0.69 |
| Trombone, recorded | 1.5 | 0.10 | 0.09, 0.09, 0.12, 0.23 |
| model | 1.7 | 0.10 | 0.08, 0.08, 0.11, 0.21 |
| Tuba, recorded | 1.9 | 0.26 | 0.19, 0.21, 0.39, 1.23 |
| Sousaphone, model | 2.5 | 0.17 | 0.16, 0.18, 0.21, 0.33 |
| Tenor, recorded | 0.7 | 0.11 | 0.08, 0.22, 0.51, 0.72 |
| model | 0.7 | 0.06 | 0.07, 0.05, 0.16, 0.60 |

**In the family.** Nineteen cepstral coefficients of every 46 ms, compared by their means
and covariances (Fréchet distance). It says how often which colours occur, and nothing
about the music [MEASURED]:

| Median distance to the nine concerts | Colour | How it moves, frame to frame |
|---|---|---|
| Each of the concerts, to the other eight | 4.4 to 7.4 | 0.9 to 1.2 |
| *Dumaine Street Strut*, first preset | 4.7 | 1.7 |
| the same, other presets of the whole band | 4.7 to 5.5 | 1.5 to 1.9 |
| its snare alone; its trombones alone | 8; 10 | |

In its colours the band is as close to the recorded ones as they are to each other. In
the way it moves it is not: treble and bass come and go more than they do there, and
the fine detail changes less. Some of that is the tune, some the crowd, some ours.

**Loud is bright.** Middle of each range, soft key to hard key, at one metre
[MEASURED]:

| | Level | 8th harmonic against the 1st |
|---|---|---|
| Trumpet, B♭4 | 89 → 106 dB SPL | −41 → −8 dB |
| Trombone, B3 | 80 → 102 dB SPL | −38 → −3 dB |
| Sousaphone, B♭1 | 89 → 97 dB SPL | −6 → −4 dB |
| Tenor, G♯3 | 78 → 95 dB SPL | −27 → −8 dB; its fingering adds 2 |

**Breath.** What lies between the harmonics of a held note against the harmonics, dB, in
octaves from 200 Hz, with *Air* where it stands when the plug-in opens [MEASURED]:

| | 200 | 400 | 800 | 1600 | 3200 | 6400 |
|---|---|---|---|---|---|---|
| Trumpet, recorded | | −44 | −39 | −34 | −29 | −17 |
| 0.1.0 | | −37 | −33 | −27 | −15 | 0 |
| now | | −52 | −48 | −42 | −30 | −14 |
| Trombone, recorded | −42 | −34 | −30 | −25 | −18 | −8 |
| 0.1.0 | −53 | −45 | −40 | −32 | −16 | 0 |
| now | −61 | −55 | −50 | −42 | −26 | −8 |
| Tenor, recorded | −33 | −41 | −34 | −30 | −22 | −18 |
| 0.1.0 | −48 | −45 | −31 | −20 | −12 | −4 |
| now | −54 | −51 | −37 | −29 | −19 | −12 |

The treble decides, for down there a recording has its room in it as well. Up there
0.1.0 had as much breath as note. The sousaphone stays as it was: the tuba at hand says
nothing above the hiss of its room.

**Beginnings**, from 10 % to 90 % of the level, medians in ms [MEASURED]:

| | Recorded, one note at a time in a laboratory | Model |
|---|---|---|
| Trumpet, ff | 100 | 35 |
| Trombone, ff | 217 | 41 |
| Tuba, ff; an old tuba, short notes | 113; 70 | 30 |

The tenor has 70 % of its level after 26 ms, nine notes in ten after 34; in 0.1.0 it was
43 and 62, and one note in fourteen began in another register or with a squeak. None
of 90 does now.

Somebody who is asked for one long note lets it bloom. The model is quicker on
purpose: that is not how people play at the head of a parade [DESIGN].

**What the tests guard** is in the [README](../README.md#10-tests-and-gates).

## 12. What it costs

A table for three machines is in the [README](../README.md#6-speed-and-memory). The engine was
made faster after its sound was finished, and every step was kept only if taking the
new sound from the old left next to nothing [MEASURED]:

| Step | What is left, against the music |
|---|---|
| Four resonances at a time instead of one after the other; a delay that is not moving is copied | bit for bit |
| One rounding instead of two where the processor can; two sections of the tube in one pass; logarithms and powers by polynomial, for the players' minds | −63 to −82 dB |
| A shorter way from one sample to the next through cup and lips | −58 to −68 dB |
| A throw of the dice for every horn. One throw cut in four had coloured the breath of the sousaphone, and that is now white | a different noise: that breath by 1 to 2 dB above 3 kHz, everything else within 0.1 |

The tenor's fingerings came later and cost it half as much again: a tenor takes 0.7 %
of a core of a rented Linux machine instead of 0.5, and the whole band is 5 % slower.

## 13. Sources

Recordings were measured, never copied: there is no sample in the repository and
none in the plug-in.

### The music

| Source | What it gave |
|---|---|
| Hot 8 Brass Band, stage plot, hot8brassband.com/touring | The line-up |
| Notes to Smithsonian Folkways SFW 40212 | The same band in a studio: ten, with three trumpets and three trombones |
| Keith Frazier of the Rebirth Brass Band in the *Washington Examiner*; Wikipedia | The cymbal on top of the drum, the screwdriver, the coat hanger |
| John Riley and Stanton Moore, drum methods | Second-line time: between straight and swung |
| M. Bolin, dissertation, UCLA; a study of the brass band tuba, University of Arizona | What the sousaphone does in this music |

### The physics

| Source | What it gave |
|---|---|
| S. J. Elliott and J. M. Bowsher, "Regeneration in brass wind instruments", *J. Sound Vib.* 83, 1982 | The outward-striking lip |
| M. Campbell, J. Gilbert, A. Myers, *The Science of Brass Instruments*, 2021 | Bores, mouthpieces, how loud changes bright |
| R. Mattéoli and others, "Minimal blowing pressure allowing periodic oscillations in a model of bass brass instruments", *Acta Acustica* 5, 2021 | Lip numbers for a trombone |
| R. L. Harrison-Harsley, thesis, Edinburgh, 2018, with numbers after S. Adachi and M. Sato, *JASA*, 1995 and 1996 | Losses, radiation and valves in the time domain; lip numbers for a trumpet |
| S. Willemsen and others, "A physical model of the trombone using dynamic grids for finite-difference schemes", DAFx20in21 | A slide that moves while it sounds; a trombone's bore |
| R. Msallam, S. Dequidt, R. Caussé, S. Tassart, "Physical model of the trombone including nonlinear effects", *Acustica* 86, 2000 | Steepening in the tube, for synthesis |
| S. Stevenson, M. Campbell, J. Chick, S. Bilbao, "Motion of the lips of brass players during extremely loud playing", *JASA* 125, 2009 | The blare is not in the lips |
| C. M. Cooper and J. S. Abel, "Digital simulation of brassiness and amplitude-dependent propagation speed in wind instruments", DAFx-10 | The same, as delays that depend on the signal |
| H. Berjamin, B. Lombard, C. Vergez, E. Cottanceau, "Time-domain numerical modeling of brass instruments", *Acta Acustica united with Acustica* 103, 2017 | Steepening, wall losses and lips together |
| F. Silva and others, "Approximation formulae for the acoustic radiation impedance of a cylindrical pipe", *J. Sound Vib.* 322, 2009; H. Levine and J. Schwinger, *Phys. Rev.* 73, 1948 | The open end |
| B. Gustavsen and A. Semlyen, "Rational approximation of frequency domain responses by vector fitting", *IEEE Trans. Power Delivery* 14, 1999 | From a curve to resonances |
| G. P. Scavone, thesis, Stanford, 1997; J. Wolfe, J. M. Chen, J. Smith on saxophone acoustics, UNSW | Cone, mouthpiece, holes, registers |
| P. R. Cook, "Physically informed sonic modeling", *Computer Music J.* 21, 1997 | Claps and tambourine |

### Patents

| Patent | What it covers |
|---|---|
| US 5,272,275 (Kunimoto, Yamaha, 1993) | A brass synthesiser: lip, tube, bell in a loop |
| US 6,284,965 (Smith and van Walstijn, 2001) | The bell's slow reflection from filters that are cut short |
| US 4,984,276 (Smith, Stanford, 1991) | Digital waveguides |

All have run out.

### Learning

| Source | What it gave |
|---|---|
| J. Engel and others, "DDSP: Differentiable Digital Signal Processing", ICLR 2020; Y. Wu and others, "MIDI-DDSP", ICLR 2022 | The road not taken, [§6](#6-finding-the-mouths) |
| B. Hayes and others, "A review of differentiable digital signal processing for music and speech synthesis", *Frontiers in Signal Processing*, 2024 | Why gradients get lost in models like this one |

### Recordings

| Recording | Licence | Used for |
|---|---|---|
| University of Iowa Musical Instrument Samples | free for any use | Trumpet and trombone: harmonics, levels, beginnings, peaks, breath. With the tuba: how still a note is held |
| Karoryfer *War Tuba* | CC0 | Sousaphone |
| Versilian Community Sample Library | CC0 | Tenor and its fingerings, drums, cymbals |
| Concerts by the Rebirth Brass Band (1999, 2007, 2011, 2012), the Dirty Dozen Brass Band (1993), the Soul Rebels (2012), Corey Henry and the Treme Funktet (2015), Live Music Archive | shared for listening, with the bands' leave | Spectrum and colours of a whole band, bare strokes of the bass drum |

## 14. Tried and dropped

- **A slur as a straight way from one note to the other, lips and all.** Every
  resonance in between is a place to stay, and one slur in nine stayed.
- **A shake as a pull on the lips.** They went up and stayed: a resonance that sounds
  does not need them to be tuned to it. What was called a shake was the wrong note.
- **A tenor that falls off by blowing less.** The reed stopped three semitones down, in
  the upper register after one. And wires that were merely loose at 0, in a preset that
  said they were off.
- **A bend as more or less of the same tube,** also where there was no tube left to take
  away. A trumpet bent from E4 to F♯4 blared for a fifth of a second, 29 dB above its own
  treble.
- **A new key under the last note.** Pitch, holes and strength changed at once and the
  tongue only came after: the tenor ticked, up to 43 dB above its own treble.
- **New wires under a ringing snare.** They began at rest, under a head that was not,
  and were flung off it at full scale. They are tightened where they are.
- **A reed that only gets more breath.** Turned into the octave below or above at
  both ends of the keyboard.
- **One vent for the tenor's upper register.** C4 to E4 had a second note in them.
- **Narrow vents all the time.** Notes began better and were 3.5 dB brighter for good.
- **Fingerings without a word on loudness.** Harmonics to order, and one key 8 dB up
  beside another 11 dB down.
- **Colours fitted before the bells were right at the bottom.** They hid the fault
  of [§3](#3-the-bell), and had to be found again without it.
- **A cymbal with all its treble.** That is what the drummer hears. The concerts have
  far less above 10 kHz.
- **Notes held as a machine holds them**, three to eight times as steady as a
  professional in a laboratory.
- **A bass drum that rang for 1.3 s.** Half of it was the sousaphone's.
