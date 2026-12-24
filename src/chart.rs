//! Shapes for the pictures in `ui/chart.slint`: stacked bands, a flow between two
//! sides, and tiles whose area is their value. Pure sums; bind them with
//! [`bind_charts!`](crate::bind_charts).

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

/// One stream from an end on the left to an end on the right.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stream {
    pub from: usize,
    pub to: usize,
    pub value: f32,
}

/// Where the ends of a flow stand and the shape of each stream.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Flow {
    /// Top and height of every end.
    pub left: Vec<[f32; 2]>,
    pub right: Vec<[f32; 2]>,
    /// One closed path per stream, in the order given.
    pub paths: Vec<String>,
    /// For each stream, its top on the left, on the right, and how wide it is.
    pub places: Vec<[f32; 3]>,
}

/// Ends share the height by what passes through them, `gap` apart.
pub fn flow(streams: &[Stream], sides: [usize; 2], w: f32, h: f32, gap: f32) -> Flow {
    let sum = |side: usize, i: usize| -> f32 {
        let at = |s: &&Stream| if side == 0 { s.from == i } else { s.to == i };
        streams.iter().filter(at).map(|s| s.value.max(0.0)).sum()
    };
    let total: f32 = streams.iter().map(|s| s.value.max(0.0)).sum();
    if total <= 0.0 || w <= 0.0 || h <= 0.0 {
        return Flow { paths: vec![String::new(); streams.len()], places: vec![[0.0; 3]; streams.len()], ..Flow::default() };
    }
    // One scale for both sides, so a stream is as wide where it lands as where it left.
    let gaps = (sides[0].max(sides[1]).max(1) - 1) as f32 * gap;
    let scale = (h - gaps).max(1.0) / total;
    let ends = |side: usize| -> Vec<[f32; 2]> {
        let n = sides[side];
        let gap = if n > 1 { (h - total * scale) / (n - 1) as f32 } else { 0.0 };
        let mut y = if n > 1 { 0.0 } else { (h - total * scale) / 2.0 };
        (0..n)
            .map(|i| {
                let tall = sum(side, i) * scale;
                let end = [y, tall];
                y += tall + gap;
                end
            })
            .collect()
    };
    let (left, right) = (ends(0), ends(1));
    let mut used = [vec![0.0f32; sides[0]], vec![0.0f32; sides[1]]];
    // Streams leave an end in the order of where they go, and the other way round,
    // so that two streams of one end do not cross.
    let mut offset = vec![[0.0f32; 2]; streams.len()];
    for side in 0..2 {
        let mut order: Vec<usize> = (0..streams.len()).collect();
        order.sort_by_key(|&i| if side == 0 { (streams[i].from, streams[i].to) } else { (streams[i].to, streams[i].from) });
        for i in order {
            let end = if side == 0 { streams[i].from } else { streams[i].to };
            if end < sides[side] {
                offset[i][side] = used[side][end];
                used[side][end] += streams[i].value.max(0.0) * scale;
            }
        }
    }
    let place = |(s, [out, into]): (&Stream, &[f32; 2])| match (left.get(s.from), right.get(s.to)) {
        (Some(a), Some(b)) => [a[0] + out, b[0] + into, s.value.max(0.0) * scale],
        _ => [0.0; 3],
    };
    let places: Vec<[f32; 3]> = streams.iter().zip(&offset).map(place).collect();
    let path = |&[a, b, t]: &[f32; 3]| {
        if t <= 0.0 {
            return String::new();
        }
        let m = w / 2.0;
        format!(
            "M0 {a:.1}C{m:.1} {a:.1} {m:.1} {b:.1} {w:.1} {b:.1}L{w:.1} {:.1}C{m:.1} {:.1} {m:.1} {:.1} 0 {:.1}Z",
            b + t, b + t, a + t, a + t
        )
    };
    let paths = places.iter().map(path).collect();
    Flow { left, right, paths, places }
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

/// Connects the charts of a window. Call it once after the window is made and keep
/// what it returns as long as the window. The app's main `.slint` must re-export the
/// global: `export { Charts } from "@cino-ui";`
///
/// `let _charts = cino_ui::bind_charts!(ui, Charts);`
///
/// With the feature `gl` on the FemtoVG renderer the charts are made of the window's
/// material and answer to touch; this takes the window's rendering notifier.
/// Otherwise they are flat.
#[cfg(feature = "runtime")]
#[macro_export]
macro_rules! bind_charts {
    ($ui:expr, $charts:ident) => {{
        use ::slint::{ComponentHandle as _, Model as _};
        use ::std::rc::Rc;
        use $crate::live::{Board, End, Frame, Stream, Tell, Tile as LiveTile, What};
        let ui = &$ui;
        let (tell, window) = (ui.as_weak(), ui.as_weak());
        let board = Rc::new(Board::new(
            Box::new(move |run| {
                if let Some(ui) = window.upgrade() {
                    run(ui.window());
                }
            }),
            Box::new(move |what| {
                let Some(ui) = tell.upgrade() else { return };
                match what {
                    Tell::Lit(on) => ui.global::<$charts>().set_lit(on),
                    Tell::Turn(n) => ui.global::<$charts>().set_turn(n),
                }
            }),
        ));
        let c = ui.global::<$charts>();
        fn list<T: Clone + 'static>(v: Vec<T>) -> ::slint::ModelRc<T> {
            ::slint::ModelRc::new(::slint::VecModel::from(v))
        }
        let words = |v: Vec<String>| list(v.into_iter().map(::slint::SharedString::from).collect());
        let values = |series: &::slint::ModelRc<_>| -> Vec<Vec<f32>> {
            series.iter().map(|s: Band| s.values.iter().collect()).collect()
        };
        c.on_bands(move |series, most, w, h| words($crate::chart::bands(&values(&series), most, w, h)));
        c.on_band_at(move |series, most, w, h, x, y| $crate::chart::band_at(&values(&series), most, w, h, [x, y]));
        let flow = |streams: &::slint::ModelRc<_>, left: i32, right: i32, w: f32, h: f32, gap: f32| {
            let streams: Vec<_> = streams
                .iter()
                .map(|s: FlowStream| $crate::chart::Stream { from: s.from as usize, to: s.to as usize, value: s.value })
                .collect();
            $crate::chart::flow(&streams, [left as usize, right as usize], w, h, gap)
        };
        c.on_streams(move |streams, left, right, w, h, gap| words(flow(&streams, left, right, w, h, gap).paths));
        c.on_ends(move |streams, left, right, h, gap, to| {
            let flow = flow(&streams, left, right, 1.0, h, gap);
            list(if to { flow.right } else { flow.left }.concat())
        });
        c.on_tiles(|values, w, h| {
            let values: Vec<f32> = values.iter().map(|v| v.value).collect();
            list($crate::chart::tiles(&values, w, h).concat())
        });
        c.on_box_at(|boxes, x, y| $crate::chart::box_at(&boxes.iter().collect::<Vec<f32>>(), [x, y]));

        let ids = ::std::cell::Cell::new(0);
        c.on_join(move || {
            ids.set(ids.get() + 1);
            ids.get()
        });
        let frame = |f: ChartFrame| {
            let rgb = |c: ::slint::Color| [c.red(), c.green(), c.blue()].map(|v| v as f32 / 255.0);
            Frame {
                id: f.id,
                size: [f.width, f.height],
                scale: f.scale,
                kind: f.material,
                dark: f.dark,
                tones: [rgb(f.strong), rgb(f.middle), rgb(f.pale)],
                pointer: [f.x, f.y],
                over: f.over,
                down: f.down,
                still: f.still,
            }
        };
        let to = board.clone();
        c.on_band_picture(move |f, _, series, most, current| {
            to.show(frame(f), What::Bands { values: values(&series), most, current })
        });
        let to = board.clone();
        c.on_tile_picture(move |f, _, tiles, boxes, gap| {
            let boxes: Vec<f32> = boxes.iter().collect();
            let tiles = tiles.iter().zip(boxes.chunks_exact(4)).filter(|(_, b)| b[2] > gap && b[3] > gap);
            let tiles = tiles.map(|(t, b)| LiveTile {
                key: $crate::live::key(&t.label, &t.text),
                at: [b[0], b[1], b[2] - gap, b[3] - gap],
                tone: if t.marked { 0.62 } else { 0.93 },
                chosen: t.chosen,
            });
            to.show(frame(f), What::Tiles(tiles.collect()))
        });
        let to = board.clone();
        c.on_flow_picture(move |f, _, streams, from, ends, gap, x0, x1, current, live| {
            let shape = flow(&streams, from.row_count() as i32, ends.row_count() as i32, x1 - x0, f.height, gap);
            let streams = streams.iter().zip(&shape.places).map(|(s, &[from, to, thick])| Stream {
                from,
                to,
                thick,
                marked: ends.row_data(s.to as usize).is_some_and(|e| e.marked),
                dim: current >= 0 && current != s.from,
                raised: current == s.from,
            });
            let mark = |x: f32, list: &[[f32; 2]], tone: &dyn Fn(usize) -> f32| -> Vec<End> {
                list.iter().enumerate().map(|(i, e)| End { at: [x, e[0], 6.0, e[1].max(2.0)], tone: tone(i) }).collect()
            };
            let mut bars = mark(x0 - 5.0, &shape.left, &|_| 0.0);
            bars.extend(mark(x1 - 1.0, &shape.right, &|i| {
                if ends.row_data(i).is_some_and(|e: FlowEnd| e.marked) { 0.0 } else { 0.62 }
            }));
            let what = What::Flow { x: [x0, x1], streams: streams.collect(), ends: bars, live };
            to.show(frame(f), what)
        });
        let to = board.clone();
        c.on_week_picture(move |f, _, hours, brushes, x0, h| {
            let n = brushes - 1;
            let tone = |b: i32| if b >= n { 2.0 } else if n < 2 { 0.0 } else { b as f32 / n as f32 * 1.24 };
            let hours = hours.iter().map(|b| tone(b)).collect();
            let what = What::Week { area: [x0, 0.0, f.width - x0, h], hours };
            to.show(frame(f), what)
        });
        board
    }};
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
    fn a_flow_keeps_its_width_and_fills_the_height() {
        let s = |from, to, value| Stream { from, to, value };
        let f = flow(&[s(0, 0, 3.0), s(0, 1, 1.0), s(1, 0, 1.0)], [2, 2], 100.0, 60.0, 10.0);
        assert_eq!(f.left, [[0.0, 40.0], [50.0, 10.0]]);
        assert_eq!(f.right, [[0.0, 40.0], [50.0, 10.0]]);
        // the stream of the second end lands under the one from the first
        assert!(f.paths[2].contains("100.0 30.0L100.0 40.0"));
        assert_eq!(flow(&[], [0, 0], 1.0, 1.0, 0.0).paths.len(), 0);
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
