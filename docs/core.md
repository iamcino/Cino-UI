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

## Có gì trong lõi

| Module | Cho gì |
|---|---|
| `material` | Phím, thẻ, rãnh, nền, đường ngăn của bảy chất liệu |
| `scene` | Cảnh cài đặt; `director` chuyển trạng thái thành chuyển động, `mark` vẽ logo và icon khay |
| `chart` | Hình của dải, ô và phép tìm ô dưới con trỏ |
| `live` | Biểu đồ bằng chất liệu và giọt kính, vẽ trên card (`live::gpu::Painter`) |
| `sound` | Âm thanh dạng số hoặc WAV |
| `season` | Hôm nay là mùa nào |

## Lớp vỏ phải tự làm

Cửa sổ, bố cục, chữ, ô nhập, bàn phím, trình đọc màn hình, nhịp khung hình và chuyển động của phím. Với Slint, các phần đó nằm trong `ui/`, `src/material.rs`, `src/live/` và `src/scene/stage.rs`, đọc các file này là cách nhanh nhất để viết một lớp vỏ khác.
