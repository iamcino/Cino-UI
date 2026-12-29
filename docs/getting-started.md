# Bắt đầu với cino-ui

**Tiếng Việt** · [English](getting-started.en.md)

Trang này đưa bạn từ thư mục trống tới một app chạy được, rồi giải thích các lựa chọn bạn sẽ gặp. Muốn nhanh hơn thì chép [`examples/starter`](../examples/starter) và sửa từ đó.

## Cần có

- Rust 1.101 trở lên.
- Slint 1.19.1. Kit được dựng và kiểm tra với phiên bản này, nên app dùng đúng nó.
- Trên Linux: gói `libfontconfig1-dev` (Debian, Ubuntu).

## 1. Khai báo trong `Cargo.toml`

```toml
[dependencies]
slint = { version = "1.19.1", default-features = false, features = ["std", "backend-default", "renderer-femtovg-wgpu", "renderer-software", "accessibility", "compat-1-2"] }
cino-ui = { version = "0.20.7", features = ["windows", "renderer-femtovg-wgpu"] }

[build-dependencies]
slint-build = "1.19.1"
cino-ui = { version = "0.20.7", default-features = false }
```

`cino-ui` có mặt hai lần: một lần cho app, một lần cho `build.rs` để tìm file `.slint`. Hai chỗ phải cùng phiên bản. App phát hành cho người dùng nên ghim chính xác (`"=x.y.z"`) để mỗi lần build ra cùng một giao diện.

Các feature của kit:

