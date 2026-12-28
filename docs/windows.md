# Cửa sổ Windows

**Tiếng Việt** · [English](windows.en.md)

Trang này dành cho app dùng khung cửa sổ của kit trên Windows 11: thanh tiêu đề riêng, góc bo, Mica, kính và icon khay. App chạy được với cửa sổ thường của hệ thống thì không cần trang này. Cần feature `windows`.

Ví dụ đầy đủ, chạy được là gallery: `apply_gallery_frame` và `apply_gallery_backdrop` trong [`examples/gallery/src/main.rs`](../examples/gallery/src/main.rs).

## Khung cửa sổ làm được gì

Kit vẽ toàn bộ khung, nhưng Windows vẫn hiểu đâu là thanh tiêu đề, nút và cạnh. Vì vậy kéo cửa sổ, đổi cỡ và Snap Layouts trên nút phóng to vẫn chạy như cửa sổ thường.

## Các bước nối

**1. Chọn backend** trước khi tạo cửa sổ đầu tiên:

```rust
#[cfg(windows)]
cino_ui::windows::select_backend();
```

Với `renderer-femtovg-wgpu`, hàm này mở card đồ hoạ qua Direct3D 12 trước khi có cửa sổ. Không có card, driver không chạy được, hoặc driver Intel cũ vẽ cửa sổ bị ép hẹp thì CPU vẽ, nên app cần cả `renderer-software`. App tự dùng `slint::BackendSelector` thì đưa kết quả của `windows::graphics()` vào `require_wgpu_30`, nhận `None` thì chọn renderer `software`.

App còn dùng OpenGL (`renderer-femtovg`) thì hàm chọn CPU trên Radeon 740M, 760M, 780M tích hợp, vì cửa sổ OpenGL trống ở đó; `BackendSelector` riêng thì hỏi `windows::safe_renderer()`.

**App nằm ở khay** có thể trả card lại khi không mở cửa sổ nào. `select_backend()` giữ card, nên cửa sổ sau mở ra ngay, nhưng driver luôn chiếm khoảng 90 MB bộ nhớ. `windows::graphics_when_shown()` thì chỉ mở card cùng cửa sổ:

```rust
// Trước mọi cửa sổ, và trước khi có thread khác.
unsafe { std::env::set_var("SLINT_DESTROY_WINDOW_ON_HIDE", "1") };
slint::BackendSelector::new()
    .backend_name("winit".into())
    .require_wgpu_30(cino_ui::windows::graphics_when_shown())
    .select()?;

// Sau khi ẩn cửa sổ:
cino_ui::material::forget();
```

Hỏi `windows::safe_renderer()` trước. Hàm trả về tên renderer nghĩa là card của máy vẽ sai: dùng `.renderer_name(name.into())` thay cho `require_wgpu_30`.

Tạo component của cửa sổ (`MyWindow::new()`) khi nó được mở lần đầu, đừng tạo lúc app khởi động: event loop vừa chạy là Slint tạo cửa sổ thật cho mọi component đang có, kể cả cửa sổ ẩn, và việc đó mở card.

| Bộ nhớ riêng, Radeon RX 7600 XT / 780M | Ở khay, chưa tạo cửa sổ nào | Mở cửa sổ | Đóng lại |
|---|---|---|---|
| Giữ card | 103 / 105 MB | 237 / 303 MB | 237 / 303 MB |
| Trả card | 13 / 13 MB | 229 / 285 MB | 31 tới 160 / 215 tới 251 MB |
| CPU | 13 / 13 MB | 45 / 49 MB | 26 / 27 MB |

Vậy phần lợi chắc chắn là tới khi mở cửa sổ đầu tiên; sau đó trả lại bao nhiêu là tuỳ driver (đo 2,5 giây sau khi đóng). App cần nhẹ cả ngày thì vẽ bằng CPU. Mỗi lần mở lại cửa sổ mất 0,5 tới 0,9 giây thay vì 30 ms. Ở cách này CPU không tự vẽ thay: nếu lúc hiện cửa sổ hoặc chạy event loop báo lỗi, hãy mở lại app với `SLINT_BACKEND=winit-software`. App có khung riêng cần `bind_frame` từ 0.20.0, bản này gắn khung cho mỗi cửa sổ mới.

