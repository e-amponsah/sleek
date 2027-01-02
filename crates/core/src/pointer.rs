//! The mouse pointer: its shapes, how they look, and the bytes Windows makes a pointer of. Everything is worked out from the
//! distance to an outline, so it is sharp at every size.
//!
//! The outlines of the arrow, the hand and the arrows that move and resize are those of Glide, https://github.com/fr4gout/glide,
//! Copyright (c) 2026 fr4gout, under the MIT licence in `docs/licences/glide.txt`.
use crate::color::{rgb, Color};
use crate::config::PointerStyle;
use std::f32::consts::TAU;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    Arrow,
    /// The arrow while a program starts.
    Starting,
    Hand,
    Text,
    Wait,
    We,
    Ns,
    Nwse,
    Nesw,
    Move,
    No,
    Cross,
    Help,
    Up,
    /// Not one of Windows: nothing at all, while the shape itself glides in a window.
    Unseen,
}
impl Shape {
    pub const ALL: [Shape; 14] = {
        use Shape::*;
        [Arrow, Text, Hand, We, Ns, Nwse, Nesw, Move, No, Cross, Help, Up, Wait, Starting]
    };
    /// What Windows calls it (`OCR_…`).
    pub fn id(self) -> u32 {
        match self {
            Shape::Arrow => 32512,
            Shape::Text => 32513,
            Shape::Wait => 32514,
            Shape::Cross => 32515,
            Shape::Up => 32516,
            Shape::Nwse => 32642,
            Shape::Nesw => 32643,
            Shape::We => 32644,
            Shape::Ns => 32645,
            Shape::Move => 32646,
            Shape::No => 32648,
            Shape::Hand => 32649,
            Shape::Starting => 32650,
            Shape::Help => 32651,
            Shape::Unseen => 0,
        }
    }
    pub fn moves(self) -> bool {
        matches!(self, Shape::Wait | Shape::Starting)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    pub style: PointerStyle,
    pub body: Color,
    /// 1 is as large as the one of Windows.
    pub size: f32,
}

/// All there is to a pointer of ours.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wear {
    pub look: Look,
    /// How softly it glides after the mouse, where 1 is normal. `None` stays exactly on it.
    pub glide: Option<f32>,
    /// A ring where a click lands.
    pub ring: bool,
    /// The way the wheel goes.
    pub scroll: bool,
    /// Large for a moment when the mouse is shaken.
    pub shake: bool,
    /// What is good to know while typing, next to the pointer over text.
    pub badges: bool,
    /// That nobody can hear you.
    pub muted: bool,
    /// Gone while a video plays and the mouse rests.
    pub fades: bool,
    /// Whether things may come and go softly.
    pub moves: bool,
    /// The colour of the ring and the wheel.
    pub accent: Color,
}

