//! Triangles on the CPU: every number of a corner is carried across the face.

/// Rows of a picture that one thread fills.
pub(crate) struct Band<'a> {
    pub width: usize,
    /// Physical pixels per logical pixel.
    pub scale: f32,
    /// First row of the band in the picture.
    pub top: usize,
    pub rows: &'a mut [[u8; 4]],
}

/// Fills one triangle. The first two numbers of a corner are x and y in logical
/// pixels; `shade` gets all of them for the middle of each pixel.
#[inline]
pub(crate) fn triangle<const N: usize>(
    band: &mut Band,
    [a, b, c]: [&[f32; N]; 3],
    shade: impl Fn(&mut [u8; 4], &[f32; N]),
) {
    let (scale, width) = (band.scale, band.width);
    let first = band.top as f32;
    let last = (band.top + band.rows.len() / width) as f32;
    let top = (a[1].min(b[1]).min(c[1]) * scale - 0.5).ceil().max(first);
    let low = (a[1].max(b[1]).max(c[1]) * scale - 0.5).ceil().min(last);
    if top >= low {
        return;
    }
    let p = [a, b, c].map(|v| (v[0] * scale, v[1] * scale));
    let (e1x, e1y) = (p[1].0 - p[0].0, p[1].1 - p[0].1);
    let (e2x, e2y) = (p[2].0 - p[0].0, p[2].1 - p[0].1);
    let area = e1x * e2y - e1y * e2x;
    if area.abs() < 1e-4 {
        return;
    }
    let inv = 1.0 / area;
    // How each number changes for one pixel to the right.
    let (ub, uc) = (e2y * inv, -e1y * inv);
    let across: [f32; N] = std::array::from_fn(|i| (b[i] - a[i]) * ub + (c[i] - a[i]) * uc);
    for y in top as usize..low as usize {
        let py = y as f32 + 0.5;
        let (mut left, mut right) = (f32::MAX, f32::MIN);
        for i in 0..3 {
            let (q, r) = (p[i], p[(i + 1) % 3]);
            if (q.1 <= py) != (r.1 <= py) {
                let x = q.0 + (py - q.1) / (r.1 - q.1) * (r.0 - q.0);
                left = left.min(x);
                right = right.max(x);
            }
        }
        let from = (left - 0.5).ceil().max(0.0);
        let to = (right - 0.5).ceil().min(width as f32);
        if from >= to {
            continue;
        }
        let (dx, dy) = (from + 0.5 - p[0].0, py - p[0].1);
        let wb = (dx * e2y - dy * e2x) * inv;
        let wc = (e1x * dy - e1y * dx) * inv;
        let mut v: [f32; N] =
            std::array::from_fn(|i| a[i] + (b[i] - a[i]) * wb + (c[i] - a[i]) * wc);
        let row = (y - band.top) * width;
        for px in &mut band.rows[row + from as usize..row + to as usize] {
            shade(px, &v);
            for i in 0..N {
                v[i] += across[i];
            }
        }
    }
}
