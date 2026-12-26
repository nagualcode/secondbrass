//! The last thing in the chain: a compressor that leans on the whole band, a
//! machine that is driven a little harder the more of it there is, and a
//! ceiling nobody should notice.
//!
//! Brass is all needles: twenty decibels from its loudness to its peaks,
//! where a record has twelve. What takes the points off them on the way to a
//! record is tape, transformers and a limiter, none of which know what they
//! are listening to. Neither does this.

pub struct Glue {
    fs: f32,
    env: f32,
    gain: f32,
    makeup: f32,
    /// Into the ceiling, and where that begins to bend.
    drive: f32,
    knee: f32,
    low: [f32; 2],
}

impl Glue {
    pub fn new(fs: f64) -> Self {
        Self { fs: fs as f32, env: 0.0, gain: 1.0, makeup: 1.0, drive: 1.0, knee: KNEE, low: [0.0; 2] }
    }

    pub fn clear(&mut self) {
        self.env = 0.0;
        self.gain = 1.0;
        self.low = [0.0; 2];
    }

    /// `amount` 0 … 1: threshold −6 … −26 dB, ratio up to 4.
    pub fn run(&mut self, l: &mut [f32], r: &mut [f32], amount: f32) {
        if amount <= 0.001 && self.gain > 0.999 {
            self.gain = 1.0;
            self.makeup = 1.0;
        } else {
            let thr = 10f32.powf((-6.0 - 20.0 * amount) / 20.0);
            // Lets go altogether on the way to nothing.
            let slope = (1.0 - 1.0 / (1.3 + 2.7 * amount)) * (amount / 0.03).min(1.0);
            let makeup = 10f32.powf(9.0 * amount * slope / 20.0);
            let detect = 1.0 - (-1.0 / (0.004 * self.fs)).exp();
            let attack = 1.0 - (-1.0 / (0.011 * self.fs)).exp();
            let release = 1.0 - (-1.0 / (0.130 * self.fs)).exp();
            // The detector hears less of the bass drum, or it would pump
            // everything else.
            let hp = 1.0 - (-std::f32::consts::TAU * 90.0 / self.fs).exp();
            let step = (makeup - self.makeup) / l.len().max(1) as f32;
            for (a, b) in l.iter_mut().zip(r.iter_mut()) {
                self.makeup += step;
                self.low[0] += hp * (*a - self.low[0]);
                self.low[1] += hp * (*b - self.low[1]);
                let (x, y) = (*a - 0.75 * self.low[0], *b - 0.75 * self.low[1]);
                self.env += detect * (0.5 * (x * x + y * y) - self.env);
                let lv = (2.0 * self.env).sqrt();
                let want = if lv > thr { (thr / lv).powf(slope) } else { 1.0 };
                self.gain += if want < self.gain { attack } else { release } * (want - self.gain);
                let g = self.gain * self.makeup;
                *a *= g;
                *b *= g;
            }
        }
        // Ten decibels at the very end of the way.
        let (drive, knee) = (10f32.powf(0.5 * amount), KNEE - 0.6 * amount.min(0.75));
        let n = l.len().max(1) as f32;
        let (more, lower) = ((drive - self.drive) / n, (knee - self.knee) / n);
        for (a, b) in l.iter_mut().zip(r.iter_mut()) {
            self.drive += more;
            self.knee += lower;
            *a = ceiling(self.drive * *a, self.knee);
            *b = ceiling(self.drive * *b, self.knee);
        }
    }
}

/// Where the ceiling bends without any glue: −3 dBFS.
const KNEE: f32 = 0.708;

/// Straight up to `knee`, then bends, never reaching 0 dBFS.
#[inline]
fn ceiling(x: f32, knee: f32) -> f32 {
    let a = x.abs();
    if a <= knee {
        return x;
    }
    let u = (a - knee) / (1.0 - knee);
    let y = knee + (1.0 - knee) * 0.985 * u / (1.0 + u.powi(3)).cbrt();
    y.copysign(x)
}