/// Letters somebody else has drawn: how much of each pixel is covered.
#[derive(Clone, Default)]
pub struct Letters {
    pub w: u32,
    pub h: u32,
    pub cover: Vec<u8>,
}
/// The sign of Caps Lock in a field of 10 by 12.
const CAPS: [&str; 2] = ["M 5 0 L 10 5.4 L 7.2 5.4 L 7.2 8.4 L 2.8 8.4 L 2.8 5.4 L 0 5.4 L 5 0", "M 2.8 10 L 7.2 10 L 7.2 11.8 L 2.8 11.8 L 2.8 10"];
/// The sign of a muted microphone in the same field: what is filled, lines, and the stroke through all of it.
const MIC: [&str; 4] = ["M 3.1 2.2 Q 3.1 0 5 0 Q 6.9 0 6.9 2.2 L 6.9 5 Q 6.9 7.2 5 7.2 Q 3.1 7.2 3.1 5 L 3.1 2.2", "M 1 5 Q 1 9 5 9 Q 9 9 9 5", "M 5 9 L 5 11.4", "M 0.4 0.6 L 9.6 11"];
const MUTED: Color = Color { r: 1.0, g: 0.42, b: 0.40, a: 1.0 };
/// The badge: a muted microphone, the sign of Caps Lock and the letters of a language, as many of them as there are to tell. `s` is
/// the size of things on the screen.
pub fn badge(muted: bool, caps: bool, word: Option<&Letters>, s: f32, accent: Color) -> crate::glide::Cast {
    let (pad, sign, gap, high) = (6.0 * s, 10.0 * s, 5.0 * s, (20.0 * s).round());
    let wide = word.map_or(0.0, |l| l.w as f32);
    let signs = (muted as u32 + caps as u32) as f32 * (sign + gap);
    let inner = if wide > 0.0 { signs + wide } else { signs - gap };
    let w = (inner + 2.0 * pad).round().max(high);
    let left = ((w - inner) / 2.0).round();
    let (round, line) = (6.5 * s, s.max(1.0));
    let arrow: Vec<Part> = if caps { CAPS.iter().map(|d| Part::Area(path(d))).collect() } else { vec![] };
    let mic = MIC.map(path);
    let [body, cradle, stand, stroke] = mic;
    let mic = [Part::Area(body), Part::Line(cradle, 1.2), Part::Line(stand, 1.2)];
    let (around, stroke) = ([Part::Line(stroke.clone(), 3.4)], [Part::Line(stroke, 1.3)]);
    let at = ((left + signs) as i32, ((high - word.map_or(0.0, |l| l.h as f32)) / 2.0).round() as i32);
    let (white, ground) = (rgb(0xffffff), rgb(0x1d1e24));
    let covers = |d: f32| (0.5 - d).clamp(0.0, 1.0);
    let (w, h) = (w as i32, high as i32);
    let mut bgra = Vec::with_capacity((w * h * 4) as usize);
    for i in 0..w * h {
        let (px, py) = (i % w, i / w);
        let (x, y) = (px as f32 + 0.5, py as f32 + 0.5);
        let (qx, qy) = ((x - w as f32 / 2.0).abs() - w as f32 / 2.0 + round, (y - high / 2.0).abs() - high / 2.0 + round);
        let d = qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - round;
        let mut px4 = [0.0; 4];
        over(&mut px4, ground, 0.94 * covers(d));
        // It would be lost on something dark.
        over(&mut px4, white, 0.22 * covers(d) * (1.0 - covers(d + line)));
        if caps {
            let from = left + if muted { sign + gap } else { 0.0 };
            over(&mut px4, accent, covers(distance(&arrow, ((x - from) / s, (y - (high - 11.8 * s) / 2.0) / s)) * s));
        }
        if muted {
            let p = ((x - left) / s, (y - (high - 11.6 * s) / 2.0) / s);
            // The stroke has air around it, or it would be one with the microphone.
            let seen = covers(distance(&mic, p) * s) * (1.0 - covers(distance(&around, p) * s));
            over(&mut px4, MUTED, seen.max(covers(distance(&stroke, p) * s)));
        }
        if let Some(l) = word {
            let (u, v) = (px - at.0, py - at.1);
            if (0..l.w as i32).contains(&u) && (0..l.h as i32).contains(&v) {
                over(&mut px4, white, l.cover[(v as u32 * l.w + u as u32) as usize] as f32 / 255.0);
            }
        }
        let [r, g, b, a] = px4;
        bgra.extend([b * a, g * a, r * a, a].map(|v| (v * 255.0 + 0.5) as u8));
    }
    crate::glide::Cast { x: 0, y: 0, w: w as u32, h: h as u32, bgra }
}

/// Pixels for each unit of the outlines, where the pointer of Windows is as large as it is at first.
pub const UNIT: f32 = 0.72;
/// The widest picture. More does not fit into what Windows reads.
const MOST: u32 = 255;
/// One turn of what moves, in pictures, and how long each stays in sixtieths of a second.
const FRAMES: u32 = 30;
const STAY: u32 = 2;

