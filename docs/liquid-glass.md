# Liquid Glass

**Tiếng Việt** · [English](liquid-glass.en.md)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="images/glass-dark-vi.webp">
  <img src="images/glass-light-vi.webp" alt="Một app ở Liquid Glass">
</picture>

Hướng dẫn kích hoạt và sử dụng chủ đề **Liquid Glass** (`Theme.family == 1`) trong `cino-ui`.

`Cinder` vẫn giữ nguyên chỉ số `0` (mặc định), không làm thay đổi giao diện của các ứng dụng hiện có.

## 1. Cấu hình `Cargo.toml` (FemtoVG vs Skia)

Trên Windows 11, hiệu ứng mờ nền desktop phía sau cửa sổ (`BackdropMode::ClearGlass`) do chính **Windows DWM** dựng nên chạy được trên **cả `renderer-femtovg` lẫn `renderer-skia`**:

| Renderer | Kích thước file `.exe` | Mờ nền desktop (DWM `ClearGlass`) | Mờ lớp nội bộ trong app (`backdrop-blur`) | Phù hợp |
|---|---|---|---|---|
| `renderer-femtovg` | Nhẹ (mặc định của Yeager / UDM) | Có, cửa sổ xuyên thấu & mờ mượt | Không (Slint bỏ qua `backdrop-blur`, thẻ vẫn có tint kính, viền Fresnel 135°, sheen & sàn đọc chữ) | App ưu tiên binary gọn nhẹ |
| `renderer-skia` | Nặng hơn đáng kể | Có | Có, `GroupBox` và `Dialog` mờ thêm cả phần tử Slint phía sau | Gallery hoặc app cần blur nội bộ đầy đủ |

Nếu ứng dụng của bạn đã dùng `renderer-femtovg` (như Yeager, UDM), bạn **không bắt buộc** phải bật `renderer-skia`. Nếu muốn bật đầy đủ `backdrop-blur` nội bộ, thêm `renderer-skia` và chạy với `SLINT_BACKEND=winit-skia`:

```toml
[dependencies]
slint = { version = "1.19.1", default-features = false, features = [
    "std",
    "backend-default",
    "renderer-femtovg",
    "renderer-skia",
    "renderer-software",
    "accessibility",
    "compat-1-2",
] }
cino-ui = { version = "0.16.1", features = ["windows", "renderer-femtovg", "renderer-skia"] }
```

> Module quang học CPU `cino_ui::glass` (dùng cho cảnh showcase thấu kính) nằm sau feature opt-in `glass-optics` nên không làm phình binary của ứng dụng nếu không bật.

Khi chạy bản có Skia:

```powershell
$env:SLINT_BACKEND = "winit-skia"
cargo run -p cino-ui-gallery
```

## 2. Kích hoạt trong Slint (`Theme` & `AppearanceGroup`)

`Theme` cung cấp 2 chủ đề trong `Theme.families`: `["Cinder", "Liquid Glass"]`:

- `Theme.family`: `0` = `Cinder`, `1` = `Liquid Glass`.
- `Theme.glass`: thuộc tính dẫn xuất (`family == 1`), tự động kích hoạt bề mặt kính, viền phản xạ Fresnel 135° (`Theme.glass-border`), viền bóng tiếp xúc cho nền sáng (`Theme.glass-ambient-ring`), bo góc kính, thanh bên trong suốt kèm vạch `Theme.sidebar-edge` ở mép phải và hiệu ứng **núm thấu kính trong suốt khi nhấn/kéo** trên `Switch` và `Slider`.
- `Theme.glass-style`: 3 preset vật liệu chuẩn Apple (`Theme.glass-styles`, tên qua `Lang`: "Thường", "Trong", "Pha lê" / "Regular", "Clear", "Crystal"):
  - `0` (`Regular`): blur dày hơn (`8px` / `14px`), độ đục mặc định `0.45`, dễ đọc chữ trên nền phức tạp.
  - `1` (`Clear`): blur vừa (`5px` / `10px`), độ đục mặc định `0.20`, cân bằng trong trẻo trên desktop/ảnh.
  - `2` (`Crystal`): blur rất nhẹ (`2px` / `6px`), độ đục mặc định `0.05`, viền sáng sắc nét kiểu pha lê.
