# Liquid Glass Theme

Hướng dẫn kích hoạt và sử dụng chủ đề **Liquid Glass** (`Theme.family == 1`) trong `cino-ui`.

`Cinder` vẫn giữ nguyên chỉ số `0` (mặc định), không làm thay đổi giao diện của các ứng dụng hiện có.

---

## 1. Cấu hình `Cargo.toml`

Liquid Glass kết hợp **Skia `backdrop-blur`** (Slint 1.19+) với **Windows 11 DWM `ClearGlass` / `CrystalAcrylic`**. Bật thêm feature `renderer-skia`:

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
cino-ui = { path = "../cino-ui", features = ["winit", "renderer-femtovg", "renderer-skia"] }

[target.'cfg(windows)'.dependencies]
cino-ui = { path = "../cino-ui", features = ["windows", "renderer-femtovg", "renderer-skia"] }
```

Khi chạy ứng dụng, chọn backend Skia (hoặc đặt biến môi trường `SLINT_BACKEND=winit-skia`):

```powershell
$env:SLINT_BACKEND = "winit-skia"
cargo run -p cino-ui-gallery
```

---

## 2. Kích hoạt trong Slint (`Theme` & `AppearanceGroup`)

`Theme` cung cấp 2 chủ đề trong `Theme.families`: `["Cinder", "Liquid Glass"]`:

- `Theme.family`: `0` = `Cinder`, `1` = `Liquid Glass`.
- `Theme.glass`: thuộc tính dẫn xuất (`family == 1`), tự động kích hoạt bề mặt kính, viền phản xạ Fresnel 135° (`Theme.glass-border`), bo góc kính và đảo `Sidebar` nổi trên mọi component chuẩn (`WindowShell`, `Sidebar`, `GroupBox`, `Segmented`, `PillButton`, `Switch`, `PowerButton`, `Dialog`, `ListSheet`, `ContextMenu`, `Toast`).
- `Theme.glass-opacity`: hệ số độ đục kính (`0.0` = kính trong tối đa, `1.0` = lớp sương mờ dày, mặc định `0.35`).

`AppearanceGroup` đã tích hợp sẵn bộ chọn **Chủ đề** và thanh trượt **Độ đục kính** (chỉ hiện khi chọn `Liquid Glass`):

```slint
import { Theme, AppearanceGroup } from "@cino-ui";
export { Theme } from "@cino-ui";

AppearanceGroup {
    family-changed(i) => { root.set-family(i); }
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
    heavy: false; // true dùng Theme.glass-blur-heavy (12px) cho popup/overlay
    // nội dung bên trong
}
```

---

## 3. Cấu hình khung cửa sổ xuyên thấu trên Windows 11 (`src/windows.rs`)

Để cửa sổ xuyên thấu thật ra desktop phía sau mà không bị lớp phủ xám đục của Acrylic mặc định, cấu hình `FrameConfig` với `CornerMode::Auto` (hoặc `Smooth`) và `BackdropMode::ClearGlass`:

```rust
#[cfg(windows)]
fn apply_frame(ui: &MainWindow, start_glass: bool) -> slint::Timer {
    let backdrop = if start_glass && cino_ui::windows::is_transparency_enabled() {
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
            let mode = if idx == 1 && cino_ui::windows::is_transparency_enabled() {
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
| `BackdropMode::ClearGlass` | `ACCENT_ENABLE_BLURBEHIND` — xuyên thấu rõ, không phủ xám đục, kéo cửa sổ mượt (khuyên dùng cho Liquid Glass). |
| `BackdropMode::CrystalAcrylic` | `ACCENT_ENABLE_ACRYLICBLURBEHIND` với tint alpha thấp tuỳ chỉnh. |
| `BackdropMode::Acrylic` / `Mica` / `Tabbed` | Vật liệu DWM chuẩn Windows 11 (`DWMWA_SYSTEMBACKDROP_TYPE`). |

> **Mẹo tối ưu**: Khi dùng `ClearGlass`, không cần gọi lại `set_window_backdrop` lúc đổi Sáng/Tối (chỉ cần `set_menu_theme(on)`) để tránh DWM nháy lại 1 frame.

---

## 4. Thấu kính quang học SDF (`cino_ui::glass`)

Nếu cần hiệu ứng khúc xạ quang học thật (Rounded-Box SDF refraction, tán sắc R/G/B tại mép kính, tăng độ rực màu và viền phản xạ Fresnel 135°) trên một ảnh nền cụ thể, dùng module `cino_ui::glass`:

```rust
// Render sẵn cảnh minh hoạ (hoặc tự tạo Backdrop + LensSpec rồi gọi composite_lens)
let showcase_dark = cino_ui::glass::render_showcase_scene(640, 240, true);
let showcase_light = cino_ui::glass::render_showcase_scene(640, 240, false);
ui.set_glass_showcase(showcase_dark);
```

---

## 5. Chạy thử nhanh với Gallery

```powershell
$env:SLINT_BACKEND = "winit-skia"
$env:GALLERY_GLASS = "1"
$env:GALLERY_GLASS_OPACITY = "0.35"
$env:GALLERY_PAGE = "4"
cargo run --release -p cino-ui-gallery
```
