//! A mouse pointer that glides: where the drawn one is while the real one is ahead of it, and the pictures of it on the way.
//!
//! How it feels is taken from Glide, https://github.com/fr4gout/glide, Copyright (c) 2026 fr4gout, under the MIT licence in
//! `docs/licences/glide.txt`.
use crate::color::{rgb, Color};
use crate::pointer::Picture;
use std::f32::consts::TAU;

#[derive(Clone, Copy, Debug, Default)]
struct Spring {
    x: f32,
    v: f32,
}
impl Spring {
    fn at(x: f32) -> Self {
        Spring { x, v: 0.0 }
    }
    /// `w` is how fast, `z` how much it is held back, and `lead` how much of the speed of its target it is given.
    fn step(&mut self, to: f32, to_v: f32, (w, z, lead): (f32, f32, f32), h: f32) {
        self.v += (w * w * (to - self.x) + lead * z * w * to_v - 2.0 * z * w * self.v) * h;
        self.x += self.v * h;
    }
    fn still(&self, to: f32, close: f32) -> bool {
        (self.x - to).abs() < close && self.v.abs() < close * 20.0
    }
}

/// What the mouse does, once for every picture.
#[derive(Clone, Copy, Debug, Default)]
pub struct Mouse {
    pub x: f32,
    pub y: f32,
    /// A button went down since the last time.
    pub clicked: bool,
    pub held: bool,
    /// The pointer leans into the way it goes. Not every shape can.
    pub leans: bool,
    /// How many times as large it is to be.
    pub size: f32,
}

/// Where the pointer is drawn, and what movement makes of it: a matrix of four, around the place that points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    pub x: f32,
    pub y: f32,
    pub size: f32,
    pub turn: [f32; 4],
}

/// How long a click holds the pointer where it lands.
const HOLD: f32 = 0.14;
/// In steps of 2 ms anything faster would shake itself apart.
const FASTEST: f32 = 300.0;

