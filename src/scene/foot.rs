//! The scene of a material at the foot of a small window: the same drawing as in the
//! setup, only its lowest part. A low card has words there and gets one line of trim.

use super::art::{clear, washi};
use super::{fold, ink, porcelain, ribbon, Canvas, HEIGHT, WIDTH};
use crate::material::{fbm, fibres, noise, sd, sm, Kind, Px, Surface, PAD, V};

type Paint = Box<dyn Fn(f32, f32) -> Px + Send + Sync>;

/// Which part of the scene a window shows: left, top, right, bottom.
fn cut(kind: Kind) -> [f32; 4] {
    match kind {
        Kind::Porcelain => [22.0, 338.0, 640.0, 497.0],
        Kind::Glass => [20.0, 330.0, 560.0, 500.0],
        Kind::Paper => [0.0, 244.0, 500.0, 496.0],
        _ => [170.0, 318.0, 740.0, 500.0],
    }
}

/// The painter of `q`, by the place on the surface.
pub(crate) fn painter(q: &Surface, scale: f32) -> Paint {
    if q.height < 100.0 {
        trim(*q)
    } else {
        view(*q, scale)
    }
}

fn view(q: Surface, scale: f32) -> Paint {
    let [left, top, right, bottom] = cut(q.kind);
    // A wide window sees more of the scene, not a larger one, as long as there is more.
    let zoom = ((bottom - top) / q.height).min(WIDTH / q.width);
    let across = if zoom * q.width > right - left { zoom } else { (right - left) / q.width };
    let left = left.min(WIDTH - across * q.width).max(0.0);
    let place = move |x: f32, y: f32| (left + x * across, bottom - (q.height - y) * (bottom - top) / q.height);
    let draw: Paint = match q.kind {
        Kind::Porcelain => {
            let vine = porcelain::Scroll::new();
            Box::new(move |x, y| vine.at(x, y, q.dark).0)
        }
        Kind::Glass | Kind::Paper => {
            let mut canvas = Canvas::new(WIDTH, HEIGHT, (scale / across).clamp(0.5, 3.0));
            if q.kind == Kind::Glass {
                ribbon::draw(&mut canvas, &ribbon::Pose { flow: 1.0, lamp: 4.2, ring: -1.0, dark: q.dark });
            } else {
                let hills = fold::mesh(1.0, q.dark);
                canvas.bands(|band| fold::draw(band, &hills, washi(), q.dark, 1.0));
            }
            Box::new(move |x, y| look_up(&canvas, x, y))
        }
        _ => {
            let fib = fibres();
            let hills: Vec<_> = (0..3).map(|b| ink::mount(b, q.dark, fib)).collect();
            let boat = ink::boat(q.dark);
            Box::new(move |x, y| {
                let mut p = clear();
                for hill in &hills {
                    let h = hill(x, y);
                    p.over(h.c, h.a);
                }
                let b = boat(x - 232.0, y - 374.0);
                p.over(b.c, b.a);
                p
            })
        }
    };
    // How much of the height the scene takes to come out of the ground.
    let (rise, strength) = match (q.kind, q.dark) {
        (Kind::Porcelain, false) => (0.12, 0.92),
        (Kind::Porcelain, true) => (0.12, 0.78),
        (Kind::Glass, false) => (0.45, 0.85),
        (Kind::Glass, true) => (0.45, 0.80),
        (Kind::Paper, _) => (0.30, 1.0),
        _ => (0.30, 0.85),
    };
    Box::new(move |x, y| {
        if !(0.0..q.width).contains(&x) || !(0.0..q.height).contains(&y) {
            return clear();
        }
        let (sx, sy) = place(x, y);
        let mut p = draw(sx, sy);
        // The lower corners are those of the window; above there is no edge.
        let corner = if y > q.height - q.radius { sd(x, y, q.width, q.height, q.radius) } else { -1.0 };
        p.a *= strength * sm(0.0, rise * q.height, y) * (0.5 - corner * scale).clamp(0.0, 1.0);
        p
    })
}

fn look_up(canvas: &Canvas, x: f32, y: f32) -> Px {
    let at = |v: f32, n: usize| ((v * canvas.scale) as usize).min(n - 1);
    let p = canvas.pixels[at(y, canvas.height) * canvas.width + at(x, canvas.width)];
    let a = p[3] as f32;
    Px { c: [0, 1, 2].map(|i| p[i] as f32 / a.max(1.0)), a: a / 255.0 }
}

