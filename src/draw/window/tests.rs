use super::*;

fn read(card: &Card, t: &Texture) -> Vec<[u8; 4]> {
    let row = (t.width() * 4).next_multiple_of(256);
    let size = u64::from(row * t.height());
    let to = card.device.create_buffer(&BufferDescriptor { label: None, size, usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ, mapped_at_creation: false });
    let mut encoder = card.device.create_command_encoder(&Default::default());
    let layout = TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: None };
    encoder.copy_texture_to_buffer(t.as_image_copy(), TexelCopyBufferInfo { buffer: &to, layout }, t.size());
    card.queue.submit([encoder.finish()]);
    to.slice(..).map_async(MapMode::Read, |r| r.unwrap());
    card.device.poll(PollType::wait_indefinitely()).unwrap();
    let all = to.slice(..).get_mapped_range().unwrap().to_vec();
    all.chunks(row as usize).flat_map(|r| r[..t.width() as usize * 4].as_chunks().0.to_vec()).collect()
}

fn painter(kind: Kind) -> Option<(Card, Painter)> {
    let card = crate::draw::gpu::tests::card()?;
    let mut painter = Painter::on(card.clone());
    while painter.ready(kind).is_none() {
        std::thread::sleep(std::time::Duration::from_millis(3));
    }
    assert_eq!(painter.ready(kind), Some(true), "{kind:?}");
    Some((card, painter))
}

fn part(kind: Kind, dark: bool, part: Part, [width, height]: [f32; 2], radius: f32) -> Surface {
    Surface { kind, part, width, height, radius, dark, accent: [0, 90, 200], on: 0., press: 0., glow: 0., touch: (width / 2., height / 2.), seed: 1 }
}

fn put(at: [f32; 2], q: Surface) -> Item<'static> {
    Item { at, alpha: 1., what: What::Surface(q) }
}

/// A page as an app has it: cards, wells, keys at rest, on, half way and pushed in.
fn page(kind: Kind, dark: bool) -> Vec<Item<'static>> {
    let p = |a, size, r| part(kind, dark, a, size, r);
    let mut items = vec![
        put([20., 24.], p(Part::Card, [300., 120.], 16.)),
        put([20., 160.], p(Part::Card, [300., 90.], 16.)),
        put([36., 40.], p(Part::Well, [268., 48.], 12.)),
        put([36., 180.], p(Part::Frame, [80., 40.], 10.)),
    ];
    let key = |x: f32, on: f32, press: f32, glow: f32, seed| {
        put([x, 98.], Surface { on, press, glow, seed, touch: (20., 14.), ..p(Part::Key, [60., 34.], 10.) })
    };
    items.extend([key(36., 0., 0., 0., 2), key(104., 1., 0., 0., 3), key(172., 0.4, 0.5, 0.6, 4), key(240., 0., 1., 0., 5)]);
    items.push(put([140., 176.], Surface { on: 1., ..p(Part::Key, [150., 56.], 14.) }));
    items
}

/// The same window put together from the pictures of the CPU, one over the other.
fn by_hand(window: &Window) -> Vec<[f32; 3]> {
    let s = window.scale;
    let g: Pixels = ground(window.kind, window.width, window.height, window.dark, s);
    let mut all: Vec<[f32; 3]> = g.data.iter().map(|p| [0, 1, 2].map(|i| f32::from(p[i]))).collect();
    for item in window.items {
        let What::Surface(q) = item.what else { continue };
        let p: Pixels = surface(&q, s);
        let at = item.at.map(|v| ((v - PAD) * s).round() as i32);
        for (j, row) in p.data.chunks(p.width as usize).enumerate() {
            for (i, c) in row.iter().enumerate() {
                let (x, y) = (at[0] + i as i32, at[1] + j as i32);
                if x < 0 || y < 0 || x >= g.width as i32 || y >= g.height as i32 {
                    continue;
                }
                let to = &mut all[(y as u32 * g.width + x as u32) as usize];
                let a = f32::from(c[3]) / 255.;
                *to = [0, 1, 2].map(|i| to[i] + (f32::from(c[i]) - to[i]) * a);
            }
        }
    }
    all
}