type P = (f32, f32);
enum Part {
    Area(Vec<P>),
    Line(Vec<P>, f32),
}

const ARROW: &str = "M 3 0 Q 4.6 0 6 1.3 L 22 16.2 Q 25.6 20.2 20.6 20.7 L 14.2 21.2 Q 11.8 21.4 10.2 23.2 L 6 27.8 Q 2.2 31 1.6 26 L 0 3.4 Q -.2 0 3 0";
const HAND: &str = "M 0 -1 Q 3 -1 3 2 L 3 11 Q 5 9.5 7 11 Q 9 10 11 12 Q 14 11.5 14 15 L 14 21 Q 14 30 5 30 Q -2 30 -5 25 L -10 17.5 Q -11 14 -7.5 14 L -3 17 L -3 2 Q -3 -1 0 -1";
const UP: &str = "M -1 .6 Q 0 -.4 1 .6 L 6.6 6.6 Q 7.8 8.2 5.8 8.4 L 2 8.4 L 2 22 Q 2 24 0 24 Q -2 24 -2 22 L -2 8.4 L -5.8 8.4 Q -7.8 8.2 -6.6 6.6 L -1 .6";
const RESIZE: &str = "M -13 0 L -7.4 -5.6 Q -5.5 -7 -5.5 -4.6 L -5.5 -2 L 5.5 -2 L 5.5 -4.6 Q 5.5 -7 7.4 -5.6 L 13 0 L 7.4 5.6 Q 5.5 7 5.5 4.6 L 5.5 2 L -5.5 2 L -5.5 4.6 Q -5.5 7 -7.4 5.6 L -13 0";
/// The upper quarter of the four arrows.
const ARM: &str = "M -1.9 -1.9 L -1.9 -8.2 L -4.4 -8.2 Q -6 -8.4 -4.9 -9.6 L -1 -13.6 Q 0 -14.6 1 -13.6 L 4.9 -9.6 Q 6 -8.4 4.4 -8.2 L 1.9 -8.2 L 1.9 -1.9";

/// The points along a path of straight (M, L) and bent (Q) pieces.
fn path(d: &str) -> Vec<P> {
    let mut words = d.split_whitespace();
    let mut out: Vec<P> = vec![];
    while let Some(kind) = words.next() {
        let mut point = || {
            let mut n = || words.next().and_then(|w| w.parse().ok()).unwrap_or(0.0f32);
            (n(), n())
        };
        if kind != "Q" {
            out.push(point());
            continue;
        }
        let (a, b, c) = (out.last().copied().unwrap_or_default(), point(), point());
        for i in 1..=8 {
            let u = i as f32 / 8.0;
            let on = |a: f32, b: f32, c: f32| (1.0 - u) * (1.0 - u) * a + 2.0 * u * (1.0 - u) * b + u * u * c;
            out.push((on(a.0, b.0, c.0), on(a.1, b.1, c.1)));
        }
    }
    out
}
fn turned(points: &[P], degrees: f32) -> Vec<P> {
    let (s, c) = degrees.to_radians().sin_cos();
    points.iter().map(|&(x, y)| (x * c - y * s, x * s + y * c)).collect()
}
/// Part of a circle, from one angle to another.
fn arc((x, y): P, r: f32, from: f32, to: f32) -> Vec<P> {
    (0..=32).map(|i| (from + (to - from) * i as f32 / 32.0).sin_cos()).map(|(s, c)| (x + c * r, y + s * r)).collect()
}
/// What goes round while something is waited for. `t` from 0 to 1 is one turn, and its end meets its start.
fn round(at: P, r: f32, width: f32, t: f32) -> Part {
    let long = 1.5 + 0.8 * (1.0 - (t * TAU).cos());
    let head = t * TAU - TAU / 4.0;
    Part::Line(arc(at, r, head - long, head), width)
}