pub struct Glide {
    /// 1 is normal, 0 is no gliding at all.
    soft: f32,
    /// Pixels for a length on a screen with 96 dpi.
    scale: f32,
    x: Spring,
    y: Spring,
    /// How much longer it is than wide, as twice the angle. That way it can turn without a jump.
    long: [Spring; 2],
    lean: Spring,
    press: Spring,
    size: Spring,
    speed: f32,
    target: Mouse,
    target_v: (f32, f32),
    hold: f32,
}
impl Glide {
    pub fn new(soft: f32, scale: f32, x: f32, y: f32) -> Self {
        let target = Mouse { x, y, size: 1.0, ..Default::default() };
        let one = Spring::at(1.0);
        Glide { soft, scale, x: Spring::at(x), y: Spring::at(y), long: Default::default(), lean: Spring::default(), press: one, size: one, speed: 0.0, target, target_v: (0.0, 0.0), hold: 0.0 }
    }
    pub fn step(&mut self, m: Mouse, dt: f32) {
        let dt = dt.clamp(0.001, 0.04);
        let raw = ((m.x - self.target.x) / dt, (m.y - self.target.y) / dt);
        let k = 1.0 - (-dt * 45.0).exp();
        self.target_v.0 += (raw.0 - self.target_v.0) * k;
        self.target_v.1 += (raw.1 - self.target_v.1) * k;
        self.target = m;
        self.speed = (raw.0.hypot(raw.1) / self.scale).max(self.speed * (-dt * 14.0).exp());
        self.hold = if m.clicked { HOLD } else { self.hold - dt };
        // Looser when it is fast, tighter when it is slow, and there at once for a click.
        let way = if self.hold > 0.0 {
            (165.0, 1.0, 1.0)
        } else {
            let tight = 1.0 + 0.7 * (1.0 - (self.speed / 700.0).min(1.0));
            ((TAU * 9.0 / self.soft.max(0.01).powf(0.7) * tight).min(FASTEST), 0.85, 0.8)
        };
        let v = (self.x.v / self.scale, self.y.v / self.scale);
        let bend = self.soft.powf(0.7).min(1.5);
        let amount = (v.0.hypot(v.1) / 5000.0).min(0.3) * bend;
        let angle = 2.0 * v.1.atan2(v.0);
        let lean = if m.leans { (v.0 / 85.0).clamp(-16.0, 16.0) * bend.min(1.0) } else { 0.0 };
        let press = self.pressed();
        let n = (dt / 0.002).ceil();
        let h = dt / n;
        for _ in 0..n as usize {
            if self.soft <= 0.0 {
                (self.x, self.y) = (Spring::at(m.x), Spring::at(m.y));
            } else {
                self.x.step(m.x, self.target_v.0, way, h);
                self.y.step(m.y, self.target_v.1, way, h);
            }
            self.long[0].step(amount * angle.cos(), 0.0, (27.0, 0.5, 0.0), h);
            self.long[1].step(amount * angle.sin(), 0.0, (27.0, 0.5, 0.0), h);
            self.lean.step(lean, 0.0, (20.0, 0.7, 0.0), h);
            self.press.step(press, 0.0, (38.0, 0.5, 0.0), h);
            self.size.step(m.size, 0.0, (17.0, 0.7, 0.0), h);
        }
    }
    fn pressed(&self) -> f32 {
        if self.target.held && self.soft > 0.0 {
            0.86
        } else {
            1.0
        }
    }
    /// The wheel pulls at it for a moment.
    pub fn scrolled(&mut self) {
        self.long[0].v = (self.long[0].v - 2.6 * self.soft.min(1.0)).max(-5.0);
    }
    /// The next picture would be like the last one.
    pub fn still(&self) -> bool {
        self.hold <= 0.0
            && self.x.still(self.target.x, 0.05)
            && self.y.still(self.target.y, 0.05)
            && self.long.iter().all(|s| s.still(0.0, 0.002))
            && self.lean.still(0.0, 0.1)
            && self.press.still(self.pressed(), 0.003)
            && self.size.still(self.target.size, 0.003)
    }
    /// It looks just like the real one.
    pub fn home(&self) -> bool {
        self.still() && !self.target.held && self.target.size == 1.0
    }
    pub fn pose(&self) -> Pose {
        if self.home() {
            return Pose { x: self.target.x, y: self.target.y, size: 1.0, turn: [1.0, 0.0, 0.0, 1.0] };
        }
        let size = (self.size.x * self.press.x).max(0.1);
        let (s, c) = self.lean.x.to_radians().sin_cos();
        let (a, b) = (self.long[0].x, self.long[1].x);
        let turn = [c * (1.0 + a) - s * b, c * b - s * (1.0 - a), s * (1.0 + a) + c * b, s * b + c * (1.0 - a)];
        Pose { x: self.x.x, y: self.y.x, size, turn: turn.map(|v| v * size) }
    }
}

/// Notices that the mouse is shaken: it turns round several times in a short while, and fast.
#[derive(Default)]
pub struct Shake {
    at: f32,
    way: f32,
    /// Where and when it last turned round.
    from: (f32, f64),
    turns: Vec<f64>,
    until: f64,
}
impl Shake {
    /// `x` in lengths as on a screen with 96 dpi, `now` in seconds. Whether the pointer is to be large.
    pub fn step(&mut self, x: f32, now: f64) -> bool {
        let d = x - self.at;
        if d.abs() > 6.0 {
            if d.signum() != self.way {
                let (far, time) = ((self.at - self.from.0).abs(), now - self.from.1);
                if far > 40.0 && far as f64 / time.max(0.001) > 600.0 {
                    self.turns.push(now);
                    self.turns.retain(|t| now - t < 0.6);
                    if self.turns.len() > 3 {
                        self.until = now + 0.7;
                    }
                } else {
                    self.turns.clear();
                }
                (self.way, self.from) = (d.signum(), (self.at, now));
            }
            self.at = x;
        }
        now < self.until
    }
}

/// A part of the screen with a picture on it. Here the colours are multiplied by how much shows.
#[derive(Default)]
pub struct Cast {
    pub x: i32,
    pub y: i32,
    pub w: u32,
    pub h: u32,
    pub bgra: Vec<u8>,
}

