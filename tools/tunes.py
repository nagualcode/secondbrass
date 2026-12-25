#!/usr/bin/env python3
"""The tunes in tunes/, written out: standard MIDI files on the plug-in's
channels (2 trumpets, 3 trombones, 4 tenor, 5 sousaphone, 6 all horns,
10 drums). Everything here is original, except the hymn, whose melody is
Charles Converse's of 1868.

    tunes.py            write tunes/*.mid

A line is written as steps of a sixteenth: `key` or `key:length` or
`key:length:velocity`, `.` for a rest of one, `-n` for a rest of n; `~`
before a key slurs it to the one before (it overlaps)."""
import os, random, struct

TP, TB, TS, SB, HN, DR = 1, 2, 3, 4, 5, 9
Q = 480                                     # ticks in a quarter
STEP = Q // 4

NOTE = dict(c=0, d=2, e=4, f=5, g=7, a=9, b=11)
def key(s):
    """'bb3' is B flat below middle C, 'c4' middle C (60)."""
    n = NOTE[s[0]]; i = 1
    while i < len(s) and s[i] in 'b#': n += -1 if s[i] == 'b' else 1; i += 1
    return n + 12 * (int(s[i:]) + 1)

class Tune:
    def __init__(self, name, bpm, swing=.0, seed=1):
        self.name, self.bpm, self.swing, self.ev, self.rng = name, bpm, swing, [], random.Random(seed)
    def tick(self, step):
        """In between: the second and fourth sixteenth of a beat come late."""
        whole, part = int(step // 1), step % 1
        late = self.swing * STEP * (whole % 2)
        return int(whole * STEP + part * STEP + late)
    def on(self, chan, k, at, n, v, tight=.92):
        """n steps from step `at`; people are not machines, but the first beat is."""
        push = self.rng.gauss(0, 5); a = max(0, self.tick(at) + push); b = self.tick(at + n * tight) + push
        v = max(1, min(127, int(v + self.rng.gauss(0, 4)))); self.ev += [(int(a), 1, 0x90 | chan, k, v), (int(max(b, a + 20)), 0, 0x80 | chan, k, 0)]
    def cc(self, chan, n, at, v): self.ev.append((self.tick(at), 0, 0xB0 | chan, n, v))
    def line(self, chan, at, text, v=96, tight=.92, up=0):
        """Play a line; returns the step after it."""
        for w in text.split():
            if w == '.': at += 1; continue
            if w == '|': continue
            if w[0] == '-': at += int(w[1:]); continue
            slur = w[0] == '~'; q = w.lstrip('~').split(':'); n = float(q[1]) if len(q) > 1 else 1.; vel = int(q[2]) if len(q) > 2 else v
            for k in q[0].split('+'): self.on(chan, key(k) + up, at, n, vel, tight if not slur else tight)
            if slur: pass
            at += n
        return at
    def legato(self, chan, at, text, v=90, up=0):
        """The same on one breath: every note held into the next, unless it
        is the same note again, which has to be tongued."""
        w = [x for x in text.split() if x != '|']; name = lambda x: x.lstrip('~').split(':')[0]
        for x, y in zip(w, w[1:] + ['.']):
            at = self.line(chan, at, x, v, .92 if name(x) == name(y) or y[0] in '.-' else 1.06, up)
        return at
    def write(self, folder):
        ev = sorted(self.ev, key=lambda e: (e[0], e[1])); out = bytearray(); t = 0
        def var(n):
            b = [n & 127]; n >>= 7
            while n: b.append(n & 127 | 128); n >>= 7
            return bytes(reversed(b))
        name = self.name.encode(); out += b'\0\xff\x03' + var(len(name)) + name + b'\0\xff\x58\x04\x04\x02\x18\x08' + b'\0\xff\x51\x03' + int(6e7 / self.bpm).to_bytes(3, 'big')
        for e in ev: out += var(e[0] - t) + bytes(e[2:]); t = e[0]
        out += b'\0\xff\x2f\0'; path = os.path.join(folder, self.name + '.mid')
        open(path, 'wb').write(b'MThd' + struct.pack('>IHHH', 6, 0, 1, Q) + b'MTrk' + struct.pack('>I', len(out)) + bytes(out)); print(path, '%d notes, %.0f s' % (len(ev) // 2, t / Q * 60 / self.bpm))

# -- the drummers ------------------------------------------------------------
BD, DEAD, SN, SHOT, SIDE, ROLL, TING, CHOKE, CRASH, BELL, CLAP, TAMB = 36, 35, 38, 40, 37, 45, 51, 42, 49, 56, 39, 54

def street(t, bar, n, hot=1., cym=True, snare=True, fill=True):
    """The street beat, two bars long: the bass drum leaves the third beat to
    the dancers and answers on four, the cymbal is what the other hand does
    in between, the snare never stops talking."""
    for b in range(n):
        s = (bar + b) * 16; odd = b % 2
        for p, v in (((0, 112), (6, 100), (12, 120)) if not odd else ((0, 108), (6, 96), (10, 88), (12, 120), (14, 104))): t.on(DR, BD, s + p, 1, v * hot)
        if cym:
            for p in range(2, 16, 4): t.on(DR, TING, s + p, 1, 84 * hot)
            for p, v in ((7, 52), (11, 56), (15, 60)) if odd else ((3, 50), (11, 58)): t.on(DR, TING, s + p, 1, v * hot)
        if snare:
            accent = {0: 92, 3: 104, 6: 100, 10: 98, 12: 108} if not odd else {2: 96, 4: 104, 7: 92, 10: 104, 12: 100, 14: 96}
            for p in range(16): t.on(DR, SHOT if accent.get(p, 0) > 106 else SN, s + p, 1, accent.get(p, 38 + 10 * (p % 2 == 0) + t.rng.randint(-6, 6)) * hot, .6)
            t.on(DR, ROLL, s + (8 if odd else 13), 2, 66 * hot)
        if fill and b % 8 == 7:
            for p, v in ((8, 80), (9, 84), (10, 92), (11, 96), (12, 108), (13, 100), (14, 112), (15, 116)): t.on(DR, SN, s + p, 1, v * hot, .6)

# -- one: a strut ------------------------------------------------------------
def dumaine():
    t = Tune('Dumaine Street Strut', 101, .16, 7); B = 16
    street(t, 0, 2, .92, snare=True, fill=False); t.on(DR, CRASH, 0, 4, 100)
    # The sousaphone's line: two bars, B flat and what is under it.
    bass = 'bb1:3 . ~db2:1 eb2:1 . f2:2 . ab1:1 . bb1:2 -2 | bb1:2 . bb1:1 db2:1 ~d2:1 . f2:1 -1 eb2:1 db2:1 bb1:1 ab1:2 f1:2'
    turn = 'eb2:3 . ~g2:1 ab2:1 . bb2:2 . g2:1 . eb2:2 -2 | f2:2 . f2:1 eb2:1 ~d2:1 . c2:1 -1 bb1:1 ab1:1 f1:1 ab1:2 a1:2'
    for i in range(18): t.line(SB, (2 + 2 * i) * B, turn if i in (6, 7, 14) else bass, 108, .86)
    street(t, 2, 36, 1.)
    # Trombones: a growl of a riff in octaves and sixths, slides and all.
    riff = '-2 f3+d3:2:104 -2 ~ab3+f3:1 bb3+f3:3:112 -6 | -2 f3+d3:2:100 -2 ab3+eb3:1 ~f3+d3:1 eb3+bb2:2 d3+ab2:2 bb2+f2:4:112'
    lift = '-2 bb3+g3:2:104 -2 ~db4+g3:1 eb4+bb3:3:114 -6 | -2 a3+eb3:2:104 -2 c4+a3:1 ~a3+eb3:1 ab3+d3:2 g3+db3:2 f3+c3:4:114'
    for i in range(1, 17): t.line(TB, (4 + 2 * i) * B, lift if i in (5, 6, 13) else riff, 100, .90)
    # The tune, trumpets.
    a = 'bb4:3:108 -1 bb4:1 ~db5:1 bb4:2 ab4:1 ~bb4:1 -2 f4:2 ab4:2 | bb4:2 -2 d5:1 ~eb5:1 d5:1 bb4:1 ab4:1 f4:1 -2 bb4:4:114'
    b = 'eb5:3:110 -1 eb5:1 ~f5:1 eb5:2 db5:1 ~bb4:1 -2 g4:2 bb4:2 | c5:2 -2 eb5:1 ~e5:1 f5:3:118 -1 eb5:1 c5:1 a4:2 f4:2'
    c = 'f5:4:120 -2 eb5:1 ~d5:1 bb4:2 -2 d5:2 eb5:2 | f5:2 g5:1 ~f5:1 -1 d5:1 bb4:1 d5:1 ~c5:1 bb4:1 -1 ab4:1 bb4:4:118'
    for i, x in ((4, a), (5, a), (6, b), (7, a), (8, c), (9, a), (13, a), (14, b), (15, c), (16, a)): t.line(TP, (4 + 2 * i) * B, x, 104, .90)
    # Tenor: under the tune at first, then on its own.
    for i in (4, 5, 7, 9): t.line(TS, (4 + 2 * i) * B, 'd4:3 -1 d4:1 ~f4:1 d4:2 c4:1 ~d4:1 -2 ab3:2 c4:2 | d4:2 -2 f4:1 ~gb4:1 f4:1 d4:1 c4:1 ab3:1 -2 d4:4', 92)
    t.cc(TS, 1, 24 * B, 40)
    t.legato(TS, 24 * B, 'f4:3:112 ab4:1 bb4:4:118 -1 db5:1 ~d5:1 bb4:1 ab4:1 f4:1 ~e4:1 eb4:1 | d4:2 f4:1 ab4:1 c5:1 bb4:1 ab4:1 f4:1 ab4:4:112 -2 bb3:1 db4:1', 104)
    t.legato(TS, 26 * B, 'd4:1 f4:1 ab4:1 bb4:1 d5:6:122 -2 d5:1 ~db5:1 bb4:1 ab4:1 | bb4:1 ab4:1 f4:1 eb4:1 ~e4:1 f4:1 d4:1 bb3:1 ab3:2 bb3:2 -2 f4:1 ab4:1', 108)
    t.legato(TS, 28 * B, 'bb4:2:118 -1 bb4:1 ~b4:1 c5:1 bb4:2 g4:1 eb4:1 g4:1 bb4:1 db5:3 -1 | c5:1 a4:1 f4:1 a4:1 ~c5:1 eb5:3 c5:1 a4:1 f4:1 eb4:1 c4:2 a3:2', 108)
    # Everybody hits.
    for bar in (22, 38): t.line(HN, bar * B, 'bb3+d4+ab4+bb4:2:120 -4 bb3+d4+ab4+d5:2:120 -4 bb3+d4+ab4+f5:4:126 | ', 120)
    t.cc(HN, 67, 38 * B, 0); t.line(SB, 38 * B, 'bb1:2 -4 bb1:2 -4 bb1:4 bb1:12:120', 118); street(t, 38, 1, 1.05, fill=False)
    t.cc(HN, 67, 39 * B, 127); t.line(HN, 39 * B, 'bb3+d4+ab4+c5+f5:10:126', 126, .8); t.on(DR, CRASH, 39 * B, 8, 120); t.on(DR, BD, 39 * B, 1, 124); t.on(DR, SHOT, 39 * B, 1, 118); t.cc(HN, 67, 40 * B, 0)
    return t

# -- two: on the way there ---------------------------------------------------
def friend():
    """A dirge: slow, the snares off, the bass drum on one and three."""
    t = Tune('What a Friend, on the Way There', 56, .0, 3); B = 16
    # Converse's melody, in F: four lines of four bars.
    what = 'c5:6 c5:2 d5:2 c5:2 a4:2 f4:2 | f4:8 d4:6 -2 | '
    lines = [what + 'c4:6 f4:2 a4:2 f4:2 c5:2 a4:2 | g4:13 -3',
             what + 'c4:6 f4:2 a4:2 g4:2 f4:2 e4:2 | f4:13 -3',
             'g4:6 f#4:2 g4:2 a4:2 bb4:2 g4:2 | a4:8 c5:6 -2 | d5:6 d5:2 c5:2 a4:2 bb4:2 a4:2 | g4:13 -3',
             what + 'c4:6 f4:2 a4:2 g4:2 f4:2 e4:2 | f4:14 -2']
    at = B
    for i, x in enumerate(lines):
        t.legato(TP, at, x, (74, 78, 88, 80)[i]); at = t.legato(TS, at + .12, x, 64, -12) - .12
    # Two trombones and what is under them, one chord a bar or two.
    V = dict(f=('a3', 'f3'), bb=('bb3', 'f3'), c=('bb3', 'e3'), C=('g3', 'e3'), d=('a3', 'd3')); R = dict(f='f1', bb='bb1', c='c2', C='c2', d='d2')
    for i, bar in enumerate('f bb f C f bb f-c f c f bb-f C f bb f-c f'.split()):
        for j, c in enumerate(bar.split('-')):
            n = 16 // len(bar.split('-')); a = (1 + i) * B + j * n
            for k in V[c]: t.on(TB, key(k), a, n, 62, .97)
            t.on(SB, key(R[c]), a, n, 86, .90)
            if n == 16 and i % 4 != 3: t.on(SB, key(R[c]) + (7 if key(R[c]) < 34 else -5), a + 12, 4, 70, .85)
    for b in range(17):
        t.on(DR, BD, b * B, 1, 96); t.on(DR, BD, b * B + 8, 1, 70); t.on(DR, SN, b * B + 4, 1, 34); t.on(DR, ROLL, b * B + 12, 3, 40)
        if b % 2: t.on(DR, CHOKE, b * B + 12, 1, 44)
    return t

# -- three: one keyboard -----------------------------------------------------
def one_keyboard():
    """What two hands can do on channel 1, with the whole band on the keys."""
    t = Tune('One Keyboard, Two Hands', 96, .15, 11); B = 16; C = 0
    for i in range(8):
        for p, v in ((0, 112), (6, 98), (12, 118)): t.on(C, 24, i * B + p, 1, v)
        for p in (4, 12): t.on(C, 26, i * B + p, 1, 104)
        for p in (2, 6, 10, 14): t.on(C, 27, i * B + p, 1, 80)
        t.line(C, i * B, 'bb1:3 -1 bb1:1 db2:1 -1 eb2:2 -1 f2:1 -1 ab1:2 a1:2' if i % 4 != 2 else 'eb2:3 -1 eb2:1 g2:1 -1 ab2:2 -1 bb2:1 -1 f2:2 ab1:2', 106, .88)
    for i in range(1, 4):
        t.line(C, 2 * i * B, '-2 d4+ab4+bb4:2:110 -2 d4+ab4+bb4:1 -1 eb4+g4+c5:4:120 -4 | -2 d4+ab4+bb4:2:110 -2 f4+bb4+d5:1 ~e4+a4+db5:1 eb4+ab4+c5:2 d4+g4+bb4:2 c4+f4+bb4:4:120', 110)
    return t

if __name__ == '__main__':
    folder = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'tunes'); os.makedirs(folder, exist_ok=True)
    for t in (dumaine(), friend(), one_keyboard()): t.write(folder)