/// What a shape is made of, and the marks on it. The place that points is 0, 0.
fn parts(shape: Shape, t: f32, unit: f32) -> (Vec<Part>, Vec<Part>) {
    let area = |d: &str| Part::Area(path(d));
    let resize = |degrees| vec![Part::Area(turned(&path(RESIZE), degrees))];
    // An upright or level line is only sharp when it is an odd number of whole pixels wide, around the one that points.
    let hair = |w: f32| (((w * unit - 1.0) / 2.0).round().max(0.0) * 2.0 + 1.0) / unit;
    let body = match shape {
        Shape::Arrow => vec![area(ARROW)],
        Shape::Starting => vec![area(ARROW), round((30.0, 27.0), 5.4, 3.2, t)],
        Shape::Hand => vec![area(HAND)],
        Shape::Text => {
            let (w, h) = (hair(2.6), 11.5);
            vec![Part::Line(vec![(0.0, -h), (0.0, h)], w), Part::Line(vec![(-3.4, -h), (3.4, -h)], w), Part::Line(vec![(-3.4, h), (3.4, h)], w)]
        }
        Shape::Wait => vec![round((0.0, 0.0), 10.0, 4.4, t)],
        Shape::We => resize(0.0),
        Shape::Ns => resize(90.0),
        Shape::Nwse => resize(45.0),
        Shape::Nesw => resize(-45.0),
        Shape::Move => vec![Part::Area((0..4).flat_map(|n| turned(&path(ARM), 90.0 * n as f32)).collect())],
        Shape::No => vec![Part::Line(arc((0.0, 0.0), 9.5, 0.0, TAU), 3.8), Part::Line(vec![(-6.4, -6.4), (6.4, 6.4)], 3.8)],
        Shape::Cross => vec![Part::Line(vec![(0.0, -12.0), (0.0, 12.0)], hair(2.4)), Part::Line(vec![(-12.0, 0.0), (12.0, 0.0)], hair(2.4))],
        Shape::Help => vec![area(ARROW), Part::Line(arc((28.0, 8.0), 4.0, 0.0, TAU), 8.0)],
        Shape::Up => vec![area(UP)],
        Shape::Unseen => vec![],
    };
    let marks = match shape {
        Shape::Help => {
            let (x, y) = (28.0, 5.8);
            let hook = arc((x, y), 2.7, -TAU * 0.52, TAU * 0.19).into_iter().chain([(x, y + 3.6), (x, y + 4.0)]).collect();
            vec![Part::Line(hook, 1.8), Part::Line(vec![(x, y + 6.6), (x, y + 6.7)], 2.1)]
        }
        _ => vec![],
    };
    (body, marks)
}

/// How far a point is from a shape. Inside it is less than nothing.
fn distance(parts: &[Part], p: P) -> f32 {
    let to = |a: P, b: P| {
        let (ex, ey, px, py) = (b.0 - a.0, b.1 - a.1, p.0 - a.0, p.1 - a.1);
        let u = ((px * ex + py * ey) / (ex * ex + ey * ey).max(1e-9)).clamp(0.0, 1.0);
        (px - ex * u).powi(2) + (py - ey * u).powi(2)
    };
    let one = |part: &Part| match part {
        Part::Line(points, width) => points.windows(2).map(|w| to(w[0], w[1])).fold(f32::MAX, f32::min).sqrt() - width / 2.0,
        Part::Area(points) => {
            let (mut near, mut inside) = (f32::MAX, false);
            for (i, &b) in points.iter().enumerate() {
                let a = points[(i + points.len() - 1) % points.len()];
                near = near.min(to(a, b));
                if (a.1 > p.1) != (b.1 > p.1) && p.0 < (b.0 - a.0) * (p.1 - a.1) / (b.1 - a.1) + a.0 {
                    inside = !inside;
                }
            }
            near.sqrt() * if inside { -1.0 } else { 1.0 }
        }
    };
    parts.iter().map(one).fold(f32::MAX, f32::min)
}