/// A picture to be cast, and how many times as large it was made.
pub struct Sheet {
    side: i32,
    hot: (f32, f32),
    times: f32,
    px: Vec<[f32; 4]>,
}
impl Sheet {
    pub fn new(p: &Picture, times: f32) -> Self {
        let px = p.bgra.chunks(4).map(|c| [c[0], c[1], c[2], 255].map(|v| v as f32 * c[3] as f32 / 255.0)).collect();
        Sheet { side: p.side as i32, hot: (p.hot.0 as f32, p.hot.1 as f32), times, px }
    }
    /// Between four pixels.
    fn pick(&self, x: f32, y: f32) -> [f32; 4] {
        let (fx, fy) = (x.floor(), y.floor());
        let (kx, ky, x, y) = (x - fx, y - fy, fx as i32, fy as i32);
        let mut out = [0.0; 4];
        for (x, y, k) in [(x, y, (1.0 - kx) * (1.0 - ky)), (x + 1, y, kx * (1.0 - ky)), (x, y + 1, (1.0 - kx) * ky), (x + 1, y + 1, kx * ky)] {
            if k > 0.0 && (0..self.side).contains(&x) && (0..self.side).contains(&y) {
                let p = &self.px[(y * self.side + x) as usize];
                (0..4).for_each(|i| out[i] += p[i] * k);
            }
        }
        out
    }
}

/// The pointer as it is at the moment. Each sheet counts for a share, so one shape can turn into another.
pub fn cast(pose: &Pose, sheets: &[(&Sheet, f32)]) -> Cast {
    let [a, b, c, d] = pose.turn;
    let (mut l, mut t, mut r, mut u) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
    for (s, _) in sheets {
        for (x, y) in [(0, 0), (s.side, 0), (0, s.side), (s.side, s.side)] {
            let (x, y) = ((x as f32 - s.hot.0) / s.times, (y as f32 - s.hot.1) / s.times);
            let (x, y) = (pose.x + a * x + b * y, pose.y + c * x + d * y);
            (l, t, r, u) = (l.min(x), t.min(y), r.max(x), u.max(y));
        }
    }
    let (x0, y0) = (l.floor() as i32, t.floor() as i32);
    let (w, h) = ((r.ceil() as i32 - x0).clamp(1, 2000) as u32, (u.ceil() as i32 - y0).clamp(1, 2000) as u32);
    let det = a * d - b * c;
    let det = if det.abs() < 1e-4 { 1e-4 } else { det };
    let mut bgra = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h as i32 {
        for x in 0..w as i32 {
            let mut sum = [0.0f32; 4];
            for (s, share) in sheets {
                // A sheet that is made smaller is looked at in several places for each pixel, or its edges would flicker.
                let n = (s.times / pose.size).ceil().clamp(1.0, 4.0) as i32;
                for i in 0..n * n {
                    let of = |i: i32| (i as f32 + 0.5) / n as f32 - 0.5;
                    let (dx, dy) = ((x0 + x) as f32 + of(i % n) - pose.x, (y0 + y) as f32 + of(i / n) - pose.y);
                    let p = s.pick((d * dx - b * dy) / det * s.times + s.hot.0, (a * dy - c * dx) / det * s.times + s.hot.1);
                    (0..4).for_each(|k| sum[k] += p[k] * share / (n * n) as f32);
                }
            }
            bgra.extend(sum.map(|v| (v + 0.5).clamp(0.0, 255.0) as u8));
        }
    }
    Cast { x: x0, y: y0, w, h, bgra }
}

