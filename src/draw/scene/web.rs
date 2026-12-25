//! Writes the scenes for the web kit. Not part of the library: `tools/web_scenes.py` runs it.

use super::cpu::{Cpu, Pictures};
use super::mark::Mark;
use super::story::Pose;
use super::{Canvas, Look, HEIGHT, WIDTH};

/// Every scene at rest, without its ground and without a mark, as raw premultiplied
/// RGBA into the folder named by `SCENE_WEB`.
#[test]
#[ignore = "writes the pictures of the web kit"]
fn web_scenes() {
    let folder = std::env::var("SCENE_WEB").expect("SCENE_WEB names a folder");
    let mark = Mark { bars: vec![], flow: vec![], hat: None, snow: None, ..Mark::default() };
    // Tết has no ground of its own to leave out: its sky is part of the picture.
    for look in Look::ALL.into_iter().filter(|look| !matches!(look, Look::Tet | Look::Cinder)) {
        for (dark, name) in [(false, "light"), (true, "dark")] {
            let mut pictures = Pictures::paint(look, dark, 2.0, &mark);
            pictures.0[0] = None;
            let mut canvas = Canvas::new(WIDTH, HEIGHT, 2.0);
            Cpu::default().draw(&mut canvas, &Pose::finished(look, dark), &pictures, &mark);
            let file = format!("{folder}/{}-{name}.rgba", format!("{look:?}").to_lowercase());
            let bytes: Vec<u8> = canvas.pixels.iter().flatten().copied().collect();
            std::fs::write(file, bytes).unwrap();
        }
    }
}