/// A square picture. Its colours are not multiplied by how much shows, which is how Windows wants them in a pointer.
pub struct Picture {
    pub side: u32,
    pub hot: (u32, u32),
    pub bgra: Vec<u8>,
}

/// The line around the body in units, and the one around that.
fn lines(style: PointerStyle) -> (f32, f32) {
    match style {
        PointerStyle::Solid => (1.5, 0.0),
        PointerStyle::Glass => (1.2, 0.0),
        PointerStyle::Contrast => (2.6, 1.3),
    }
}
/// Where the shadow falls, and how far it reaches.
const FALL: f32 = 1.6;
const SOFT: f32 = 4.5;

/// The pixels for one unit, and the room a shape needs around the place that points: left, above, and in all.
fn room(shape: Shape, scale: f32, style: PointerStyle) -> (f32, u32, u32, u32) {
    let (edge, rim) = lines(style);
    let mut unit = (UNIT * scale).max(0.2);
    loop {
        let (mut l, mut t, mut r, mut b) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
        // What goes round is in the same place all the time.
        let all = (0..if shape.moves() { 8 } else { 1 }).flat_map(|n| parts(shape, n as f32 / 8.0, unit).0);
        for part in all {
            let (points, wide) = match &part {
                Part::Area(p) => (p, 0.0),
                Part::Line(p, w) => (p, w / 2.0),
            };
            for (x, y) in points {
                (l, t, r, b) = (l.max(wide - x), t.max(wide - y), r.max(x + wide), b.max(y + wide));
            }
        }
        let line = (edge * unit).round().max(1.0) + (rim * unit).ceil() + 1.0;
        let soft = if style == PointerStyle::Contrast { 0.0 } else { (SOFT * unit).ceil() };
        let of = |v: f32, more: f32| (v * unit + line.max(soft + more)).ceil() as u32;
        let fall = (FALL * unit).round();
        let (left, top) = (of(l, 0.0), of(t, -fall));
        let side = (left + of(r, 0.0)).max(top + of(b, fall)) + 1;
        if side <= MOST {
            return (unit, left, top, side);
        }
        unit *= (MOST as f32 / side as f32).min(0.98);
    }
}

/// How many times as large a shape really gets that is asked to be `times` as large.
pub fn times(shape: Shape, look: &Look, scale: f32, times: f32) -> f32 {
    let unit = |by: f32| room(shape, scale * look.size * by, look.style).0;
    unit(times) / unit(1.0)
}

/// One colour on top of another that may be see-through.
fn over(under: &mut [f32; 4], c: Color, a: f32) {
    let a = (a * c.a).clamp(0.0, 1.0);
    let all = a + under[3] * (1.0 - a);
    if all > 0.0 {
        for (u, c) in under.iter_mut().zip([c.r, c.g, c.b]) {
            *u = (c * a + *u * (all - a)) / all;
        }
    }
    under[3] = all;
}

/// The colour of the line around a body, so that one of the two shows on whatever is behind.
fn against(body: Color) -> Color {
    if body.r * 0.3 + body.g * 0.59 + body.b * 0.11 > 0.62 {
        rgb(0x17171b)
    } else {
        rgb(0xffffff)
    }
}

