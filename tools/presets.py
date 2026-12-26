#!/usr/bin/env python3
"""The factory presets: what each of them changes from the band as it comes.
Writes factory/<Category>/*.preset and src/preset_files.rs.

    presets.py"""
import os, uuid

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..')
BAND, HORNS, TP, TB, TS, SB, DR = range(7)
STUDIO, CLUB, STREET, BRIDGE = range(4)

# The plug-in's defaults, in the order of its parameters.
AS_IT_COMES = dict(
    role=BAND, voicing=0, overlap=0, octaves=1, split=48, bend_range=2.0, channels=1, mpe=0,
    trumpets=3, trombones=4, tenor=1, sousaphone=1, snare=1, drum=1, claps=8,
    lv_trumpets=0.0, lv_trombones=0.0, lv_tenor=0.0, lv_sousaphone=0.0, lv_snare=0.0, lv_drum=0.0, lv_cymbal=0.0, lv_claps=0.0,
    pan_trumpets=0.45, pan_trombones=-0.45, pan_tenor=0.15, pan_sousaphone=-0.1, pan_snare=0.25, pan_drum=-0.02, pan_claps=0.0,
    blow=0.0, tongue=0.6, slide=0.35, scoop=0.25, fall=0.0, vibrato=14.0, rate=5.4, growl=0.0, swell=0.0, loose=0.45, air=0.3, edge=1.0, aim=0.15, a4=440.0,
    drum_tune=0.0, muffle=0.10, snare_tune=0.0, wires=0.50, ring=1.0,
    place=STUDIO, room=0.45, far=0.08, glue=0.55, output=-3.5)

# The others go out for a walk, not all of them.
OUTSIDE = dict(trumpets=2, trombones=2, loose=0.35, aim=0.25, muffle=0.3, lv_drum=-2.0, place=STREET, far=0.3, glue=0.3, output=0.0)