- `Theme.glass-opacity`: hệ số độ đục kính (`0.0` = kính trong tối đa, `1.0` = lớp sương mờ dày), có thể tinh chỉnh thủ công sau khi chọn preset. Giá trị khởi đầu là `0.45` (bằng preset Regular); khi người dùng chọn một kiểu trong AppearanceGroup, giá trị được đặt về mức của preset đó (0.45 cho Regular, 0.20 cho Clear, 0.05 cho Crystal), đọc được qua token `Theme.glass-style-opacity`.
- `Theme.glass-icon-style`: cách vẽ icon trên kính (`Theme.glass-icon-styles`, tên qua `Lang`: "Nét", "Trong", "Màu" / "Line", "Clear", "Color"). `0` icon nét không ô nền, `1` (mặc định) icon trên ô kính mờ, `2` glyph màu trên ô kính. Cinder không bị ảnh hưởng.
- `Theme.reduced-transparency`: đặt theo `cino_ui::windows::should_reduce_transparency()`; khi bật, kính bỏ blur và dùng nền đặc đủ tương phản.

`AppearanceGroup` đã tích hợp sẵn **Chủ đề**, **Kiểu kính**, **Kiểu biểu tượng** và thanh trượt **Độ đục kính** (chỉ hiện khi chọn `Liquid Glass`). Khi app cho kit biết chế độ của hệ thống (`bootstrap!` tự làm trên Windows), hàng Chế độ màu có ba lựa chọn Tự động, Sáng, Tối. Không thì ở Liquid Glass, hàng Chế độ tối dùng `ThemeSwitch` (công tắc mặt trời/mặt trăng) thay cho `Switch`:

```slint
import { Theme, AppearanceGroup } from "@cino-ui";
export { Theme } from "@cino-ui";

AppearanceGroup {
    family-changed(i) => { root.set-family(i); }
    glass-style-changed(i) => { root.set-glass-style(i); }
    glass-icon-style-changed(i) => { root.set-glass-icon-style(i); }
    glass-opacity-changed(v) => { root.set-glass-opacity(v); }
    dark-changed(on) => { root.set-dark(on); }
    accent-picked(c) => { root.set-accent(c); }
    language-changed(en) => { root.set-language(en); }
}
```

### Dùng `GlassSurface` cho thẻ tuỳ biến

Khi cần tự dựng một thẻ kính ngoài `GroupBox`, dùng component `GlassSurface`:

```slint
import { GlassSurface } from "@cino-ui";

GlassSurface {
    blur: Theme.glass-blur; /* dùng Theme.glass-blur-heavy cho popup/overlay */
    elevated: true;         /* cho bóng lớn hơn */
    // nội dung bên trong
}
```

`GroupBox`, `StatTile` và `SummaryCard` đều dựng trên `GlassSurface`, nên thẻ lồng trong thẻ vẫn có viền và vòng bóng trên nền kính sáng. `GlassSurface` có `fill` (mặc định `Theme.group`), `radius`, `blur` và `elevated`; ở Cinder nó là thẻ đặc bình thường.

### Bố cục dùng chung với Cinder

Liquid Glass và Cinder dùng cùng một bố cục, để người dùng đổi theme mà không phải tìm lại chỗ:

- **Thanh bên** là ô phẳng đầy chiều cao, tô màu lên tới mép trên cửa sổ (qua `AppLayout.sidebar-width`). Liquid Glass dùng nền kính trong `Theme.sidebar-bg` (phần mờ desktop do DWM dựng) và thêm vạch 1px `Theme.sidebar-edge`; Cinder để vạch này trong suốt. Thanh bên không dùng `backdrop-blur` trong app, nên trông như nhau trên Skia và FemtoVG.
- **Mục chọn** trên thanh bên là hình chữ nhật bo `Theme.r-control` ở cả hai theme. Liquid Glass thêm ánh sáng mặt kính (`glass-pill-sheen`) và viền trong 1px.
- **Icon thanh bên** nằm trong ô 22px cố định nên chữ thẳng hàng dù icon là ô kính 22px hay icon nét 18px.
- Nút, `Segmented` và `Badge` vẫn bo viên ở Liquid Glass: đây là nét nhận diện của kính, không ảnh hưởng vị trí.

### Hiển thị dữ liệu

`MiniBarChart`, `RingProgress` và giọt kính trên `ProgressBar` lấy màu từ token, không có mã màu cứng: `Theme.chart-track` (rãnh cột), `Theme.chart-bar` (cột thường; cột `highlight` dùng màu nhấn), `Theme.bead-highlight` và `Theme.bead-rim` (điểm sáng và viền giọt kính). Đặt `glass-droplet: false` để tắt giọt kính.

`MiniBarChart` được trình đọc màn hình đọc như một danh sách: `title` là tên biểu đồ, mỗi cột đọc nhãn và giá trị. Truyền `value-texts` để đọc số thật thay cho phần trăm:

