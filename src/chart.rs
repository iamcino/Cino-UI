//! Charts for Slint: connects `ui/chart.slint` to the shapes of
//! [`draw::chart`](crate::draw::chart) and to the material they are made of.

pub use crate::draw::chart::{band_at, bands, box_at, tiles};

/// Connects the charts of a window. Call it once after the window is made and keep
/// what it returns as long as the window. The app's main `.slint` must re-export the
/// global: `export { Charts } from "@cino-ui";`
///
/// `let _charts = cino_ui::bind_charts!(ui, Charts);`
///
/// With the feature `gpu` on the FemtoVG renderer the charts are made of the window's
/// material and answer to touch; this takes the window's rendering notifier.
/// Otherwise they are flat.
#[cfg(feature = "runtime")]
#[macro_export]
macro_rules! bind_charts {
    ($ui:expr, $charts:ident) => {{
        use ::slint::{ComponentHandle as _, Model as _};
        use ::std::rc::Rc;
        use $crate::live::{Board, Frame, Tell, Tile as LiveTile, What};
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