BOOK = {
    'Second Line': [
        ('Straight to Tape', 'Nine people in one room, a drum that rings, and a machine that is driven a little too hard: a brass band as it sounds on a record. Left hand: drums from C1, claps on C sharp, sousaphone from E1. Right hand, from C3: everybody else, all the time, however few keys you hold.', None),
        ('Sunday on the Route', 'Fewer of them, on a street of wooden houses.', dict(output=2.0)),
        ('Eight Deep', 'Three trumpets, three trombones, and nobody holding back. One key is already a wall; three are the whole block.', dict(trumpets=3, trombones=3, blow=0.5, edge=1.15, growl=0.08, loose=0.45, glue=0.45, output=-2.5)),
        ('Under the Overpass', 'Where every parade stops to hear itself. Short notes, please: the concrete holds them.', dict(place=BRIDGE, room=0.6, far=0.25, blow=0.35, tongue=0.8, fall=0.25, trumpets=3, output=-1.0)),
        ('Backbeat at the Leaf', 'A small bar uptown, a Tuesday, one in the morning. Dry, close, tight.', dict(place=CLUB, room=0.4, far=0.12, tongue=0.85, scoop=0.12, loose=0.22, edge=1.2, glue=0.55, muffle=0.55, wires=0.6, drum_tune=1.0, output=-3.0)),
        ('First Stop', 'Two hours in. Every note starts a little under and ends a little further down.', dict(scoop=0.65, fall=0.45, slide=0.6, loose=0.6, growl=0.15, vibrato=20.0, blow=0.2, output=1.5)),
        ('Umbrellas', 'Lighter on its feet: fewer brass, a drier snare, room to dance in.', dict(trombones=1, blow=-0.3, tongue=0.7, slide=0.25, vibrato=18.0, rate=5.8, snare_tune=2.5, wires=0.35, ring=1.3, far=0.35, output=3.5)),
    ],
    'On the Way There': [
        ('Slow Walk', 'The hymn before the turn. Breathed, not tongued; every slur a small slide; the snares are off and the bass drum has a blanket in it.', dict(blow=-0.55, tongue=0.22, slide=0.6, scoop=0.3, vibrato=26.0, rate=4.7, swell=0.12, air=0.45, wires=0.0, muffle=0.7, ring=0.5, room=0.55, far=0.4, output=7.0)),
        ('Low Choir', 'Four trombones and a sousaphone. Play it in fours, below middle C.', dict(role=HORNS, trumpets=0, trombones=4, tenor=0, octaves=0, blow=-0.5, tongue=0.25, slide=0.45, vibrato=15.0, rate=4.8, place=CLUB, room=0.55, aim=0.4, pan_trombones=0.0, output=11.0)),
        ('Candle in a Horn', 'Very soft, very close. One player to a key.', dict(role=HORNS, voicing=1, blow=-1.2, tongue=0.12, vibrato=18.0, rate=4.9, air=0.7, loose=0.3, place=STUDIO, room=0.35, far=0.05, aim=0.5, output=11.0)),
    ],
    'Sections': [
        ('Stabs', 'Horns only, all of them, on every key. Hit it and let go.', dict(role=HORNS, trumpets=3, trombones=3, tongue=1.0, scoop=0.0, loose=0.15, vibrato=8.0, blow=0.4, edge=1.15, place=STUDIO, room=0.4, far=0.15, glue=0.5, output=-2.5)),
        ('Hit, Drop, Grow', 'The oldest trick in the book. Hold the chord and wait for it.', dict(role=HORNS, trumpets=3, trombones=3, swell=1.0, tongue=0.9, blow=0.4, fall=0.35, loose=0.2, place=CLUB, output=8.0)),
        ('Shake It', 'Push the wheel: a vibrato first, and past the middle everybody shakes. Letting go is a fall.', dict(role=HORNS, vibrato=22.0, rate=6.0, fall=0.8, scoop=0.45, blow=0.35, loose=0.4, output=4.0)),
        ('Gravel', 'Everybody sings into the horn at once.', dict(role=HORNS, growl=0.55, edge=1.4, blow=0.6, scoop=0.5, loose=0.5, place=BRIDGE, room=0.5, output=4.5)),
        ('Long Tones', 'Morning exercise: soft, even, endless. A pad, if you must.', dict(role=HORNS, trumpets=3, trombones=4, blow=-0.8, tongue=0.05, slide=0.5, scoop=0.0, vibrato=6.0, air=0.55, edge=0.7, aim=0.7, place=CLUB, room=0.7, far=0.5, output=11.0)),
    ],
    'One at a Time': [
        ('Trumpet, Out Front', 'One trumpet in the middle of the street. Overlap keys to slur them.', dict(role=TP, voicing=1, trumpets=1, pan_trumpets=0.0, scoop=0.3, slide=0.45, vibrato=22.0, blow=0.15, octaves=0, far=0.2, output=7.0)),
        ('Tailgate', 'One trombone, and a long arm. Overlapping keys are one breath.', dict(role=TB, voicing=1, trombones=1, pan_trombones=0.0, slide=0.95, scoop=0.6, fall=0.3, vibrato=18.0, growl=0.1, octaves=0, far=0.2, output=12.0)),
        ('Tenor, Eyes Closed', 'A tenor that has something to say and a little sand in its throat.', dict(role=TS, voicing=1, pan_tenor=0.0, growl=0.22, scoop=0.45, slide=0.5, vibrato=26.0, rate=5.1, air=0.5, octaves=0, place=CLUB, room=0.45, far=0.15, output=11.0)),
        ('Sousaphone', 'The bottom of everything. One note at a time; the last key wins, and letting it go gives you back the one before.', dict(role=SB, pan_sousaphone=0.0, tongue=0.75, slide=0.3, blow=0.25, place=STUDIO, room=0.3, far=0.12, output=4.5)),
        ('Two Drummers', 'Bass drum on 36, snare on 38, the cymbal on 42, 46, 49 and 51: General MIDI, more or less.', dict(role=DR, muffle=0.15, lv_drum=0.0, place=STREET, room=0.4, far=0.2, glue=0.4, output=2.5)),
    ],
    'Far Out': [
        ('Next Parish', 'You can hear them. You cannot see them yet.', dict(far=1.0, room=0.85, aim=0.9, blow=0.3, glue=0.15, output=4.0)),
        ('Sun Coming Up', 'Nobody has slept and nobody agrees on the tuning.', dict(loose=1.0, slide=0.8, scoop=0.7, vibrato=34.0, rate=4.4, blow=-0.2, drum_tune=-3.0, snare_tune=-3.0, wires=0.1, ring=1.8, tongue=0.35, output=2.5)),
        ('Molasses', 'Slurs that take their time. Hold one key and press another.', dict(role=HORNS, slide=1.0, scoop=0.9, fall=1.0, vibrato=30.0, rate=3.8, trombones=4, trumpets=1, place=BRIDGE, room=0.7, far=0.4, output=6.0)),
        ('Paper Tigers', 'Steepening turned off: horns the way they would sound if air did not mind being pushed.', dict(role=HORNS, edge=0.0, blow=0.8, tongue=0.4, air=0.6, vibrato=10.0, place=STUDIO, room=0.4, output=5.5)),
    ],
}

def main():
    files = []
    for cat, book in BOOK.items():
        d = os.path.join(ROOT, 'factory', cat); os.makedirs(d, exist_ok=True)
        for old in os.listdir(d): os.remove(os.path.join(d, old))
        for name, comment, changes in book:
            changes = {} if changes is None else {**OUTSIDE, **changes}
            assert not set(changes) - set(AS_IT_COMES), changes
            v = {**AS_IT_COMES, **changes}
            text = f'uuid = "{uuid.uuid5(uuid.NAMESPACE_URL, "https://github.com/nagualcode/secondbrass/" + cat + "/" + name)}"\nname = "{name}"\ncategory = "{cat}"\nauthor = "Jardim Sonoro"\ncomment = "{comment}"\n\n[params]\n' + ''.join(f'{k} = {x}\n' for k, x in v.items())
            open(os.path.join(d, name + '.preset'), 'w').write(text); files.append(f'../factory/{cat}/{name}.preset')
    with open(os.path.join(ROOT, 'src', 'preset_files.rs'), 'w') as out:
        out.write('// Written by tools/presets.py. Do not edit.\nconst FILES: &[&str] = &[\n' + ''.join(f'    include_str!("{f}"),\n' for f in files) + '];\n')
    print(len(files), 'presets')

if __name__ == '__main__': main()