/// A shape `scale` times as large as Windows has it at 100 %. `t` from 0 to 1 is the place in the turn of one that moves.
pub fn draw(shape: Shape, look: &Look, scale: f32, t: f32) -> Picture {
    let (unit, left, top, side) = room(shape, scale * look.size, look.style);
    let (body, marks) = parts(shape, t, unit);
    let n = side as i32;
    let place = |x: i32, y: i32| ((x - left as i32) as f32 / unit, (y - top as i32) as f32 / unit);
    let far: Vec<f32> = (0..n * n).map(|i| distance(&body, place(i % n, i / n)) * unit).collect();
    let (edge, rim) = lines(look.style);
    let (edge, rim) = ((edge * unit).round().max(1.0), (rim * unit).round().max(if rim > 0.0 { 1.0 } else { 0.0 }));
    let fall = (FALL * unit).round() as i32;
    let covers = |d: f32| (0.5 - d).clamp(0.0, 1.0);
    let (white, black) = (rgb(0xffffff), rgb(0x000000));
    let (fill, line) = if look.style == PointerStyle::Contrast { (black, white) } else { (look.body, against(look.body)) };
    let low = far.iter().enumerate().filter(|(_, d)| **d < 0.0).map(|(i, _)| i as i32 / n).max().unwrap_or(0).max(top as i32 + 1);
    let mut bgra = Vec::with_capacity((n * n * 4) as usize);
    for i in 0..n * n {
        let (x, y, d) = (i % n, i / n, far[i as usize]);
        let mut px = [0.0; 4];
        let inside = covers(d);
        if look.style != PointerStyle::Contrast {
            let d = if y >= fall { far[((y - fall) * n + x) as usize] } else { f32::MAX };
            let near = (1.0 - d.max(0.0) / (SOFT * unit)).clamp(0.0, 1.0);
            // Below glass it would only make it grey.
            over(&mut px, black, 0.30 * near * near * (1.0 - inside));
        }
        // From the top to the bottom of the body.
        let down = ((y - top as i32) as f32 / (low - top as i32) as f32).clamp(0.0, 1.0);
        match look.style {
            PointerStyle::Solid => {
                over(&mut px, line, covers(d - edge));
                over(&mut px, fill, inside);
                over(&mut px, white, 0.14 * (1.0 - down) * inside);
                over(&mut px, black, 0.07 * down * inside);
            }
            PointerStyle::Glass => {
                over(&mut px, line, 0.85 * covers(d - edge) * (1.0 - inside));
                over(&mut px, fill, (0.76 - 0.16 * down) * inside);
                // The colour gathers along the edge, as it does in glass.
                let rim = (1.0 + d / (2.6 * unit)).clamp(0.0, 1.0);
                over(&mut px, fill.mix(white, 0.1), (0.95 - 0.25 * down) * rim * inside);
            }
            PointerStyle::Contrast => {
                over(&mut px, black, covers(d - edge - rim));
                over(&mut px, line, covers(d - edge));
                over(&mut px, fill, inside);
            }
        }
        if !marks.is_empty() {
            over(&mut px, line, covers(distance(&marks, place(x, y)) * unit));
        }
        bgra.extend([px[2], px[1], px[0], px[3]].map(|v| (v * 255.0 + 0.5) as u8));
    }
    Picture { side, hot: (left, top), bgra }
}

/// The picture as Windows has it in a file: the size, the rows from the bottom up, and a bit for every pixel that old programs
/// are to leave alone.
fn dib(p: &Picture) -> Vec<u8> {
    let (n, row) = (p.side as usize, p.side as usize * 4);
    let wide = n.div_ceil(32) * 4;
    let mut out = Vec::with_capacity(40 + n * row + n * wide);
    for v in [40, p.side, 2 * p.side, 1 | 32 << 16, 0, 0, 0, 0, 0, 0] {
        out.extend(v.to_le_bytes());
    }
    p.bgra.chunks(row).rev().for_each(|r| out.extend(r));
    for r in p.bgra.chunks(row).rev() {
        let mut bits = vec![0u8; wide];
        for (x, _) in r.chunks(4).enumerate().filter(|(_, px)| px[3] < 128) {
            bits[x / 8] |= 128 >> (x % 8);
        }
        out.extend(bits);
    }
    out
}
fn chunk(name: &[u8; 4], what: &[u8]) -> Vec<u8> {
    let mut out = name.to_vec();
    out.extend((what.len() as u32).to_le_bytes());
    out.extend(what);
    out.resize(out.len().next_multiple_of(2), 0);
    out
}

