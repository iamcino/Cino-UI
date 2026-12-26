//! Writes the pieces of the materials for web pages. Not part of the library:
//! `tools/web_materials.py draw` runs it.

use crate::draw::Pixels;
use crate::draw::material::{surface, Kind, Part, Surface};

/// Pixels of the picture for one CSS pixel.
const SCALE: f32 = 2.;

/// One line of the order the tool writes:
/// `name kind dark part width height radius on accent`.
fn piece(folder: &str, line: &str) {
    let f: Vec<&str> = line.split(' ').collect();
    let number = |i: usize| f[i].parse::<f32>().unwrap();
    let accent = u32::from_str_radix(f[8], 16).unwrap();
    let (width, height) = (number(4), number(5));
    let mut picture = surface::<Pixels>(
        &Surface {
            kind: Kind::from_index(number(1) as i32),
            part: match f[3] {
                "card" => Part::Card,
                "well" => Part::Well,
                _ => Part::Key,
            },
            width,
            height,
            radius: number(6),
            dark: f[2] == "1",
            accent: [(accent >> 16) as u8, (accent >> 8) as u8, accent as u8],
            on: number(7),
            press: 0.,
            glow: 0.,
            touch: (width / 2., height / 2.),
            seed: 5,
        },
        SCALE,
    );
    let out = format!("{folder}/{}.{}x{}.rgba", f[0], picture.width, picture.height);
    if Kind::from_index(number(1) as i32) == Kind::Ink && f[3] == "well" {
        picture.data.fill([0; 4]); // web.css of the theme draws the line of a field
    }
    std::fs::write(out, picture.data.as_flattened()).unwrap();
}

#[test]
#[ignore = "writes the pieces of the materials for web pages"]
fn web_parts() {
    let folder = std::env::var("WEB_PARTS").expect("WEB_PARTS names a folder with order.txt");
    let order = std::fs::read_to_string(format!("{folder}/order.txt")).unwrap();
    std::thread::scope(|s| {
        for line in order.lines() {
            let folder = &folder;
            s.spawn(move || piece(folder, line));
        }
    });
}