/// How far two pictures are apart: the mean, and the share of pixels that are off by more
/// than four steps of 255.
fn apart(a: &[[u8; 4]], b: &[[f32; 3]]) -> [f32; 2] {
    let far = |(a, b): (&[u8; 4], &[f32; 3])| (0..3).map(|i| (f32::from(a[i]) - b[i]).abs()).fold(0., f32::max);
    let n = a.len() as f32;
    assert_eq!(a.len(), b.len());
    [a.iter().zip(b).map(far).sum::<f32>() / n, a.iter().zip(b).filter(|p| far((p.0, p.1)) > 4.).count() as f32 / n]
}

#[test]
fn the_card_draws_what_the_cpu_draws() {
    for kind in [Kind::Paper, Kind::Glass, Kind::Porcelain, Kind::Ink] {
        let Some((card, mut painter)) = painter(kind) else { return };
        for (dark, scale) in [(false, 1.), (true, 1.), (false, 1.5), (true, 2.)] {
            let items = page(kind, dark);
            let window = Window { kind, dark, width: 340., height: 270., scale, ground: Ground::Solid, items: &items };
            let shown = read(&card, &painter.draw(&window).unwrap());
            assert!(shown.iter().all(|p| p[3] >= 254), "{kind:?} is solid");
            let [mean, off] = apart(&shown, &by_hand(&window));
            // The ground here is nearly even, so what glass bends looks the same as before.
            assert!(mean < 0.8 && off < 0.002, "{kind:?} dark {dark} scale {scale}: {mean} {off}");
        }
    }
}

/// Upright stripes, two pixels each, as a picture of the app.
fn stripes(card: &Card, [width, height]: [u32; 2]) -> Texture {
    let data: Vec<u8> = (0..width * height).flat_map(|i| if i % width / 2 % 2 == 0 { [255; 4] } else { [0, 0, 0, 255] }).collect();
    let texture = card.picture([width, height]).unwrap();
    card.fill(&texture, &data, [width, height]);
    texture
}

#[test]
fn glass_bends_what_was_drawn_before_it_and_only_under_its_shoulder() {
    let Some((card, mut painter)) = painter(Kind::Glass) else { return };
    let texture = stripes(&card, [200, 120]);
    let below = Item { at: [0.; 2], alpha: 1., what: What::Picture { texture: &texture, size: [200., 120.] } };
    let key = put([40., 30.], part(Kind::Glass, false, Part::Key, [120., 60.], 12.));
    let mut draw = |items: &[Item]| {
        let window = Window { kind: Kind::Glass, dark: false, width: 200., height: 120., scale: 1., ground: Ground::Solid, items };
        read(&card, &painter.draw(&window).unwrap())
    };
    let (alone, under, over) = (draw(&[below]), draw(&[below, key]), draw(&[key, below]));
    let at = |p: &[[u8; 4]], x: usize| p[60 * 200 + x];
    assert_eq!(alone, over, "what comes later covers it");
    // Bright and dark stay two by two in the flat middle and lose their places near the edge.
    let bright = |x: usize| at(&under, x)[1] > 160;
    assert!((60..140).all(|x| bright(x) == (x / 2 % 2 == 0)));
    assert!((41..49).any(|x| bright(x) != (x / 2 % 2 == 0)), "nothing is bent");
    // At the edge the colours part.
    assert!((41..49).any(|x| at(&under, x)[0].abs_diff(at(&under, x)[2]) > 40));
}

