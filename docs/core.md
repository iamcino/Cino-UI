# Lõi vẽ

**Tiếng Việt** · [English](core.en.md)

Mọi thứ làm nên vẻ ngoài của kit nằm trong `cino_ui::draw`: chất liệu, cảnh, biểu đồ, giọt kính, âm thanh. Phần này nhận con số và trả ra hình, không biết toolkit nào đang hiển thị hình đó. Các component và macro `bind_*!` là lớp dành cho Slint nằm trên nó.

App dùng Slint không cần trang này. Trang này dành cho người muốn đưa chất liệu sang một toolkit khác. API của lõi còn có thể đổi giữa các bản 0.x.

## Dùng không cần Slint

```toml
cino-ui = { version = "0.20", default-features = false, features = ["draw-gpu"] }
```

`draw` chỉ vẽ bằng CPU và không kéo theo crate nào. `draw-gpu` thêm wgpu.

## Vẽ một bề mặt bằng CPU

```rust
use cino_ui::draw::{material::{surface, Kind, Part, Surface, PAD}, Pixels};

let key = Surface {
    kind: Kind::Glass, part: Part::Key,
    width: 90.0, height: 36.0, radius: 12.0,
    dark: false, accent: [0, 90, 200],
    on: 0.0, press: 0.0, glow: 0.0, touch: (45.0, 18.0),
    seed: 1,
};
let picture: Pixels = surface(&key, 1.5);
// picture.width, picture.height, picture.data
```

- `on`, `press`, `glow` đi từ 0 đến 1 và `touch` là chỗ ngón tay chạm. Lớp vỏ cho các số này chạy theo thời gian, lõi vẽ từng bước.
- Hình rộng hơn bề mặt `PAD` ở mỗi phía để có chỗ cho bóng.
- Màu của `Pixels` chưa nhân với độ phủ (straight alpha), từng hàng RGBA từ trên xuống.
- Toolkit có kiểu ảnh riêng thì cho nó làm `Sheet`, lõi sẽ ghi thẳng vào đó, không phải chép lại.
- Hình của bề mặt đứng yên nên giữ lại để dùng tiếp. Lõi không giữ hộ.

## Vẽ trên card đồ hoạ

```rust
use cino_ui::draw::{gpu::Card, scene::{cpu::Pictures, gpu::Gpu, mark::Mark, story::Pose, Look}};

let mark = Mark::default();
let pictures = Pictures::paint(Look::Paper, false, 1.0, &mark);
let mut gpu = Gpu::on(Card { device, queue });
if gpu.ready() == Some(true) {
    let pose = Pose::finished(Look::Paper, false);
    let texture = gpu.draw([760, 500], &pose, &pictures, &mark, None);
}
```

- `device` và `queue` là của wgpu 30, do lớp vỏ mở, và phải là card mà cửa sổ đang dùng.
- `ready()` trả `None` khi shader còn đang build. Trong lúc đó `scene::cpu::Cpu` vẽ được cùng cảnh.
- Texture trả về là RGBA8, màu đã nhân với độ phủ (premultiplied).

## Vẽ cả cửa sổ trong một hình

`window::Painter` vẽ nền, thẻ, phím, đường ngăn và hình khác vào một texture. Lớp vỏ đặt texture đó dưới chữ. Đây là cách nên dùng cho một lớp vỏ mới.

```rust
use cino_ui::draw::{gpu::Card, material::{Kind, Part, Surface}};
use cino_ui::draw::window::{Ground, Item, Painter, What, Window};

let mut painter = Painter::on(Card { device, queue });
let card = Surface {
    kind: Kind::Glass, part: Part::Card,
    width: 400.0, height: 130.0, radius: 18.0,
    dark: false, accent: [0, 90, 200],
    on: 0.0, press: 0.0, glow: 0.0, touch: (0.0, 0.0),
    seed: 1,
};
let key = Surface { part: Part::Key, width: 116.0, height: 88.0, radius: 14.0, seed: 2, ..card };
let items = [
    Item { at: [20.0, 60.0], alpha: 1.0, what: What::Surface(card) },
    Item { at: [36.0, 80.0], alpha: 1.0, what: What::Surface(key) },
];
if painter.ready(Kind::Glass) == Some(true) {
    let texture = painter.draw(&Window {
        kind: Kind::Glass, dark: false,
        width: 440.0, height: 528.0, scale: 1.5,
        ground: Ground::Clear(0.5), items: &items,
    });
}
```

- Thứ tự trong `items` là từ dưới lên trên. Mỗi miếng kính bẻ cong những gì đã vẽ trước nó: thẻ bẻ cong cảnh ở chân cửa sổ, phím bẻ cong thẻ.
- Kính và Giấy được tính ngay trên card. Các chất liệu khác vẽ bằng CPU rồi được painter giữ lại; cách gọi giống nhau cho cả bảy.
- `What::Picture` nhận texture của `scene::gpu`, `live::gpu` hoặc của app, màu đã nhân với độ phủ. `Part::Scene` cho cảnh ở chân cửa sổ.
- `Ground::Clear` để desktop hiện qua Kính, và cần cửa sổ trong suốt. Desktop hiện thẳng, không bị bẻ cong, vì Windows không đưa hình của nó cho app.
- Chỉ gọi `draw` khi có gì đó đổi. Texture trả về là cùng một cái cho tới khi đổi cỡ.
- Gọi `ready` trước lúc đổi chất liệu để shader kịp build. Không có card thì vẽ từng bề mặt bằng `material::surface`.
- Ô nhập là `Part::Well`. Ở Mực nó là một nét bút ở chân ô, không có khung; đưa `on` từ 0 tới 1 khi ô nhận focus thì nét bút đậm chạy từ trái sang.

## Có gì trong lõi

| Module | Cho gì |
|---|---|
| `material` | Phím, thẻ, rãnh, nền, đường ngăn của bảy chất liệu |
| `scene` | Cảnh cài đặt; `director` chuyển trạng thái thành chuyển động, `mark` vẽ logo và icon khay |
| `window` | Cả cửa sổ trong một texture, kính bẻ cong thứ nằm sau |
| `chart` | Hình của dải, ô và phép tìm ô dưới con trỏ |
| `live` | Biểu đồ bằng chất liệu và giọt kính, vẽ trên card (`live::gpu::Painter`) |
| `sound` | Âm thanh dạng số hoặc WAV |
| `season` | Hôm nay là mùa nào |

## Lớp vỏ phải tự làm

Cửa sổ, bố cục, chữ, ô nhập, bàn phím, trình đọc màn hình, nhịp khung hình và chuyển động của phím. Với Slint, các phần đó nằm trong `ui/`, `src/material.rs`, `src/live/` và `src/scene/stage.rs`, đọc các file này là cách nhanh nhất để viết một lớp vỏ khác.