```slint
MiniBarChart {
    title: Lang.t("Lưu lượng 7 ngày", "Traffic, last 7 days");
    bars: root.week-bars;            // [BarDatum]
    value-texts: root.week-labels;   // ví dụ ["1,2 GB", "800 MB", ...]
}
```

## 3. Cấu hình khung cửa sổ xuyên thấu trên Windows 11 (`src/windows.rs`)

Để cửa sổ xuyên thấu thật ra desktop phía sau mà không bị lớp phủ xám đục của Acrylic mặc định, cấu hình `FrameConfig` với `CornerMode::Auto` (hoặc `Smooth`) và `BackdropMode::ClearGlass`:

```rust
#[cfg(windows)]
fn apply_frame(ui: &MainWindow, start_glass: bool) -> slint::Timer {
    let reduce = cino_ui::windows::should_reduce_transparency();
    ui.global::<Theme>().set_reduced_transparency(reduce);
    let backdrop = if start_glass && !reduce {
        cino_ui::windows::BackdropMode::ClearGlass
    } else {
        cino_ui::windows::BackdropMode::None
    };

    let config = cino_ui::windows::FrameConfig {
        radius: ui.global::<Theme>().get_r_window() as i32,
        corners: cino_ui::windows::CornerMode::Auto,
        backdrop,
        ..Default::default()
    };

    cino_ui::windows::bind_frame(ui, config, |ui, config, state| {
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

### Đổi `Cinder` ↔ `Liquid Glass` lúc chạy (runtime)

Gọi `cino_ui::windows::set_window_backdrop` trong callback `on_set_family`. Hàm này dùng `DwmExtendFrameIntoClientArea` + `SetWindowCompositionAttribute` (không gọi `disable_blur_behind`) nên chuyển qua lại nhiều lần không bị đen nền:

```rust
let w = ui.as_weak();
ui.on_set_family(move |idx| {
    if let Some(ui) = w.upgrade() {
        #[cfg(windows)]
        {
            let dark = ui.global::<Theme>().get_dark();
            let mode = if idx == 1 && !cino_ui::windows::should_reduce_transparency() {
                cino_ui::windows::BackdropMode::ClearGlass
            } else {
                cino_ui::windows::BackdropMode::None
            };
            let _ = cino_ui::windows::set_window_backdrop(ui.window(), mode, dark);
        }
    }
});
```

Các chế độ `BackdropMode` có sẵn:

| Chế độ | Mô tả |
|---|---|
| `BackdropMode::None` | Nền đặc dùng cho `Cinder`. |
| `BackdropMode::ClearGlass` | `ACCENT_ENABLE_BLURBEHIND`, xuyên thấu rõ, không phủ xám đục, kéo cửa sổ mượt (khuyên dùng cho Liquid Glass). |
| `BackdropMode::CrystalAcrylic` | `ACCENT_ENABLE_ACRYLICBLURBEHIND` với tint alpha thấp tuỳ chỉnh. |
| `BackdropMode::Acrylic` / `Mica` / `Tabbed` | Vật liệu DWM chuẩn Windows 11 (`DWMWA_SYSTEMBACKDROP_TYPE`). |

> **Mẹo tối ưu**: Khi dùng `ClearGlass`, không cần gọi lại `set_window_backdrop` lúc đổi Sáng/Tối (chỉ cần `set_menu_theme(on)`) để tránh DWM nháy lại 1 frame. Với `CrystalAcrylic` thì cần gọi lại vì màu phủ theo sáng/tối.

### Hạn chế

- `ClearGlass` dựa trên API Windows không công khai (`SetWindowCompositionAttribute`); ổn định có thể thay đổi khi Windows cập nhật. Kiểm tra trên cả nền sáng và tối.
- Chữ trên kính phụ thuộc hình nền desktop: chữ sáng trên nền sáng sẽ khó đọc; nên có biện pháp dự phòng như `frosted` hoặc `reduced-transparency`. Để tiêu đề trang không chìm hẳn, nền cửa sổ kính giữ độ đục tối thiểu 0.32 ở mọi kiểu kính (thẻ vẫn trong như preset). Với `frosted` bật, tiêu đề đạt 3:1 trên mọi nền.
- Với `renderer-femtovg` (Yeager, UDM), Slint bỏ qua `backdrop-blur`: thẻ và thanh bên vẫn có tint kính, viền và vạch ngăn đủ tương phản (`tools/contrast.py` kiểm tra trên nền đen, tối, xám, sáng và trắng), chỉ thiếu phần mờ nội bộ.
- Cinder vẫn là mặc định (`Theme.family == 0`); Liquid Glass chỉ áp dụng khi người dùng chủ động chọn.

### Tuỳ chọn "Nền mờ" (`Theme.frosted`)

`Theme.frosted` (mặc định `false`) là một tuỳ chọn bật/tắt dùng chung cho cả hai theme. App lưu nó như `dark` hay `family`:

- **Liquid Glass**: kính cửa sổ và thẻ đục hơn ở mọi kiểu kính, để chữ vẫn đọc được trên hình nền sáng hoặc rối. Không cần làm gì thêm ở Rust.
- **Cinder**: nền cửa sổ và thanh bên trong suốt để Mica (màu hình nền desktop) hiện ra, thẻ dùng màu thẻ WinUI trên Mica. Popup và hộp thoại vẫn đặc.

Cinder chỉ trong suốt khi `Theme.mica-active` cũng là `true`. App đặt `mica-active` sau khi `set_window_backdrop(window, BackdropMode::Mica, dark)` trả về `Ok` trên khung mà DWM bo góc (`WindowFrame.smooth`, tức Windows 11 với `CornerMode::Smooth` hoặc `Auto`). Trên Windows 10, khi góc là `Classic`, hoặc khi `reduced-transparency` bật, Cinder giữ nền đặc dù `frosted` bật.

`AppearanceGroup` có hàng "Nền mờ" khi đặt `show-frosted: true`. Ở Cinder hàng này chỉ bật được khi `mica-available: true`:

```slint
AppearanceGroup {
    show-frosted: true;
    mica-available: root.frame.native && root.frame.smooth;
    frosted-changed(on) => { root.set-frosted(on); }
    // ... các callback khác như trên
}
```

```rust
#[cfg(windows)]
fn apply_backdrop(ui: &MainWindow) {
    use cino_ui::windows::{set_window_backdrop, should_reduce_transparency, BackdropMode};
    let theme = ui.global::<Theme>();
    let reduce = should_reduce_transparency();
    let want_mica = theme.get_family() == 0 && theme.get_frosted() && !reduce
        && ui.get_frame().native && ui.get_frame().smooth;
    let mode = if theme.get_family() == 1 && !reduce {
        BackdropMode::ClearGlass
    } else if want_mica {
        BackdropMode::Mica
    } else {
        BackdropMode::None
    };
    let applied = set_window_backdrop(ui.window(), mode, theme.get_dark()).is_ok();
    theme.set_mica_active(want_mica && applied);
}
```

Gọi hàm này trong `on_set_family`, `on_set_frosted`, và trong `on_set_dark` khi `mica-active` đang bật (Mica chọn tông sáng hoặc tối lúc được áp). Gallery làm đúng như vậy (`apply_gallery_backdrop` trong `examples/gallery/src/main.rs`).

## 4. Thấu kính quang học vật lý (`cino_ui::glass`)

Module này chỉ có khi bật feature `glass-optics`. Dựng hiệu ứng khúc xạ quang học vật lý trực tiếp vào `slint::Image`:

- **Superellipse SDF ($n = 3.25$)** cho bo góc liên tục kiểu Apple + **hòa tan giọt kính (`smin`)** khi ghép nhiều lens cùng nhóm qua `Backdrop::composite_group`.
- **Khúc xạ định luật Snell** qua mặt cong squircle $h(x) = (1 - (1 - x)^4)^{1/4}$.
- **Tán sắc 9 bước sóng chuẩn hoá** (màu trắng giữ nguyên trung tính, không bị ám màu).
- **Vòng bóng tiếp xúc khúc xạ vào mép** + **phản xạ Schlick Fresnel** + **glare nhuộm màu nền** thay vì phủ trắng bệt.
- Hỗ trợ đủ 3 vật liệu qua `GlassMaterial::{Regular, Clear, Crystal}`:

```rust
use cino_ui::glass::{render_showcase_scene_styled, GlassMaterial};

let img = render_showcase_scene_styled(640, 240, true, GlassMaterial::Crystal);
ui.set_glass_showcase(img);
```

## 5. Chạy thử nhanh với Gallery

```powershell
$env:SLINT_BACKEND = "winit-skia"
$env:GALLERY_GLASS = "1"
$env:GALLERY_GLASS_STYLE = "clear"   # regular | clear | crystal
$env:GALLERY_PAGE = "4"
cargo run --release -p cino-ui-gallery
```