/// One line of ornament at the foot of a low card, as each craft would end a rim.
fn trim(q: Surface) -> Paint {
    let (w, h) = (q.width, q.height);
    Box::new(move |x, y| {
        let mut p = clear();
        if x < 1.5 || x > w - 1.5 || y < 0.0 || y > h {
            return p;
        }
        let corner = if q.radius > 0.0 { sd(x, y, w, h, q.radius) } else { -9.0 };
        let up = h - y;
        let ends = sm(0.0, 1.0, -corner);
        match q.kind {
            // A row of lotus petals over a ring, as round the foot of a bowl.
            Kind::Porcelain => {
                let line: V = if q.dark { [0.58, 0.73, 1.0] } else { [0.07, 0.20, 0.60] };
                let brush = 0.75 + 0.5 * noise(x * 0.12, y * 0.12, 9);
                let n = (w / 15.0).round().max(1.0);
                let u = ((x / w * n).fract() * 2.0 - 1.0).abs();
                // A petal is round at the shoulder and comes to a point.
                let edge = |u: f32| 10.5 * (1.0 - u.powf(2.4)).max(0.0).powf(0.62) + 1.2 * (1.0 - u * 5.0).max(0.0);
                let foot = up - 3.6;
                let d = (foot - edge(u)).max((u - 0.93) * 7.5);
                let mark = |d: f32, w: f32| 1.0 - sm(-0.35, 0.55, d.abs() - w * brush);
                if foot > 0.0 {
                    let heart = foot - edge((u * 1.75).min(1.0)) * 0.62;
                    p.over(line, sm(0.6, -0.6, heart) * 0.42);
                    p.over(line, mark(d, 0.42) * 0.72);
                }
                p.over(line, mark(foot, 0.45) * 0.8);
                p.over(line, mark(up - 1.6, 0.25) * 0.6);
            }
            // White light, taken apart at a cut edge.
            Kind::Glass => {
                let t = x / w;
                let hue = |o: f32| 0.5 + 0.5 * (std::f32::consts::TAU * (t * 1.15 + o)).cos();
                let c = [hue(0.55), hue(0.20), hue(0.88)].map(|v| if q.dark { 0.55 + v * 0.45 } else { 0.42 + v * 0.50 });
                let fade = sm(0.0, 0.25, t) * sm(1.0, 0.75, t);
                p.over(c, (-((up - 5.0) / 0.8).powi(2)).exp() * fade * 0.8);
                p.over(c, (-((up - 5.0) / 7.0).powi(2)).exp() * fade * 0.20);
            }
            // A strip folded to and fro: every other face in shade.
            Kind::Paper => {
                let n = (w / 13.0).round().max(1.0);
                let u = x / w * n;
                let (i, f) = (u.floor() as i32, u.fract());
                let v = (up - 2.0) / 9.0;
                if (0.0..1.0).contains(&v) {
                    let lit = f > v;
                    let hills: [V; 3] = if q.dark {
                        [[0.70, 0.32, 0.13], [0.86, 0.46, 0.20], [0.52, 0.22, 0.09]]
                    } else {
                        [[0.96, 0.62, 0.42], [0.98, 0.80, 0.60], [0.80, 0.30, 0.18]]
                    };
                    let c = hills[i.rem_euclid(3) as usize].map(|c| c * if lit { 1.0 } else { 0.84 });
                    let grain = (fbm(x * 0.9, y * 0.9, 12) - 0.5) * 0.10;
                    p.over(c.map(|c| c * (1.0 + grain)), 1.0);
                    let ridge = (f - v).abs() * w / n;
                    p.over([1.0, 0.94, 0.84], (1.0 - sm(0.2, 0.9, ridge)) * 0.5);
                }
            }
            // One stroke of the brush: it lands wet and leaves dry.
            _ => {
                let c: V = if q.dark { [0.86, 0.88, 0.93] } else { [0.075, 0.08, 0.095] };
                let t = ((x - 16.0) / (w - 32.0)).clamp(-0.05, 1.05);
                let mid = 7.0 + (fbm(x * 0.012, 0.0, 5) - 0.5) * 5.0;
                let wide = 2.6 * sm(-0.01, 0.03, t) * (1.0 - 0.55 * t) * (0.8 + 0.5 * noise(x * 0.05, 3.0, 6));
                let hair = noise(x * 0.03, up * 2.6, 7);
                let dry = sm(t * 0.95 - 0.12, t * 0.95 + 0.12, hair);
                p.over(c, (1.0 - sm(-0.5, 0.7, (up - mid).abs() - wide)) * dry * sm(1.03, 0.9, t) * sm(-0.012, 0.008, t) * 0.75);
            }
        }
        p.a *= ends;
        p
    })
}

/// The scene as a surface sees it, with the margin every surface has.
pub(crate) fn at(paint: &Paint, sx: f32, sy: f32) -> Px {
    paint(sx - PAD, sy - PAD)
}