**2. Trong `.slint`,** cho cửa sổ một thuộc tính `frame` và truyền nó cho cả `WindowShell`, `AppLayout` (hoặc `TitleBar`) và `ResizeFrame`:

```slint
import { WindowFrame, WindowShell, AppLayout, ResizeFrame } from "@cino-ui";
export { WindowFrame } from "@cino-ui";
```

Thêm `in property <WindowFrame> frame;` và `no-frame: true;` vào `Window`. Nối các callback thu nhỏ, phóng to và đóng của thanh tiêu đề, vì bàn phím và các hệ khác dùng chúng.

**3. Sau `show()`,** gắn khung và giữ timer trả về cho tới khi cửa sổ đóng:

```rust
#[cfg(windows)]
fn bind_window(ui: &AppWindow) -> slint::Timer {
    use cino_ui::windows::{bind_frame, CornerMode, FrameConfig};
    let config = FrameConfig {
        radius: ui.global::<Theme>().get_r_window() as i32,
        corners: CornerMode::Auto,
        ..Default::default()
    };
    bind_frame(ui, config, |ui, config, state| {
        ui.set_frame(WindowFrame {
            native: state.native,
            active: state.active,
            maximized: state.maximized,
            resizable: config.resizable,
            minimize: config.minimize,
            maximize: config.maximize,
            radius: config.radius as f32,
            caption_height: config.caption_height as f32,
            button_width: config.button_width as f32,
            button_height: config.button_height as f32,
            hover_hit: state.hover_hit,
            pressed_hit: state.pressed_hit,
            smooth: state.smooth,
        });
    })
}
```

Mỗi cửa sổ chỉ gắn một lần. Muốn đổi cấu hình thì bỏ timer cũ rồi gắn lại.

## Quy tắc của thanh tiêu đề

- Hàng tiêu đề chỉ có tên app hoặc tên trang, icon app 16px và các nút cửa sổ. Menu, ô tìm và nút lệnh nằm bên dưới, trong `PageHeader`.
- Nếu buộc phải đặt thứ bấm được trong hàng này, khai báo từng nút trong `FrameConfig.clickable` theo pixel logic: trái, trên, phải, dưới. Trái âm, hoặc phải từ 0 trở xuống, là tính từ mép phải cửa sổ, nên vẫn đúng khi đổi cỡ: `[-190, 10, -150, 42]`. Không khai báo thì bấm vào đó là kéo cửa sổ. `exclusions` cũ không còn tác dụng.
- Thanh bên được tô màu lên tới mép trên bằng `AppLayout.sidebar-width`, nhưng phần nằm trong hàng tiêu đề chỉ để kéo.
- Bán kính trong `FrameConfig` và trong `Theme` phải giống nhau, như ví dụ trên.

## Góc cửa sổ

| `CornerMode` | Kết quả |
|---|---|
| `Classic` (mặc định) | Kit tự cắt góc. Tròn trên mọi máy, nhưng mép hơi răng cưa và không có bóng |
| `Smooth` | Windows bo góc: mép mịn, có bóng. Vuông trên Windows 10 và máy ảo |
| `Auto` (nên dùng) | `Smooth` khi máy có Windows 11 và card đồ họa thật, ngược lại `Classic` |

Kính và Mica cần `Smooth` hoặc `Auto`.

## Nền cửa sổ

| `BackdropMode` | Dùng cho |
|---|---|
| `None` (mặc định) | Cinder, nền đặc |
| `ClearGlass` | Chất liệu Kính, xem [Kính](glass.md) |
| `CrystalAcrylic` | Như trên, có lớp phủ màu nhẹ |
| `Mica`, `Acrylic`, `Tabbed` | Vật liệu có sẵn của Windows 11 |

