//! Shapes for the pictures in `ui/chart.slint`: stacked bands, and tiles whose
//! area is their value. Pure sums; `bind_charts!` connects them to a window.

use std::fmt::Write;

/// Bands on top of each other, one per series, the first at the bottom. Values run
/// from the oldest to the newest. Gives a closed path per series, then the top edge
/// of each, in a box of `w` by `h` where `most` reaches the top.
pub fn bands(series: &[Vec<f32>], most: f32, w: f32, h: f32) -> Vec<String> {
    let n = series.iter().map(Vec::len).max().unwrap_or(0);
    if n < 2 || w <= 0.0 || h <= 0.0 {
        return vec![String::new(); series.len() * 2];
    }
    let x = |i: usize| w * i as f32 / (n - 1) as f32;
    let mut floor = vec![h; n];
    let (mut fills, mut edges) = (Vec::new(), Vec::new());
    for values in series {
        let top: Vec<f32> = (0..n)
            .map(|i| {
                let v = values.get(i).copied().unwrap_or(0.0).max(0.0);
                (floor[i] - v / most.max(f32::EPSILON) * h).max(0.0)
            })
            .collect();
        // A smooth line that never passes the values it joins (Steffen's slopes).
        let slope = |y: &[f32], i: usize| -> f32 {
            if i == 0 || i == n - 1 {
                return 0.0;
            }
            let (a, b) = (y[i] - y[i - 1], y[i + 1] - y[i]);
            if a * b <= 0.0 {
                return 0.0;
            }
            a.signum() * a.abs().min(b.abs()).min((a + b).abs() / 4.0) * 2.0
        };
        let curve = |out: &mut String, y: &[f32], back: bool| {
            for k in 1..n {
                let (i, j, way) = if back { (n - k, n - 1 - k, -1.0) } else { (k - 1, k, 1.0) };
                let third = (x(j) - x(i)) / 3.0;
                let (a, b) = (y[i] + way * slope(y, i) / 3.0, y[j] - way * slope(y, j) / 3.0);
                let _ = write!(out, "C{:.1} {a:.1} {:.1} {b:.1} {:.1} {:.1}", x(i) + third, x(j) - third, x(j), y[j]);
            }
        };
        let mut edge = format!("M0 {:.1}", top[0]);
        curve(&mut edge, &top, false);
        let mut fill = edge.clone();
        let _ = write!(fill, "L{w:.1} {:.1}", floor[n - 1]);
        curve(&mut fill, &floor, true);
        fill.push('Z');
        fills.push(fill);
        edges.push(edge);
        floor = top;
    }
    fills.append(&mut edges);
    fills
}

/// Tiles that fill `w` by `h`, each as large as its value, as near to squares as they
/// go. Gives x, y, width and height per value, in the order given.
pub fn tiles(values: &[f32], w: f32, h: f32) -> Vec<[f32; 4]> {
    let mut out = vec![[0.0; 4]; values.len()];
    let mut order: Vec<usize> = (0..values.len()).filter(|&i| values[i] > 0.0).collect();
    order.sort_by(|&a, &b| values[b].total_cmp(&values[a]));
    let total: f32 = order.iter().map(|&i| values[i]).sum();
    if total <= 0.0 || w <= 0.0 || h <= 0.0 {
        return out;
    }
    let scale = w * h / total;
    let area = |i: usize| values[i] * scale;
    let (mut x, mut y, mut w, mut h) = (0.0, 0.0, w, h);
    let mut rest = &order[..];
    while !rest.is_empty() {
        let side = w.min(h).max(f32::EPSILON);
        let worst = |n: usize| {
            let sum: f32 = rest[..n].iter().map(|&i| area(i)).sum();
            let deep = sum / side;
            let long = |i: usize| area(i) / deep;
            let ratio = |i: usize| (long(i) / deep).max(deep / long(i));
            ratio(rest[0]).max(ratio(rest[n - 1]))
        };
        let mut n = 1;
        while n < rest.len() && worst(n + 1) <= worst(n) {
            n += 1;
        }
        let deep = rest[..n].iter().map(|&i| area(i)).sum::<f32>() / side;
        let mut at = 0.0;
        for &i in &rest[..n] {
            let long = area(i) / deep;
            out[i] = if w >= h { [x, y + at, deep, long] } else { [x + at, y, long, deep] };
            at += long;
        }
        if w >= h {
            (x, w) = (x + deep, w - deep);
        } else {
            (y, h) = (y + deep, h - deep);
        }
        rest = &rest[n..];
    }
    out
}

/// Which band is under a point, the first at the bottom; -1 for none.
pub fn band_at(series: &[Vec<f32>], most: f32, w: f32, h: f32, [x, y]: [f32; 2]) -> i32 {
    let n = series.iter().map(Vec::len).max().unwrap_or(0);
    if n < 2 || !(0.0..w).contains(&x) {
        return -1;
    }
    let at = x / w * (n - 1) as f32;
    let (i, f) = (at as usize, at.fract());
    let up = (h - y) / h * most;
    let mut sum = 0.0;
    for (b, values) in series.iter().enumerate() {
        let v = |i: usize| values.get(i).copied().unwrap_or(0.0).max(0.0);
        sum += v(i) + (v(i + 1) - v(i)) * f;
        if up >= 0.0 && up < sum {
            return b as i32;
        }
    }
    -1
}

/// Which box of x, y, width and height holds a point, -1 for none.
pub fn box_at(boxes: &[f32], [x, y]: [f32; 2]) -> i32 {
    let hit = |b: &[f32]| x >= b[0] && y >= b[1] && x < b[0] + b[2] && y < b[1] + b[3];
    boxes.chunks_exact(4).position(hit).map_or(-1, |i| i as i32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_band_closes_and_stands_on_the_one_below() {
        let p = bands(&[vec![1.0, 1.0], vec![1.0, 0.0]], 2.0, 100.0, 50.0);
        assert_eq!(p.len(), 4);
        assert_eq!(p[2], "M0 25.0C33.3 25.0 66.7 25.0 100.0 25.0");
        assert_eq!(p[3], "M0 0.0C33.3 0.0 66.7 25.0 100.0 25.0");
        assert!(p[1].ends_with("0.0 25.0Z"));
        assert_eq!(bands(&[vec![1.0]], 1.0, 10.0, 10.0), ["", ""]);
    }

    #[test]
    fn a_point_finds_its_band_and_its_box() {
        let s = [vec![1.0, 1.0], vec![1.0, 3.0]];
        let at = |x, y| band_at(&s, 4.0, 100.0, 40.0, [x, y]);
        assert_eq!([at(0.0, 35.0), at(0.0, 25.0), at(0.0, 5.0), at(99.0, 5.0), at(120.0, 35.0)], [0, 1, -1, 1, -1]);
        let boxes = [0.0, 0.0, 10.0, 10.0, 10.0, 0.0, 5.0, 10.0];
        assert_eq!([box_at(&boxes, [3.0, 3.0]), box_at(&boxes, [12.0, 9.0]), box_at(&boxes, [16.0, 3.0])], [0, 1, -1]);
    }

    #[test]
    fn tiles_cover_the_box_by_value() {
        let v = [1.0, 6.0, 2.0, 0.0, 3.0];
        let t = tiles(&v, 120.0, 100.0);
        for (v, t) in v.iter().zip(&t) {
            assert!((t[2] * t[3] - v * 1000.0).abs() < 1.0);
            assert!(t[0] + t[2] < 120.1 && t[1] + t[3] < 100.1);
        }
    }
}