#[test]
fn a_clear_window_stays_clear_under_the_glass() {
    let Some((card, mut painter)) = painter(Kind::Glass) else { return };
    for dark in [false, true] {
        let items = [put([20., 20.], part(Kind::Glass, dark, Part::Card, [160., 80.], 14.))];
        let mut cover = |clear: f32| {
            let window = Window { kind: Kind::Glass, dark, width: 200., height: 120., scale: 1., ground: Ground::Clear(clear), items: &items };
            let all = read(&card, &painter.draw(&window).unwrap());
            // On the ground, on the flat middle of the card, and on the shoulder at its left.
            [(8, 100), (100, 60), (25, 60)].map(|(x, y): (usize, usize)| i32::from(all[y * 200 + x][3]))
        };
        let [ground, middle, edge] = cover(0.5);
        assert!((140..200).contains(&ground), "{ground}");
        assert!(middle > ground && middle < 235, "{middle}");
        assert!((edge - middle).abs() < 24, "the shoulder is {edge}, the middle {middle}");
        assert_eq!(cover(0.)[0], 255);
        assert!(cover(1.)[0] < ground);
    }
}

#[test]
fn a_window_without_a_ground_is_empty_beside_its_items() {
    // Each from a new painter: nothing may count on a ground that was drawn before.
    for kind in [Kind::Glass, Kind::Paper, Kind::Porcelain, Kind::Ink] {
        let Some((card, mut painter)) = painter(kind) else { return };
        // Lit, for a key at rest is hollow in ink.
        let items = [put([60., 40.], Surface { on: 1., ..part(kind, true, Part::Key, [60., 40.], 12.) })];
        let window = Window { kind, dark: true, width: 200., height: 120., scale: 1., ground: Ground::None, items: &items };
        for _ in 0..2 {
            let all = read(&card, &painter.draw(&window).unwrap());
            assert_eq!(all[0], [0; 4]);
            assert!(all[60 * 200 + 90][3] > 20, "{kind:?}");
            painter.forget();
        }
    }
}

#[test]
fn pictures_from_the_cpu_are_kept_but_not_the_steps_of_a_press() {
    let Some((_, mut painter)) = painter(Kind::Porcelain) else { return };
    for step in 0..=10 {
        let key = Surface { on: step as f32 / 10., ..part(Kind::Porcelain, false, Part::Key, [80., 36.], 10.) };
        let items = [put([20., 20.], part(Kind::Porcelain, false, Part::Card, [160., 80.], 14.)), put([40., 40.], key), Item { at: [30., 90.], alpha: 1., what: What::Rule { width: 100., seed: 1 } }];
        let window = Window { kind: Kind::Porcelain, dark: false, width: 200., height: 120., scale: 1., ground: Ground::Solid, items: &items };
        painter.draw(&window).unwrap();
        assert!(painter.kept.len() <= 5, "{}", painter.kept.len());
    }
    // The ground, the card, the line and the key off and on.
    assert_eq!(painter.kept.len(), 5);
    painter.forget();
    assert!(painter.kept.is_empty());
}

/// `cargo test --release --no-default-features --features draw-gpu --lib window_time -- --ignored --nocapture`
#[test]
#[ignore = "measures, checks nothing"]
fn window_time() {
    for kind in [Kind::Glass, Kind::Paper, Kind::Porcelain, Kind::Ink] {
        let Some((card, mut painter)) = painter(kind) else { return };
        let mut times: [Vec<f32>; 2] = Default::default();
        for i in 0..60 {
            let mut items = page(kind, false);
            if let What::Surface(q) = &mut items[6].what {
                q.on = (i % 20) as f32 / 20.;
            }
            let window = Window { kind, dark: false, width: 440., height: 528., scale: 1.5, ground: Ground::Solid, items: &items };
            let start = std::time::Instant::now();
            painter.draw(&window).unwrap();
            times[0].push(start.elapsed().as_secs_f32() * 1000.);
            card.device.poll(PollType::wait_indefinitely()).unwrap();
            times[1].push(start.elapsed().as_secs_f32() * 1000.);
        }
        let [told, done] = times.map(|mut t| {
            t.sort_by(f32::total_cmp);
            t[30]
        });
        println!("{kind:?}: {told:.2} ms to tell the card, {done:.2} ms until it is drawn");
    }
}
