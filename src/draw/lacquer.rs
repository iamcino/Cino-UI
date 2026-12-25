//! Tết, in lacquer: the season's own material. Coat lies over coat (brown, black,
//! cinnabar, gold leaf, crushed eggshell) and a touch polishes the upper ones away.

use crate::draw::material::{fbm, hash, m3, mix, noise, sd, sm, Part, Px, Surface, PAD, V};

/// Crushed eggshell set in lacquer and ground flat: cells of about `z`, with cracks.
pub(crate) fn shell(x: f32, y: f32, z: f32, egg: V, crack: V, k: f32) -> V {
    let (x, y) = (x / z, y / z);
    let (i, j) = (x.floor() as i32, y.floor() as i32);
    let (mut near, mut next, mut own) = (9f32, 9f32, 0.);
    for b in j - 1..=j + 1 {
        for a in i - 1..=i + 1 {
            let (dx, dy) = (a as f32 + 0.07 + 0.86 * hash(a, b, 91) - x, b as f32 + 0.07 + 0.86 * hash(a, b, 92) - y);
            let d = dx * dx + dy * dy;
            if d < near {
                (next, near, own) = (near, d, hash(a, b, 93));
            } else if d < next {
                next = d;
            }
        }
    }
    let gap = next.sqrt() - near.sqrt();
    m3(egg.map(|v| v * (0.985 + 0.03 * own)), crack, (1. - sm(0.03, 0.11, gap)) * k)
}
/// Gold leaf (or a leaf of any colour) laid in squares that overlap. `torn` 0..1 lets
/// the coat below show in places; a small key with words on it takes none.
pub(crate) fn leaf(x: f32, y: f32, seed: f32, c: V, under: V, torn: f32) -> V {
    let (u, v) = (x / 34. + seed, y / 34. + seed);
    let (fu, fv) = (u - u.floor(), v - v.floor());
    let k = 0.93 + 0.13 * hash(u.floor() as i32, v.floor() as i32, 94);
    let k = k * (1. + (noise(x * 0.05, y * 0.5, 95) - 0.5) * 0.10);
    let seam = sm(0.055, 0., fu.min(fv));
    let c = m3(c.map(|v| v * k), [1., 0.83, 0.46], seam * 0.55);
    if torn <= 0. {
        return c;
    }
    let hole = sm(0.70, 0.78, fbm(x * 0.055 + seed * 3., y * 0.055, 96) + 0.10 * noise(x * 0.9, y * 0.9, 97));
    m3(c, under, hole * 0.55 * torn)
}
/// Gold dust: how much of a grain covers a point, at most one grain in each square
/// of 6 units. `many` is the share of squares that have one.
pub(crate) fn dust(x: f32, y: f32, many: f32) -> f32 {
    let (i, j) = ((x / 6.).floor() as i32, (y / 6.).floor() as i32);
    if hash(i, j, 102) >= many {
        return 0.;
    }
    let size = 0.45 + 0.65 * hash(i, j, 103).powi(2);
    let at = [i as f32 * 6. + 1.5 + 3. * hash(i, j, 117), j as f32 * 6. + 1.5 + 3. * hash(i, j, 118)];
    sm(size + 0.45, size - 0.25, (x - at[0]).hypot(y - at[1])) * (0.45 + 0.5 * hash(i, j, 119))
}
/// Cinnabar or any other pigment in lacquer: deep where the coat is thick.
fn coat(m: f32, c: V) -> V {
    let t = sm(0.25, 0.75, m);
    c.map(|v| v * mix(0.70, 1.14, t))
}