| Feature | Bật khi |
|---|---|
| `runtime` | Luôn bật sẵn. Màu, `bootstrap!`, trợ năng, icon khay |
| `winit` | Cần kéo, đổi cỡ, thu nhỏ cửa sổ không viền từ Rust |
| `windows` | App chạy trên Windows. Khung cửa sổ, Mica, kính, đọc cài đặt hệ thống. Kéo theo `winit` |
| `renderer-femtovg-wgpu`, `renderer-femtovg`, `renderer-skia`, `renderer-software` | Chọn cách vẽ, xem [Chọn renderer](#chọn-renderer) |
| `android` | Rung nhẹ khi chạm trên Android |
| `render` | Vẽ màn hình ra file PNG, không cần màn hình thật |
| `materials` | Dùng Sứ, Kính, Giấy, Mực hoặc âm thanh của chúng. Xem [Chất liệu và âm thanh](materials.md) |
| `gpu` | Cho card đồ hoạ vẽ cảnh của [bộ cài](setup.md) và [biểu đồ](charts.md). Kéo theo `materials` và `renderer-femtovg-wgpu`. Tên cũ `gl` vẫn chạy |

Feature `windows` không làm gì trên hệ khác, nên để chung một dòng cũng được.

## 2. Chỉ đường trong `build.rs`

```rust
fn main() {
    let config = slint_build::CompilerConfiguration::new()
        .with_library_paths(cino_ui::library_paths());
    slint_build::compile_with_config("ui/app.slint", config).expect("Slint UI failed to compile");
}
```

`library_paths()` cho Slint biết `@cino-ui` và `@cino-ui-fonts` nằm ở đâu.

## 3. Viết giao diện trong `ui/app.slint`

```slint
import { Theme, Lang, Page, GroupBox, ToggleRow, AppearanceGroup } from "@cino-ui";
export { Theme, Lang, AppearanceEvents } from "@cino-ui";

export component AppWindow inherits Window {
    preferred-width: 720px;
    preferred-height: 560px;
    background: Theme.window-bg;
    default-font-family: Theme.font;

    Page {
        title: Lang.t("Cài đặt", "Settings");
        GroupBox {
            title: Lang.t("Thông báo", "Notifications");
            ToggleRow { title: Lang.t("Bật thông báo", "Turn on notifications"); }
        }
        AppearanceGroup { }
    }
}
```

Ba điều cần nhớ:

- **Dòng `export`** đưa `Theme`, `Lang` và `AppearanceEvents` sang Rust. Thiếu một tên là `bootstrap!` không biên dịch.
- **`default-font-family: Theme.font`** để chữ dùng phông của kit.
- **`Lang.t(vi, en)`** cho mọi chữ người dùng thấy.

Đừng khai báo lại `Theme`, `Lang` hay component trùng tên với kit trong app.

## 4. Nối trong `src/main.rs`

```rust
slint::include_modules!();

fn main() -> Result<(), slint::PlatformError> {
    let ui = AppWindow::new()?;
    // Giữ `_kit` trong lúc cửa sổ còn chạy.
    let _kit = cino_ui::bootstrap!(ui, "ten-app");
    ui.run()
}
```

`"ten-app"` là tên thư mục lưu cài đặt, chỉ gồm chữ không dấu, số, `.`, `_` và `-`.

`bootstrap!` làm các việc sau:

| Việc | Chi tiết |
|---|---|
| Nạp lựa chọn đã lưu | `%APPDATA%\ten-app\appearance.ini` trên Windows, `~/.config/ten-app/` ở hệ khác |
| Lưu khi người dùng đổi | Mọi mục trong `AppearanceGroup` |
| "Tự động" | Chế độ màu, ngôn ngữ và màu nhấn theo Windows. Đây là mặc định ở lần chạy đầu |
| Trợ năng | Giảm trong suốt, tương phản cao, cỡ chữ của Windows |

Trên Windows, kit nghe hệ thống báo thay đổi nên app đổi theo gần như ngay, và không phải đọc lại liên tục khi nằm ở khay.

`bootstrap!` không đụng tới khung cửa sổ, Mica hay kính. Phần đó ở [Cửa sổ Windows](windows.md).

## Khi app đổi thứ gì ngoài Slint

Icon khay, nền cửa sổ và chuỗi bên Rust không tự đổi theo giao diện. Đọc giá trị một lần sau `bootstrap!`, rồi nghe thay đổi từ hệ thống:

```rust
ui.global::<AppearanceEvents>().on_os_changed({
    let ui = ui.as_weak();
    move || {
        let Some(ui) = ui.upgrade() else { return };
        let dark = ui.global::<Theme>().get_dark();
        // Vẽ lại icon khay, đổi nền cửa sổ...
    }
});
```

`os-changed` chỉ chạy khi hệ thống đổi. Khi người dùng tự đổi trong app, dùng các callback của `AppearanceGroup`, ví dụ `dark-changed`. Đừng gọi lại `on_changed` hay `on_accent_picked` của `AppearanceEvents`: `bootstrap!` đang dùng hai callback đó để lưu.

## Khi app đã có chỗ lưu cài đặt riêng

Không cần `bootstrap!`. Bạn tự làm bốn việc:

1. Lúc mở, đặt `Theme.*`, `Lang.english` và ba giá trị `AppearanceEvents.auto-dark`, `auto-language`, `auto-accent` từ cài đặt đã lưu.
2. Gọi `cino_ui::set_os_look!(ui.global::<AppearanceEvents>(), cino_ui::prefs::os_look())`, rồi `invoke_apply_auto()`.
3. Giữ timer mà `cino_ui::prefs::watch_look` trả về. Trong callback, gọi `set_os_look!` rồi `invoke_follow_os()`. Làm tương tự với `watch_os` cho phần trợ năng.
4. Nối các callback của `AppearanceGroup`, kể cả `auto-changed`, để lưu.

Nếu dùng struct `prefs::Appearance`, lưu ý `..Default::default()` để cả ba mục "Tự động" ở trạng thái tắt. Nhớ điền chúng từ giá trị đã lưu. Lần chạy đầu dùng `Appearance::first_run()`.

## Chọn renderer

| Renderer | Ưu điểm | Nhược điểm |
|---|---|---|
| `renderer-femtovg-wgpu` | Dùng GPU qua Direct3D 12 trên Windows, Metal trên macOS, Vulkan trên Linux. Nên chọn cái này | Không làm mờ phần tử phía sau thẻ kính. File exe thêm khoảng 3,5 MB so với OpenGL |
| `renderer-femtovg` | Nhẹ, dùng GPU qua OpenGL | Cửa sổ trống trên một số máy (Radeon 780M). Không có `gpu` |
| `renderer-skia` | Đủ hiệu ứng kính trong app. Chạy với `SLINT_BACKEND=winit-skia` | File exe lớn hơn, build lâu, cần toolchain C++ |
| `renderer-software` | Không cần GPU | Tốn CPU khi cuộn và chuyển động |

Bật cùng một renderer ở cả `slint` và `cino-ui`. Chưa rõ chọn gì thì bật `renderer-femtovg-wgpu` kèm `renderer-software` và gọi `windows::select_backend()`: có card đồ hoạ chạy được thì dùng, không thì CPU vẽ.

## Slint edition

Mặc định Slint biên dịch file `.slint` theo edition 1.18, và kit chạy được với nó. App mẫu và gallery dùng edition 1.19 bằng cách thêm `.with_edition((1, 19))` trong `build.rs`. App mới nên bật luôn.

## Cửa sổ lớn trên Windows

Slint dựng component trên stack, còn luồng chính trên Windows chỉ có 1 MB. App nhiều trang có thể tràn stack ngay lúc mở, nhất là ở bản debug. Thêm vào `build.rs`:

```rust
if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        println!("cargo:rustc-link-arg-bins=/STACK:8388608");
    } else {
        println!("cargo:rustc-link-arg-bins=-Wl,--stack,8388608");
    }
}
```

## Giảm dung lượng file exe

Đặt khối này trong `Cargo.toml` ở gốc workspace. Với gallery, nó giảm file từ 20,17 MB xuống 9,80 MB:

```toml
[profile.release]
opt-level = "z"
lto = true
codegen-units = 1
strip = true
```

Đổi lại, build lâu hơn và mất tên hàm khi crash. Nên giữ một bản không `strip` cho mỗi lần phát hành. Số đo đầy đủ ở [Thiết kế](DESIGN.md#dung-lượng-bản-phát-hành).

## Test và ảnh chụp

- **Ảnh màn hình:** bật feature `render`, gọi `cino_ui::render::init()` trước khi tạo cửa sổ, rồi `cino_ui::render::render(...)`. Chạy được trên CI Linux không có màn hình.
- **Test đọc điểm ảnh:** đặt `Motion.reduced` thành `true`, hoặc chờ khoảng 300 ms, để không chụp giữa lúc trang đang hiện.
- **Test theo tên đọc:** dùng `i-slint-backend-testing`. Xem ví dụ trong `examples/starter/src/main.rs`.

## Lỗi hay gặp

| Hiện tượng | Nguyên nhân |
|---|---|
| Không tìm thấy `@cino-ui` | `build.rs` thiếu `with_library_paths(cino_ui::library_paths())` |
| `bootstrap!` báo thiếu `Theme`, `Lang` hoặc `AppearanceEvents` | File `.slint` gốc chưa `export` đủ ba tên |
| Cài đặt không được lưu hoặc không theo Windows | `_kit` bị hủy sớm. Đặt tên biến là `_kit`, không phải `_` |
| `NumberBox` không theo số app đặt | Nối hai chiều: `value <=> root.x`. Nối một chiều hết tác dụng sau lần sửa đầu |
| Slint cảnh báo kiểu `easing` | App đang `export` lại `Curves`. Chỉ `import` nó |
| App tắt ngay khi mở trên Windows | Tràn stack, xem [Cửa sổ lớn trên Windows](#cửa-sổ-lớn-trên-windows) |

## Đọc tiếp

- [Bố cục](layouts.md): chọn khung cho màn hình chính.
- [Component](components.md): tìm khối cần dùng.
- [Nâng phiên bản](UPGRADING.md): đọc trước mỗi lần đổi phiên bản kit.
