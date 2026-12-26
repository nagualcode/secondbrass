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
[9 The players](#9-the-players) · [10 The place, the balance and a record](#10-the-place-the-balance-and-a-record) ·
[11 Checks](#11-checks) · [12 What it costs](#12-what-it-costs) ·
[13 Sources](#13-sources) · [14 Tried and dropped](#14-tried-and-dropped)

## 1. The band

A present-day New Orleans brass band is eight to ten people: two or three trumpets,
two or three trombones, a tenor saxophone, a sousaphone, a snare drum and a bass
drum. The published stage plot of one of them lists two trumpets, two trombones,
tenor, sousaphone, bass drum and snare, and those go out into the street in most of the
presets. In a studio the same band is three trumpets and four trombones, and that is what a new
instance starts with [ART]. The bass drummer has a cymbal on top of the drum and plays it with the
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
of that (`COLOUR` in `tools/bore.py`) [MEASURED, [§6](#6-finding-the-mouths) and
[§10](#10-the-place-the-balance-and-a-record)].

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

"What is left" is after one curve per instrument has been taken out.

**How hard, and heard from where.** A laboratory says how a trumpet goes from soft to
loud. It does not say how hard these people blow, nor what a microphone in the same room
makes of it. A record does ([§10](#10-the-place-the-balance-and-a-record)): 65 notes of
its trumpets, 75 of its trombones and 89 of its sousaphone were read partial by partial,
where nobody else was in the way, and the same mouths were asked for the same notes, from
pp to beyond ff [MEASURED]:

| | Strength that fits (1 is mf, 2 is ff) | What is left after a curve |
|---|---|---|
| Trumpets | 2.4 | 1.9 dB |
| Trombones | 2.4 | 3.0 dB |
| Sousaphone, first tenth of a second | 1.0 to 1.6 | 3.0 dB |
| the same note, four tenths later | −0.2 | 4.3 dB |

So a key struck where hands usually strike it (102 of 127) is played at 2.2 now, 1.9 until
0.1.1; by a trumpet a quarter of a step harder still, by the sousaphone half a step less.
The curves that go with it are the `COLOUR` of [§3](#3-the-bell). Held notes, partials
1 to 16, dB against the strongest of them [MEASURED]:

| | |
|---|---|
| Trumpets, recorded | 0 −1 −2 −4 −7 −9 −10 −12 −15 −17 −18 −18 −18 −21 −22 −25 |
| model, velocity 102 | 0 −1 −3 −5 −7 −9 −11 −14 −15 −17 −18 −19 −20 −21 −23 −24 |
| model, velocity 76 | 0 −3 −6 −10 −14 −19 −24 −29 −34 −37 −38 −41 −44 −48 −52 −57 |
| Trombones, recorded | −5 −1 0 −3 −6 −7 −9 −10 −11 −10 −15 −19 −21 −18 −21 −27 |
| model, velocity 102 | −4 −1 0 −3 −5 −7 −8 −10 −11 −12 −14 −15 −17 −19 −21 −22 |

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
explains the skins, the air between them, the blow and the wires. Other drums, and since
0.2.0 the drums of one record ([§10](#10-the-place-the-balance-and-a-record)), stroke by
stroke:

| | As built | |
|---|---|---|
| Bass drum | 24 × 13", two coated heads, felt on the struck one, 70 Hz, the other 1.4 times as tight; a mallet of 170 g | sizes [MAN], the rest [MEASURED] |
| Snare | 14 × 5½", coated over film, 236 Hz, eight wires of half a gram; a stick of 20 g effective | [MAN], [MEASURED] |
| Cymbal | 14", 384 modes after `f = 36 (m + 2n)^1.7`, struck by 16 g of steel | law [ART], colour [MEASURED] |
| Cowbell | sixteen modes, the two loud ones at 369 and 478 Hz; open for 0.6 s, a tenth with a hand on it | [MEASURED] |
| Claps | up to eight people, see below | [ART], [MEASURED] |
| Tambourine | many small collisions at random | [ART, after Cook] |

Octaves against the whole stroke, dB [MEASURED]. The strokes were cut out of the record by
two rounds of separation, which has the last word on what is not theirs: below the first mode
of the snare, and above 5 kHz on the bass drum, it knows less than the model.

| | | 63 | 125 | 250 | 500 | 1k | 2k | 4k | 8k | 16k |
|---|---|---|---|---|---|---|---|---|---|---|
| Bass drum | 170 strokes, 120 ms | −1 | −6 | −15 | −25 | −26 | −28 | −30 | | |
| | model | −1 | −10 | −14 | −26 | −24 | −23 | −27 | −37 | −54 |
| Snare | 96 strokes, 120 ms | | | −6 | −8 | −7 | −6 | −11 | −17 | −29 |
| | model | −27 | −17 | −6 | −9 | −6 | −6 | −12 | −14 | −29 |
| Cymbal | 34 strokes, 250 ms | | | −14 | −11 | −14 | −8 | −3 | −10 | −17 |
| | model | −64 | −36 | −27 | −19 | −15 | −9 | −2 | −9 | −16 |
| Claps | 57 times, 100 ms | −37 | −35 | −21 | −11 | −7 | −3 | −8 | −13 | −23 |
| | model | −38 | −29 | −22 | −16 | −9 | −2 | −7 | −11 | −18 |
| Cowbell | 6 open strokes, 60 ms | −27 | −36 | −15 | −2 | −9 | −17 | −11 | −8 | −14 |
| | model | −53 | −40 | −16 | −2 | −11 | −15 | −13 | −7 | −17 |

- **The bass drum rings for three seconds** at its lowest mode, and slides down to it from
  72 to 70 Hz. The next one up, at 135 Hz, is as loud for a moment and gone in half a second.
  *Muffle* at 0 is that drum; at 1, a fifth of a second is left of it.
- **The snare** is not a tom with wires: from 250 Hz to 2.5 kHz nothing stands out. What the
  concerts had left of it (12 dB less at 1 kHz) was distance. It is over soon, 14 to 22 dB
  down after 60 ms, whatever the octave, because the thin head under it is not let ring and the wires
  are light and lossy: 0.31 s at 1 kHz, recorded 0.32. They lie against the head with some
  force, so that a soft stroke lifts them less and is duller for it, by 4 to 5 dB above 4 kHz.
- **The cymbal** has one voice, around 4 kHz, and 7 to 10 dB less on either side.
- **People clapping.** A clap is a puff of a millisecond through a hollow that rings at 1.1 to
  2.9 kHz, higher the flatter the hands [ART, Peltola and others]; its loudness goes with the
  square of the speed [ART, Fu and others]. Eight pairs of hands, spread over those pitches,
  each with a place of its own, a habit of being late and some chance: 66 ms from the first to
  the last at *Loose* 35 %, 60 to 70 on the record. Two microphones hear every one of them at
  different moments, or the crowd would stand in one spot: left and right have next to
  nothing in common on the record (0.02), 0.26 in the model; in 0.1.1 they were the same.

Wires at 0 hang 3 mm below the head, which never gets there: a small drum, with 28 dB
less treble 30 to 100 ms after the stroke [MEASURED].

**A drum that is retuned while it rings** ticked when it had been hit hard, up to 15 dB above
the treble of either tuning, and had done so since 0.1.0: its tension fell back to that of a
drum at rest for a third of a millisecond. The skin keeps what is in it now, and the seam is mended in its
slope as well as in its height.

## 9. The players

Everything here is [DESIGN], held against what is known about people playing
together [ART].

| | Trumpet | Trombone | Tenor | Sousaphone |
|---|---|---|---|---|
| A slur of a semitone, of an octave; Slide at 0 | 18, 26 ms | 50, 95 ms | 12, 18 ms | 26, 40 ms |
| The same; Slide at 1 | 60, 160 ms | 170, 420 ms | 50, 140 ms | 90, 220 ms |
| Deepest scoop, in semitones | 1.6 | 3.2 | 2.0 | 1.8 |
| Fall | 9 | 8 | 7 | 9 |
| Harder or softer than the others for the same key, steps | +0.25 | 0 | −0.2 | −0.5 |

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
- **Late.** A habit of each player, up to 28 ms at *Loose* 35 %, with some chance on top.
  Somebody is always on time. Inside a chord the starts are 15 ms apart (standard deviation) at
  35 % and 24 at 60 %, by the same yardstick that says 25 on the record [MEASURED].
- **Out of tune.** Every player has a seat of their own (8 cents, standard deviation), notes
  that their horn never plays in tune (20), and good and bad moments (20); a start that misses
  by 6 to 32 cents depending on *Loose* and is put right in 85 ms; and a mind that wanders. All
  of it times 1.2 × *Loose*, so that at 0 they are in tune. Inside a chord the notes of the
  record lie 9.8 cents apart, median; the model's 7.0 at *Loose* 35 %, 10.0 at 60 % [MEASURED].
- **Scoops are rare, and deep.** Most recorded notes begin where they end, one in ten 40 cents
  below it or more [MEASURED]. *Scoop* says how many do, and how far down.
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
- **The sousaphone** lets go of a note by itself: bass lines are plucked, not bowed. 120, 200,
  300, 400 and 600 ms after it began a note is 1, 3, 6, 8 and 9 dB down on the record, 1, 3, 5, 6
  and 7 in the model, and darker for it [MEASURED].

## 10. The place, the balance and a record

Four places, with the engine of Tambook and other shapes [DESIGN]: a studio, a club,
a street between two rows of wooden houses, and the concrete under the interstate,
where parades stop because of what it does to the horns.

| | Studio | Club | Street | Bridge |
|---|---|---|---|---|
| T60, middle | 0.38 s | 0.78 s | 1.15 s | 2.7 s |
| First reflection | 3 ms | 4 ms | 8 ms | 9 ms |

**One record, taken apart.** Until 0.1.1 the balance was that of nine concerts, broadcast or
taped from the audience between 1993 and 2015. Since 0.2.0 it is that of one studio recording:
five minutes by a band of three trumpets, four trombones, tenor, sousaphone and drums, in which
everybody can be heard alone somewhere, because they come in one after the other. It was
separated twice, first into drums, horns and voices, then the drums into their parts; what
the parts do not add up to is 21 and 29 dB below the whole [MEASURED].

Level of a stroke, or of a note's first eight partials, against a trumpet's, which in the
model stands in a chord of three, dB [MEASURED]:

| | Bass drum | Snare, accents | Cymbal, off the beat | Claps | Cowbell | Trombone | Sousaphone, at first | after 0.4 s |
|---|---|---|---|---|---|---|---|---|
| Record | +8 | +3 | −7 | +1 | −3 | −4 | +9 | +5 |
| Model | +8 | +4 | −6 | +2 | −3 | −5 | +9 | +5 |

Then the model was given what those people play for thirty-six seconds, all of them at once,
and both were measured. Third octaves against the whole, dB [MEASURED]:

| | 50 | 63 | 80 | 100 | 125 | 160 | 200 | 250 | 315 | 400 | 500 | 630 | 800 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Record | −26 | −9 | −7 | −10 | −9 | −18 | −15 | −16 | −14 | −14 | −18 | −15 | −18 |
| 0.1.1 | −27 | −14 | −14 | −13 | −11 | −12 | −14 | −13 | −12 | −11 | −11 | −11 | −13 |
| 0.2.0 | −25 | −7 | −6 | −10 | −11 | −15 | −17 | −16 | −16 | −14 | −17 | −15 | −17 |

| | 1k | 1.25k | 1.6k | 2k | 2.5k | 3.15k | 4k | 5k | 6.3k | 8k | 10k | 12.5k | 16k |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Record | −18 | −14 | −16 | −16 | −16 | −16 | −17 | −19 | −21 | −24 | −24 | −26 | −32 |
| 0.1.1 | −13 | −12 | −13 | −14 | −16 | −19 | −20 | −22 | −24 | −27 | −31 | −36 | −42 |
| 0.2.0 | −19 | −16 | −18 | −18 | −17 | −18 | −19 | −21 | −23 | −24 | −26 | −28 | −33 |

4.8 dB rms before, 1.6 now, and nowhere more than 4 where it had been 10. *Burgundy Street, Lights
Down* in `tunes/` was written to go on: its own music, with the same people coming in and
leaving at the same seconds, so that the two can lie side by side in a sequencer.

The price: with *Sunday on the Route* the band is 4 dB rms from the median of the nine
concerts, where 0.1.1 was within 2.7. It has more bass drum, and more above 8 kHz, than an
audience tape.

**The end of the chain.** Brass is all needles. A compressor on the whole; then a gain of up to 10 dB
into a ceiling that begins to bend at −3 dBFS and, the more *Glue* there is, sooner. The record has
its peaks 12 dB above the mean; the model 19 without glue, 17 at 30 %, 13 at 60 %, at which it is as loud as the
record too, −10.5 LUFS [MEASURED]. *Output* above 0 goes into all that, below 0 it takes down what comes out.

At 88.2 kHz and above the band still plays at 44.1 or 48 and is upsampled.

## 11. Checks

**In tune.** Nothing in the model knows a pitch. `secondbrass-render tune` plays
every key at five strengths, from hardly breathing to all there is, and writes down how long
the tube has to be; the player
listens to the rest and corrects it. Held notes end within 2 cents of where they
should be: E3 to C♯6 on the trumpet, B1 to D5 on the trombone, G1 to B♭3 on the
sousaphone. Below that the sousaphone is off by up to 4. The tenor is within 2 from
B♭2 up, save a few keys within 4, and within 6 at the bottom [MEASURED].

**On the right resonance.** Every key at six strengths, and slurs of twelve sizes up to an
octave from every third key, at two, with the strengths of 0.2.0 [MEASURED]:

| | Notes astray | Slurs that end more than 15 cents off |
|---|---|---|
| Trumpet | 0 of 210 | 0 of 244 |
| Trombone | 0 of 222 | 0 of 264 |
| Sousaphone | 0 of 198 | 2 of 224 |
| Tenor | 0 of 204 | 0 of 240 |

**Nothing ticks.** Above 5 kHz, the seam between two notes against the louder of the
two, dB [MEASURED]. What is left at the far end is not a tick but a smear that
blares half way, or the accent of a tongued note:

| | How many | Median | 9 in 10 below | Worst |
|---|---|---|---|---|
| Slurs, trumpet and trombone | 508 | 0 | +2 | +15 |
| Slurs, tenor | 240 | +1 | +6 | +12 |
| Tongued on the heels of the last, trumpet and trombone | 508 | +1 to +4 | +7 to +9 | +21 |
| The same, tenor | 240 | 0 | +5 | +13 |
| Sousaphone, slurred; tongued | 224; 224 | −2; +11 | +2; +27 | +17; +34 |

The sousaphone of a record has next to no treble of its own, so that the tongue is what there
is of it: 38 dB below the note itself, nine times in ten.

The same with every knob, wheel and pedal moved all the way at once, in the middle of a
chord and in the middle of a fall, and with drums that are tuned while they ring: tested
on every build.

**Bends and shakes.** Two semitones up, at once, on every key: the new pitch is there within
12 cents after 25 ms on the trumpet, 35 on the trombone and 40 to 70 on the sousaphone,
medians, and what it sounds like then is within 0.7 dB rms of the same note played
straight. On the way the treble sticks out by 5 dB on the trumpet, and by 12 at worst. A
shake has 43 to 50 % of its time on the note itself, and no more treble than the brighter
of its two notes, give or take 4 dB [MEASURED].

**Peaks.** (With the colours and strengths of 0.1.1, heard in a dry room; so are the next two
tables.) Only the strengths of the harmonics were ever fitted, not how they lie to each other. How far the crest of the wave stands above its level depends on both, dB within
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
| *Dumaine Street Strut*, first preset of 0.1.1 | 4.7 | 1.7 |
| the same, other presets of the whole band | 4.7 to 5.5 | 1.5 to 1.9 |
| its snare alone; its trombones alone | 8; 10 | |

In its colours the band is as close to the recorded ones as they are to each other. In
the way it moves it is not: treble and bass come and go more than they do there, and
the fine detail changes less. Some of that is the tune, some the crowd, some ours.

**Loud is bright.** Middle of each range, soft key to hard key, at one metre
[MEASURED]:

| | Level | 8th harmonic against the 1st |
|---|---|---|
| Trumpet, B♭4 | 86 → 105 dB SPL | −41 → −6 dB |
| Trombone, B3 | 78 → 104 dB SPL | −47 → 0 dB |
| Sousaphone, B♭1 | 89 → 96 dB SPL | −16 → −12 dB |
| Tenor, G♯3 | 75 → 99 dB SPL | −21 → −3 dB; its fingering adds 2 |

**Breath.** What lies between the harmonics of a held note against the harmonics, dB, in
octaves from 200 Hz, with *Air* where it stands when the plug-in opens (0.1.1; in 0.2.0 the
trumpet and trombone are another 1 to 10 dB cleaner, being louder) [MEASURED]:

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
of a core of a rented Linux machine instead of 0.5, and the whole band is 5 % slower. Drums
that ring on, a longer cymbal and eight people clapping cost 1 to 4 % more.

## 13. Sources

Recordings were measured, never copied: there is no sample in the repository and
none in the plug-in.

### The music

| Source | What it gave |
|---|---|
| Hot 8 Brass Band, stage plot, hot8brassband.com/touring | The line-up |
| Notes to Smithsonian Folkways SFW 40212 | The same band in a studio: ten, with three trumpets and three trombones |
| Louisiana Music Factory, notes to a record of the same band, louisianamusicfactory.com/?p=1401 | Three trumpets, four trombones, tenor, tuba, snare, bass drum: who is on the record of [§10](#10-the-place-the-balance-and-a-record) |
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
| P. R. Cook, "Physically informed sonic modeling", *Computer Music J.* 21, 1997 | Tambourine |
| L. Peltola, C. Erkut, P. R. Cook, V. Välimäki, "Synthesis of hand clapping sounds", *IEEE Trans. Audio, Speech, Language Process.* 15, 2007, and the ClaPD table in DAFx-08 | Eight ways of holding the hands: pitch and width of the hollow |
| Y. Fu and others, "Revealing the sound, flow excitation, and collision dynamics of human handclaps", *Phys. Rev. Research* 7, 013259, 2025 | A clap is a resonator; how loud it is goes with the square of the speed |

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
| Concerts by the Rebirth Brass Band (1999, 2007, 2011, 2012), the Dirty Dozen Brass Band (1993), the Soul Rebels (2012), Corey Henry and the Treme Funktet (2015), Live Music Archive | shared for listening, with the bands' leave | Until 0.1.1: spectrum and colours of a whole band, bare strokes of the bass drum |
| Hot 8 Brass Band, "Sexual Healing", from *Rock with the Hot 8* | none: a listener's own copy, measured and put back | Since 0.2.0: the drums stroke by stroke, how hard the horns are blown and how they are heard, how far apart they are, the balance. None of its music is in the plug-in or the tunes |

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
- **A bass drum that rang for 1.3 s.** Half of it was the sousaphone's, at the concerts. Alone, on
  record, it rings for three.
- **The snare as the concerts have it.** Three quarters of a tom: whoever held the recorder had
  the whole street between them and the wires.
- **One clap for everybody.** The same noise left and right, a little later each time: a crowd
  in a letter box.
- **The seventh resonance left out**, as trumpeters do, with B♭5's brought down for F♯5 to
  A♭5: the lips fell off it, eight notes of two hundred.
- **A bass that lets go of every note by the same step.** Soft and loud ended alike.
- **More glue against the needles.** A compressor does not see them: 11 ms are too long for a
  tenth of one. They have to be bent.