/// What `CreateIconFromResourceEx` makes a pointer of: one picture, or for what moves all of them (`RIFF`).
pub fn bytes(shape: Shape, look: &Look, scale: f32) -> Vec<u8> {
    if !shape.moves() {
        let p = draw(shape, look, scale, 0.0);
        let hot = [p.hot.0 as u16, p.hot.1 as u16].map(u16::to_le_bytes).concat();
        return [hot, dib(&p)].concat();
    }
    let mut all = b"fram".to_vec();
    for i in 0..FRAMES {
        let p = draw(shape, look, scale, i as f32 / FRAMES as f32);
        let d = dib(&p);
        let mut one = [0u16, 2, 1].map(u16::to_le_bytes).concat();
        one.extend([p.side as u8, p.side as u8, 0, 0]);
        one.extend([p.hot.0 as u16, p.hot.1 as u16].map(u16::to_le_bytes).concat());
        one.extend([d.len() as u32, 22].map(u32::to_le_bytes).concat());
        one.extend(d);
        all.extend(chunk(b"icon", &one));
    }
    let head = [36, FRAMES, FRAMES, 0, 0, 0, 0, STAY, 1].map(u32::to_le_bytes).concat();
    chunk(b"RIFF", &[b"ACON".to_vec(), chunk(b"anih", &head), chunk(b"LIST", &all)].concat())
}

#[cfg(test)]
mod tests {
    use super::*;

    const STYLES: &[PointerStyle] = PointerStyle::ALL;
    fn look(style: PointerStyle, body: u32) -> Look {
        Look { style, body: rgb(body), size: 1.0 }
    }
    fn alpha(p: &Picture, x: u32, y: u32) -> u8 {
        p.bgra[((y * p.side + x) * 4 + 3) as usize]
    }