/// What can be seen for a moment around the pointer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Effect {
    /// Where a click landed.
    Ring,
    /// Which way the wheel goes: across and down.
    Scroll(i8, i8),
}
impl Effect {
    /// In seconds.
    pub fn time(self) -> f32 {
        match self {
            Effect::Ring => 0.42,
            Effect::Scroll(..) => 0.38,
        }
    }
    /// `t` from 0 to 1, `unit` the pixels for a length on the pointer.
    pub fn cast(self, (x, y): (f32, f32), t: f32, unit: f32, color: Color) -> Cast {
        let out = 1.0 - (1.0 - t).powi(3);
        let (reach, seen) = match self {
            Effect::Ring => (26.0, (1.0 - t).powf(0.8) * 0.95),
            Effect::Scroll(..) => (50.0, (1.0 - t).min(t * 6.0).min(0.6) / 0.6 * 0.95),
        };
        let far = |px: f32, py: f32| match self {
            Effect::Ring => ((px.hypot(py) - (5.0 + 17.0 * out)).abs() - (1.9 - 1.1 * t)) * unit,
            Effect::Scroll(sx, sy) => {
                // The pointer itself is below and to the right of where it points.
                let (sx, sy) = (sx as f32, sy as f32);
                let from = if sy > 0.0 {
                    32.0
                } else if sx > 0.0 {
                    28.0
                } else {
                    9.0
                } + 7.0 * out;
                let side = if sy != 0.0 { (px - 8.0).abs() } else { (py - 12.0).abs() };
                let along = px * sx + py * sy - from;
                // Two arms that meet at the tip.
                let on = ((side - along + 3.0) / 2.0).clamp(0.0, 5.0);
                ((side - on).hypot(along - 3.0 + on) - 1.3) * unit
            }
        };
        let (x0, y0) = ((x - reach * unit).floor() as i32, (y - reach * unit).floor() as i32);
        let side = (reach * unit * 2.0).ceil() as u32 + 1;
        // Around it is a little of the opposite, so that it can be seen on its own colour too.
        let under = if color.r * 0.3 + color.g * 0.59 + color.b * 0.11 > 0.5 { rgb(0x000000) } else { rgb(0xffffff) };
        let mut bgra = Vec::with_capacity((side * side * 4) as usize);
        for i in 0..(side * side) as i32 {
            let d = far(((x0 + i % side as i32) as f32 - x) / unit, ((y0 + i / side as i32) as f32 - y) / unit);
            let (on, near) = ((0.5 - d).clamp(0.0, 1.0), (1.0 - d.max(0.0) / (1.8 * unit)).clamp(0.0, 1.0) * 0.35);
            let (top, low) = (on * seen, near * (1.0 - on) * seen);
            bgra.extend([color.b * top + under.b * low, color.g * top + under.g * low, color.r * top + under.r * low, top + low].map(|v| (v * 255.0 + 0.5) as u8));
        }
        Cast { x: x0, y: y0, w: side, h: side, bgra }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::PointerStyle;
    use crate::pointer::{draw, Look, Shape};

    fn at(x: f32) -> Mouse {
        Mouse { x, size: 1.0, leans: true, ..Default::default() }
    }
    /// A flick over 400 pixels, and how far beyond its end the pointer went.
    fn flick(soft: f32, hz: f32) -> (Glide, f32) {
        let (mut g, mut t, mut far) = (Glide::new(soft, 1.0, 0.0, 0.0), 0.0f32, 0.0f32);
        while t < 2.5 {
            let u = (t / 0.18).min(1.0);
            g.step(at(400.0 * u * u * (3.0 - 2.0 * u)), 1.0 / hz);
            far = far.max(g.pose().x);
            t += 1.0 / hz;
        }
        (g, far - 400.0)
    }
    #[test]
    fn it_ends_exactly_where_the_mouse_is() {
        for soft in [0.0, 0.25, 0.5, 1.0, 1.5, 2.0] {
            for hz in [30.0, 60.0, 144.0, 360.0] {
                let (g, over) = flick(soft, hz);
                assert!(g.home(), "{soft} {hz}");
                assert_eq!(g.pose(), Pose { x: 400.0, y: 0.0, size: 1.0, turn: [1.0, 0.0, 0.0, 1.0] });
                assert!(over < 30.0, "{soft} {hz}: {over}");
            }
        }
    }
    #[test]
    fn softer_is_further_behind_and_none_is_not_behind() {
        let behind = |soft| {
            let mut g = Glide::new(soft, 1.0, 0.0, 0.0);
            (0..12).for_each(|n| g.step(at(n as f32 * 40.0), 1.0 / 144.0));
            440.0 - g.pose().x
        };
        assert_eq!(behind(0.0), 0.0);
        assert!(behind(0.25) < behind(1.0) * 0.6 && behind(2.0) > behind(1.0) * 1.2, "{} {} {}", behind(0.25), behind(1.0), behind(2.0));
    }
    #[test]
    fn a_click_brings_it_to_where_it_lands() {
        for hz in [30.0f32, 60.0, 144.0] {
            let mut g = Glide::new(2.0, 1.0, 0.0, 0.0);
            for n in 0..(0.06 * hz).ceil() as usize {
                g.step(Mouse { clicked: n == 0, held: true, ..at(60.0) }, 1.0 / hz);
            }
            assert!((g.pose().x - 60.0).abs() < 3.0, "{hz}: {}", g.pose().x);
            (0..300).for_each(|_| g.step(Mouse { held: true, ..at(60.0) }, 0.007));
            assert!(g.still() && !g.home() && g.pose().size < 0.9, "it stays small while it is held");
        }
    }
    #[test]
    fn only_a_real_shake_counts() {
        let run = |path: fn(f64) -> f64, hz: usize| {
            let mut s = Shake::default();
            (0..hz).filter(|n| s.step(path(*n as f64 / hz as f64) as f32, *n as f64 / hz as f64)).count() > 0
        };
        for hz in [60, 144, 1000] {
            assert!(run(|t| 150.0 * (t * 45.0).sin(), hz), "missed at {hz}");
            assert!(!run(|t| 1500.0 * t, hz), "a fast straight one at {hz}");
            assert!(!run(|t| 60.0 * (t * 12.0).sin(), hz), "a slow one at {hz}");
            assert!(!run(|t| 15.0 * (t * 45.0).sin(), hz), "a small one at {hz}");
        }
    }
    #[test]
    fn at_rest_it_is_the_very_picture_of_the_real_one() {
        let p = draw(Shape::Arrow, &Look { style: PointerStyle::Solid, body: rgb(0x8b7bff), size: 1.0 }, 1.25, 0.0);
        let g = Glide::new(1.0, 1.25, 300.0, 200.0);
        let c = cast(&g.pose(), &[(&Sheet::new(&p, 1.0), 1.0)]);
        assert_eq!((c.x, c.y, c.w, c.h), (300 - p.hot.0 as i32, 200 - p.hot.1 as i32, p.side, p.side));
        for (a, b) in c.bgra.chunks(4).zip(p.bgra.chunks(4)) {
            assert!(a[3] == b[3] && (0..3).all(|i| (a[i] as i32 - b[i] as i32 * b[3] as i32 / 255).abs() <= 1));
        }
    }
    #[test]
    fn nothing_is_brighter_than_it_shows() {
        // Windows adds such pixels up, and too bright ones would wrap around.
        let look = Look { style: PointerStyle::Glass, body: rgb(0xffffff), size: 1.0 };
        let (one, three) = (draw(Shape::Hand, &look, 1.0, 0.0), draw(Shape::Arrow, &Look { size: 3.0, ..look }, 1.0, 0.0));
        let mut g = Glide::new(1.0, 1.0, 0.0, 0.0);
        g.scrolled();
        (0..9).for_each(|n| g.step(Mouse { size: 2.0, ..at(n as f32 * 37.3) }, 0.007));
        let c = cast(&g.pose(), &[(&Sheet::new(&one, 1.0), 0.4), (&Sheet::new(&three, 3.0), 0.6)]);
        let rest = [Effect::Ring, Effect::Scroll(0, 1), Effect::Scroll(-1, 0)].into_iter().flat_map(|e| [0.0, 0.2, 0.6, 1.0].map(|t| e.cast((50.3, 60.7), t, 0.9, rgb(0xffe0a0))));
        for c in rest.chain([c]) {
            assert_eq!(c.bgra.len(), (c.w * c.h * 4) as usize);
            assert!(c.bgra.chunks(4).all(|p| p[..3].iter().all(|v| *v <= p[3] + 1)));
        }
    }
    #[test]
    fn an_effect_is_whole_and_ends_as_nothing() {
        for e in [Effect::Ring, Effect::Scroll(0, 1), Effect::Scroll(0, -1), Effect::Scroll(1, 0), Effect::Scroll(-1, 0)] {
            let c = e.cast((0.0, 0.0), 0.5, 1.0, rgb(0x4080ff));
            let a = |x: u32, y: u32| c.bgra[((y * c.w + x) * 4 + 3) as usize];
            assert!((0..c.w).all(|i| a(i, 0) == 0 && a(0, i) == 0 && a(i, c.h - 1) == 0 && a(c.w - 1, i) == 0), "{e:?} is cut off");
            assert!(c.bgra.chunks(4).filter(|p| p[3] > 100).count() > 15, "{e:?} cannot be seen");
            assert!(e.cast((0.0, 0.0), 1.0, 1.0, rgb(0x4080ff)).bgra.iter().all(|v| *v == 0));
        }
    }
}