/// One pixel of a surface of Tết, like the other materials' `surface_at`.
pub(crate) fn surface_at(q: &Surface, s: f32, sx: f32, sy: f32) -> Px {
    let mut p = Px { c: [0.; 3], a: 0. };
    let (x, y) = (sx - PAD, sy - PAD);
    // Ground flat, so its corners are tighter than glaze or glass.
    let radius = q.radius.min(q.height / 2.);
    let box_at = |x: f32, y: f32| sd(x, y, q.width, q.height, radius);
    let d = box_at(x, y);
    if d > PAD {
        return p;
    }
    let dark = q.dark;
    let cover = |d: f32| (0.5 - d * s).clamp(0., 1.);
    let soft = |ox: f32, oy: f32, blur: f32| 1. - sm(-blur, blur, box_at(x - ox, y - oy));
    let night: V = if dark { [0.; 3] } else { [0.23, 0.10, 0.05] };
    let e = 0.5;
    let slope = [box_at(x + e, y) - box_at(x - e, y), box_at(x, y + e) - box_at(x, y - e)];
    // 1 where the edge faces the lamp in the upper left.
    let lit = -(slope[0] * 0.57 + slope[1] * 0.82);
    let own = q.seed as f32 * 37. % 300.;
    let line = |at: f32, wide: f32| (1. - ((d + at).abs() / wide)).clamp(0., 1.);
    match q.part {
        // Drawn by `scene::foot`.
        Part::Scene => {}
        Part::Frame => {
            let out = 1. - cover(d);
            p.over([0.04, 0.015, 0.01], out * soft(0., 5., 17.) * if dark { 0.85 } else { 0.40 });
            p.over([0.04, 0.015, 0.01], out * soft(0., 1., 3.) * if dark { 0.65 } else { 0.26 });
        }
        Part::Card => {
            // Away from the edge there is only the top coat.
            let flat = d < -6.;
            if !flat {
                p.over(night, soft(1., 6., 12.) * if dark { 0.55 } else { 0.15 });
                p.over(night, soft(0.4, 1.6, 2.4) * if dark { 0.55 } else { 0.22 });
            }
            if d > 1. {
                return p;
            }
            let m = fbm((x + own) * 0.010, (y + own) * 0.010, 98);
            let c: V = if dark {
                m3([0.066, 0.036, 0.028], [0.122, 0.052, 0.034], sm(0.35, 0.80, m))
            } else {
                m3([0.996, 0.982, 0.950], [0.984, 0.960, 0.915], sm(0.30, 0.75, m))
            };
            if flat {
                return Px { c, a: 1. };
            }
            p.over(c, cover(d));
            // The ground edge shows the coats as thin lines.
            p.over(if dark { [0.52, 0.12, 0.06] } else { [0.62, 0.16, 0.09] }, line(0.9, 0.7) * if dark { 0.75 } else { 0.42 });
            p.over([0.90, 0.68, 0.31], line(1.9, 0.7) * if dark { 0.38 } else { 0.55 });
            p.over([1.; 3], line(3.2, 0.9) * lit.max(0.).powi(2) * if dark { 0.12 } else { 0.70 });
        }
        Part::Well => {
            let c: V = if dark { [0.040, 0.020, 0.016] } else { [0.918, 0.876, 0.800] };
            p.over(c, cover(d));
            let shade = 1. - soft(1., 3., 4.);
            p.over(night, shade * cover(d) * if dark { 0.55 } else { 0.22 });
            p.over([0.90, 0.68, 0.31], line(0.7, 0.7) * (-lit).max(0.) * if dark { 0.35 } else { 0.60 });
        }
        Part::Key => key(&mut p, q, [x, y], d, lit, own, s, soft(0., 0., 0.8)),
    }
    p
}