    #[test]
    fn what_points_is_part_of_the_picture() {
        for shape in Shape::ALL.into_iter().filter(|s| !matches!(s, Shape::Wait | Shape::No)) {
            for style in STYLES {
                for scale in [0.5, 1.0, 1.25, 2.0, 4.5] {
                    let p = draw(shape, &look(*style, 0xffffff), scale, 0.0);
                    assert!(p.hot.0 < p.side && p.hot.1 < p.side && p.bgra.len() == (p.side * p.side * 4) as usize);
                    assert!(alpha(&p, p.hot.0, p.hot.1) > 90, "{shape:?} {style:?} {scale}: {}", alpha(&p, p.hot.0, p.hot.1));
                }
            }
        }
    }
    #[test]
    fn nothing_is_cut_off_at_the_rim() {
        for shape in Shape::ALL {
            for style in STYLES {
                for scale in [0.5, 1.0, 1.5, 3.0, 9.0] {
                    for t in if shape.moves() { &[0.0, 0.3, 0.7][..] } else { &[0.0] } {
                        let p = draw(shape, &look(*style, 0xffffff), scale, *t);
                        assert!(p.side <= MOST, "{shape:?} {scale}");
                        let worst = (0..p.side).flat_map(|i| [(i, 0), (0, i), (i, p.side - 1), (p.side - 1, i)]).map(|(x, y)| alpha(&p, x, y)).max();
                        assert!(worst < Some(12), "{shape:?} {style:?} {scale} {t}: {worst:?}");
                    }
                }
            }
        }
    }
    #[test]
    fn one_that_moves_stays_in_its_place() {
        for shape in [Shape::Wait, Shape::Starting] {
            let l = look(PointerStyle::Solid, 0xffffff);
            let all: Vec<_> = (0..FRAMES).map(|i| draw(shape, &l, 1.25, i as f32 / FRAMES as f32)).collect();
            assert!(all.iter().all(|p| (p.side, p.hot) == (all[0].side, all[0].hot)));
            assert!(all.windows(2).all(|w| w[0].bgra != w[1].bgra));
            // The last one is as near to the first as the others are to each other.
            let change = |a: &Picture, b: &Picture| a.bgra.iter().zip(&b.bgra).map(|(a, b)| a.abs_diff(*b) as u64).sum::<u64>();
            let most = all.windows(2).map(|w| change(&w[0], &w[1])).max().unwrap();
            assert!(change(&all[FRAMES as usize - 1], &all[0]) <= most * 11 / 10);
        }
    }
    #[test]
    fn it_shows_on_black_and_on_white() {
        for style in STYLES {
            for body in [0xffffff, 0x16161a, 0x8b7bff, 0x808080] {
                let p = draw(Shape::Arrow, &look(*style, body), 1.0, 0.0);
                for back in [0.0, 255.0] {
                    let differs = |px: &[u8]| {
                        let a = px[3] as f32 / 255.0;
                        ((px[1] as f32 * a + back * (1.0 - a)) - back).abs() > 90.0
                    };
                    assert!(p.bgra.chunks(4).filter(|px| differs(px)).count() > 45, "{style:?} {body:06x} on {back}");
                }
            }
        }
    }
    #[test]
    fn the_unseen_one_is_empty() {
        for style in STYLES {
            assert!(draw(Shape::Unseen, &look(*style, 0xffffff), 1.5, 0.0).bgra.iter().all(|b| *b == 0), "{style:?}");
        }
    }
    #[test]
    fn a_badge_has_room_for_all_it_says() {
        let word = Letters { w: 15, h: 12, cover: vec![255; 15 * 12] };
        for s in [1.0, 1.25, 1.5, 2.0, 3.0] {
            let [caps, lang, both, mic, all] =
                [(false, true, None), (false, false, Some(&word)), (false, true, Some(&word)), (true, false, None), (true, true, Some(&word))].map(|(m, c, w)| badge(m, c, w, s, rgb(0xffb443)));
            assert!(caps.w < both.w && lang.w < both.w && caps.h == both.h, "{s}");
            assert!(mic.w == caps.w && all.w > both.w, "{s}");
            for c in [&caps, &lang, &both, &mic, &all] {
                assert_eq!(c.bgra.len(), (c.w * c.h * 4) as usize);
                // Colours are multiplied by how much shows, and the corners are round.
                assert!(c.bgra[3] < 60 && c.bgra.chunks(4).all(|p| p[..3].iter().all(|v| *v <= p[3])), "{s}");
            }
            // All of the word is there.
            assert!(lang.bgra.chunks(4).filter(|p| p[..3].iter().all(|v| *v > 250)).count() >= 15 * 12);
        }
    }
    #[test]
    fn a_line_is_sharp() {
        for scale in [1.0, 1.25, 1.5, 2.0] {
            let p = draw(Shape::Text, &look(PointerStyle::Solid, 0xffffff), scale, 0.0);
            let row: Vec<_> = (0..p.side).map(|x| p.bgra[((p.hot.1 * p.side + x) * 4 + 1) as usize]).filter(|g| *g > 60 && *g < 190).collect();
            assert!(row.is_empty(), "{scale}: {row:?}");
        }
    }
    #[test]
    fn what_windows_reads_is_as_long_as_it_says() {
        let l = look(PointerStyle::Glass, 0x8b7bff);
        let b = bytes(Shape::Arrow, &l, 1.0);
        let p = draw(Shape::Arrow, &l, 1.0, 0.0);
        let n = p.side as usize;
        assert_eq!(b.len(), 4 + 40 + n * n * 4 + n.div_ceil(32) * 4 * n);
        assert_eq!([b[0] as u32, b[2] as u32], [p.hot.0, p.hot.1]);
        let b = bytes(Shape::Wait, &l, 1.0);
        assert_eq!(u32::from_le_bytes(b[4..8].try_into().unwrap()) as usize + 8, b.len());
        assert_eq!((&b[..4], &b[8..12]), (&b"RIFF"[..], &b"ACON"[..]));
    }
}