`ClearGlass` và `CrystalAcrylic` dùng một hàm Windows không công bố, nên có thể đổi sau một bản cập nhật Windows. Hãy thử lại trên nền sáng và tối.

### Nền mờ và Mica

Ở Cinder, tùy chọn "Nền mờ" cho màu hình nền hiện qua Mica. Kit chỉ làm nền trong suốt khi app báo Mica đã áp xong, để cửa sổ không bao giờ trống nền. Hàm sau lo cả Mica lẫn [kính](glass.md):

```rust
#[cfg(windows)]
fn apply_backdrop(ui: &AppWindow) {
    use cino_ui::windows::{set_window_backdrop, should_reduce_transparency, BackdropMode};
    let theme = ui.global::<Theme>();
    let reduce = should_reduce_transparency();
    let material = ui.global::<Material>();
    let glass = material.get_glass() && !reduce;
    let want_mica = !material.get_drawn() && theme.get_frosted() && !reduce
        && ui.get_frame().native && ui.get_frame().smooth;
    let mode = if glass {
        BackdropMode::ClearGlass
    } else if want_mica {
        BackdropMode::Mica
    } else {
        BackdropMode::None
    };
    let applied = set_window_backdrop(ui.window(), mode, theme.get_dark()).is_ok();
    theme.set_mica_active(want_mica && applied);
    material.set_see_through(glass && applied);
}
```

Gọi nó khi người dùng đổi chủ đề, nền mờ hoặc chế độ màu, và khi hệ thống đổi (`on_os_changed`). Hiện hàng này trong cài đặt bằng `AppearanceGroup { show-frosted: true; mica-available: root.frame.native && root.frame.smooth; }`.

## Icon khay

`cino_ui::tray` tô icon khay theo màu nhấn và theo thanh tác vụ sáng hay tối. Thanh tác vụ có thể sáng trong khi app tối, nên đọc nó riêng:

```rust
use cino_ui::tray::{Taskbar, TrayArt};

let art = TrayArt::parse(TRAY_BIN).expect("tray.bin");
let frame = art.pick(cino_ui::windows::tray_icon_size());  // cỡ hợp với DPI
let bar = Taskbar::from_light(cino_ui::windows::taskbar_prefers_light());
let rgba = frame.render_on(&look, bar);
```

- `tray.bin` tạo từ SVG của app bằng `tools/make_icons.py`.
- Chấm báo bản cập nhật kiểu Windows 11: `render_badged` với `Badge::Dot { fill: DOT_BLUE }`.
- Vẽ lại khi `on_os_changed` chạy hoặc khi người dùng đổi màu nhấn. Kit không theo dõi riêng thanh tác vụ, nên app cần vẽ lại khi nhận `WM_SETTINGCHANGE` nếu muốn theo sát nó.
- App đổi theo chất liệu thì vẽ icon từ `Mark` của [bộ cài](setup.md#logo-của-bạn), không cần `tray.bin`:

```rust
use cino_ui::scene::{mark::icon, Look};

let side = cino_ui::windows::tray_icon_size();
let dark_bar = !cino_ui::windows::taskbar_prefers_light();
// `lit` là app đang bật; tắt thì là chất liệu khi chưa có màu.
let mut rgba = icon(&mark, Look::from_index(kind), dark_bar, lit, side);
cino_ui::tray::paint_update_dot(&mut rgba, side, cino_ui::tray::DOT_BLUE);  // khi có bản mới
```

  Dưới 48px hình là các thanh phẳng với màu của chất liệu, đủ tương phản trên thanh tác vụ sáng và tối. Từ 48px là logo bằng đúng chất liệu, hoặc hình riêng trong `Mark.paint`.
- `cino_ui::windows::set_menu_theme(dark)` đổi menu khay sang tối hoặc sáng.

## Khi có lỗi

Không hàm nào ở đây làm app dừng. Nếu gắn khung thất bại, kit ghi log, `frame.native` vẫn là `false`, và thanh tiêu đề dùng cách kéo của Slint.