/// A slip of lacquer. Going on, the coats are polished off from the finger outwards,
/// so each of them shows for a moment as a ring.
#[allow(clippy::too_many_arguments)]
fn key(p: &mut Px, q: &Surface, [x, y]: [f32; 2], d: f32, lit: f32, own: f32, s: f32, near: f32) {
    let dark = q.dark;
    let cover = |d: f32| (0.5 - d * s).clamp(0., 1.);
    let radius = q.radius.min(q.height / 2.);
    let up = if q.height < 40. { 1.6 } else { 2.6 } * (1. - 0.75 * q.press.max(q.on * 0.4));
    let shadow = 1. - sm(-up * 1.8 - 0.6, up * 1.8 + 0.6, sd(x - up * 0.4, y - up, q.width, q.height, radius));
    let night: V = if dark { [0.; 3] } else { [0.23, 0.10, 0.05] };
    p.over(night, shadow * if dark { 0.62 } else { 0.30 });
    p.over(night, near * 0.10);
    let (gx, gy) = (x + own, y + own * 0.7);
    let m = fbm(gx * 0.022, gy * 0.022, 99);
    let bare: V = if dark { m3([0.090, 0.048, 0.034], [0.150, 0.066, 0.040], m) } else { m3([0.998, 0.980, 0.935], [0.978, 0.945, 0.880], m) };
    let mut c = bare;
    if q.on > 0. {
        let fill: V = q.accent.map(|v| v as f32 / 255.);
        let big = sm(48., 90., q.height.min(q.width));
        let done = if dark { leaf(gx, gy, own * 0.01, fill, [0.62, 0.15, 0.06], big) } else { coat(m, fill) };
        let reach = q.width.max(q.height) * 1.25;
        let rough = (fbm(gx * 0.05, gy * 0.05, 100) - 0.5) * 18.;
        let far = (x - q.touch.0).hypot(y - q.touch.1) + rough;
        // How far below the surface the polish has come at this point, 0..1.
        let r = if q.on >= 1. { 1. } else { ((reach * q.on * 1.25 - far) / 16.).clamp(0., 1.) };
        let rings: [(f32, V); 3] = if dark {
            [(0.0, [0.27, 0.10, 0.045]), (0.34, [0.60, 0.10, 0.055]), (0.68, done)]
        } else {
            [(0.0, [0.88, 0.66, 0.30]), (0.34, [0.30, 0.10, 0.045]), (0.68, done)]
        };
        for (from, ring) in rings {
            c = m3(c, ring, sm(from, from + 0.22, r));
        }
    }
    p.over(c, cover(d));
    // The ground edge: black, cinnabar, gold.
    let coats: [(f32, V); 3] = [
        (0.55, if dark { [0.020, 0.012, 0.010] } else { [0.24, 0.08, 0.045] }),
        (1.45, [0.66, 0.13, 0.065]),
        (2.30, [0.90, 0.68, 0.31]),
    ];
    let strong = mix(if dark { 0.62 } else { 0.55 }, 0.85, q.on);
    for (at, ring) in coats {
        p.over(ring, (1. - ((d + at).abs() - 0.22).max(0.) / 0.42).clamp(0., 1.) * cover(d) * strong);
    }
    // The clear top coat: one sharp line of light, and a glow where it was rubbed.
    let gloss = (1. - ((d + 3.9).abs() / 1.0)).clamp(0., 1.) * lit.max(0.).powi(2);
    p.over([1.; 3], gloss * mix(if dark { 0.20 } else { 0.8 }, 0.42, q.on) * cover(d));
    let warm = q.press.max(q.glow) * (-((x - q.touch.0).powi(2) + (y - q.touch.1).powi(2)) / 700.).exp();
    p.over([1., 0.86, 0.55], warm * cover(d) * if dark { 0.16 } else { mix(0.22, 0.12, q.on) });
}

/// The ground of a window: black lacquer with a little gold dust, or eggshell
/// ground flat. `u`, `v` 0..1 across and down.
pub(crate) fn ground_at(dark: bool, x: f32, y: f32, u: f32, v: f32) -> Px {
    let grain = hash((x * 2.) as i32, (y * 2.) as i32, 3) - 0.5;
    let window = (-(((u - 0.16) * 0.55 + (v - 0.06) * 0.83).powi(2)) * 26.).exp() * 0.028;
    let c = if dark {
        let m = fbm(x * 0.0045 + 3., y * 0.0045 + 3., 101);
        let c = m3([0.030, 0.019, 0.016], [0.110, 0.035, 0.020], sm(0.42, 0.85, m * 0.75 + v * 0.32));
        m3(c, [0.88, 0.63, 0.27], dust(x, y, 0.012 + 0.012 * v))
    } else {
        shell(x, y, 17., m3([0.950, 0.935, 0.905], [0.922, 0.897, 0.852], v), [0.74, 0.67, 0.58], 0.15)
    };
    Px { c: c.map(|c| c + window + grain * 0.006), a: 1. }
}

/// Between two rows: a hair of cinnabar with gold rubbed into it.
pub(crate) fn rule_at(dark: bool, seed: u32, x: f32, y: f32, u: f32) -> Px {
    let mut p = Px { c: [0.; 3], a: 0. };
    let ends = sm(0., 0.02, u) * sm(1., 0.98, u);
    let on = |at: f32, wide: f32| (1. - (y - at).abs() / wide).clamp(0., 1.) * ends;
    p.over(if dark { [0.55, 0.14, 0.07] } else { [0.60, 0.20, 0.12] }, on(1.4, 0.8) * if dark { 0.60 } else { 0.38 });
    let worn = sm(0.35, 0.65, noise(x * 0.05, 1., seed + 7));
    p.over([0.90, 0.68, 0.31], on(2.1, 0.7) * worn * if dark { 0.55 } else { 0.70 });
    p
}
