# cino-ui: thư viện Slint UI dùng chung của Cino

Bộ giao diện tách từ **Yeager** (Rust + Slint) và **EasyKey** (thiết kế Fluent/Apple), dùng lại được cho mọi dự án Slint sau này. Mục tiêu giữ nguyên tinh thần "simply the best": người dùng chỉ việc dùng, chủ đề và màu nhấn đổi ngay, không cần nút Áp dụng hay khởi động lại.

![Controls, dark](docs/screenshots/controls-dark.png)

| | |
|---|---|
| ![](docs/screenshots/controls-light-en.png) | ![](docs/screenshots/appearance-dark.png) |
| ![](docs/screenshots/dialog-dark.png) | ![](docs/screenshots/sheet-light.png) |

## Có gì bên trong

```
slint-ui/
├─ ui/                     # phần Slint, import bằng "@cino-ui"
│  ├─ index.slint          # điểm vào: re-export mọi thứ + nạp font Be Vietnam Pro
│  ├─ theme.slint          # Theme: 2 đầu vào dark + accent, mọi màu khác suy ra
│  ├─ lang.slint           # Lang.t("tiếng Việt", "English")
│  ├─ icons.slint          # Icons (đường vector 24 đơn vị) + Icon
│  ├─ widgets.slint        # Switch, Row, ToggleRow, Segmented, PillButton, ...
│  ├─ navigation.slint     # Sidebar, SidebarBrand, SidebarItem, Page
│  ├─ chrome.slint         # TitleBar, CaptionButton, WindowShell, ResizeFrame
│  ├─ dialogs.slint        # Dialog, ListSheet, Flyout
│  ├─ appearance.slint     # AccentPicker, AppearanceGroup
│  ├─ logo.slint           # AccentLogo (logo vẽ trực tiếp theo màu nhấn)
│  └─ fonts/               # Be Vietnam Pro (OFL)
├─ src/                    # phần Rust (crate cino-ui)
│  ├─ lib.rs               # library_paths() cho build.rs
│  ├─ color.rs             # "#rrggbb" <-> màu, ACCENTS
│  ├─ tray.rs              # icon khay sáng theo màu nhấn (đọc tray.bin)
│  ├─ window.rs            # kéo / đổi cỡ / thu nhỏ cửa sổ không viền (feature winit)
│  └─ windows.rs           # Mica + bo góc, menu khay tối/sáng, cỡ icon theo DPI (feature windows)
├─ tools/make_icons.py     # SVG -> .ico đủ cỡ + tray.bin
├─ examples/gallery/       # cửa sổ mẫu có mọi component: chạy để xem và thử
├─ CONTRIBUTING.md         # cách đóng góp ngược về thư viện
└─ CHANGELOG.md
```

### Bảng component

| Component | Dùng để | Ghi chú |
|---|---|---|
| `Theme` (global) | Toàn bộ màu, bo góc, cỡ chữ | Chỉ `dark` và `accent` là đầu vào |
| `Lang` (global) | Song ngữ | `Lang.t(vi, en)`, đổi `Lang.english` là đổi hết |
| `Icons`, `Icon` | Icon vector tô theo Theme | `Icon { icon: Icons.globe; color: Theme.accent; }` |
| `Switch`, `ToggleRow` | Công tắc, dòng có công tắc | `checked <=> ...`, `toggled(bool)` |
| `GroupBox`, `Row`, `RowSeparator` | Thẻ nhóm kiểu System Settings | Nội dung đuôi của `Row` đặt làm con |
| `Segmented` | Chọn 1 trong vài lựa chọn ngang | `options`, `current`, `selected(int)` |
| `PillButton` | Nút | `primary: true` = tô màu nhấn |
| `RadioRow` | Danh sách lựa chọn dọc | Có `logo`, `badge` |
| `TextField` | Ô nhập 1 dòng | `accepted(string)`, `focus-input()` |
| `ValueRow` | Dòng giá trị bấm được (›) | `pill: true` = viên xanh "Bật" |
| `PowerButton` | Nút nguồn tròn lớn | Phát sáng màu nhấn khi bật |
| `Badge`, `LinkText` | Nhãn nhỏ, chữ dạng link | |
| `ScrollBar` | Thanh cuộn mảnh cho Flickable | `Page` đã có sẵn |
| `Sidebar`, `SidebarBrand`, `SidebarItem` | Thanh bên | Icon được chọn tô màu nhấn |
| `Page` | Trang cài đặt tự cuộn | Đặt trong `Rectangle`, tự lấp đầy |
| `WindowShell`, `TitleBar`, `CaptionButton`, `ResizeFrame` | Cửa sổ không viền kiểu Windows 11 | Rust: `cino_ui::window` |
| `Dialog` | Hộp thoại trong cửa sổ | Nút cuối là nút chính |
| `ListSheet` | Bảng sửa danh sách chuỗi | Enter thêm, Delete xoá, Esc đóng |
| `Flyout` | Viên thông báo nổi trên desktop (EasyKey) | Thử nghiệm, chưa có phần Rust |
| `AccentPicker`, `AppearanceGroup` | Trang Giao diện | Chế độ tối + màu nhấn + ngôn ngữ |
| `AccentLogo` | Logo vẽ từ path SVG, ombre từ màu nhấn | BrandMark của Yeager |

## Lấy thư viện vào một dự án

### Bước 1: thêm dependency

Dự án nằm trong `D:\projects` (cùng cấp với `slint-ui`), dùng đường dẫn:

```toml
# Cargo.toml của app
[dependencies]
slint = "1.18"
cino-ui = { path = "../slint-ui", features = ["winit"] }

[target.'cfg(windows)'.dependencies]
cino-ui = { path = "../slint-ui", features = ["windows"] }

[build-dependencies]
slint-build = "1.18"
cino-ui = { path = "../slint-ui", default-features = false }   # build.rs chỉ cần library_paths()
```

Nếu app nằm sâu hơn (ví dụ crate `crates/app` trong workspace) thì sửa đường dẫn cho đúng, ví dụ `../../../slint-ui`.

Khi thư viện có repo GitHub (xem "Phát hành" bên dưới), CI cũng build được bằng cách thay `path` bằng `git` + `tag`:

```toml
cino-ui = { git = "https://github.com/iamcino/slint-ui", tag = "v0.1.0", features = ["winit"] }
```

Features:

| Feature | Gồm | Khi nào bật |
|---|---|---|
| `runtime` (mặc định) | `color::parse_slint` / `slint_to_hex` | Luôn, trừ trong build-dependencies |
| `winit` | `cino_ui::window::{drag, resize, minimize, bring_to_front, win32_handle}` | Cửa sổ không viền |
| `windows` | `cino_ui::windows::{apply_chrome, set_menu_theme, tray_icon_size, windows_prefers_dark}` | App Windows |

`cino_ui::tray` không cần feature nào, chạy được mọi nền tảng (dùng chung với crate `tray-icon`).

### Bước 2: build.rs

```rust
fn main() {
    let config = slint_build::CompilerConfiguration::new()
        .with_library_paths(cino_ui::library_paths());
    slint_build::compile_with_config("ui/app.slint", config).expect("Slint UI failed to compile");
}
```

`library_paths()` ánh xạ `@cino-ui` tới `slint-ui/ui/index.slint` và báo Cargo build lại khi thư viện đổi. Không dùng crate Rust thì có thể ánh xạ tay: `HashMap::from([("cino-ui".into(), PathBuf::from("../slint-ui/ui/index.slint"))])`.

Mở bằng **Slint VS Code extension / slint-lsp**: thêm vào `.vscode/settings.json` của app để preview hiểu `@cino-ui`:

```json
{ "slint.libraryPaths": { "cino-ui": "../slint-ui/ui/index.slint" } }
```

### Bước 3: dùng trong .slint

```slint
import { Theme, Lang, Icons, Sidebar, SidebarItem, Page, GroupBox, ToggleRow,
         TitleBar, WindowShell, ResizeFrame, AppearanceGroup } from "@cino-ui";
// Bắt buộc: re-export global để Rust gọi được ui.global::<Theme>()
export { Theme, Lang } from "@cino-ui";

export component MainWindow inherits Window {
    no-frame: true;
    background: transparent;
    default-font-family: Theme.font;
    preferred-width: 860px;
    preferred-height: 600px;

    callback close-window();
    callback minimize-window();
    callback drag-window();
    callback resize-window(int);
    callback set-dark(bool);
    callback set-accent(color);
    in-out property <int> page: 0;

    WindowShell {
        HorizontalLayout {
            Sidebar {
                drag => { root.drag-window(); }
                SidebarItem { text: Lang.t("Hệ thống", "General"); icon: Icons.sliders; selected: root.page == 0; clicked => { root.page = 0; } }
                SidebarItem { text: Lang.t("Giao diện", "Appearance"); icon: Icons.appearance; selected: root.page == 1; clicked => { root.page = 1; } }
            }
            VerticalLayout {
                TitleBar {
                    title: "My App";
                    close => { root.close-window(); }
                    minimize => { root.minimize-window(); }
                    drag => { root.drag-window(); }
                }
                Rectangle {
                    if root.page == 0: Page {
                        GroupBox { title: "Chung"; ToggleRow { title: "Chạy cùng Windows"; } }
                    }
                    if root.page == 1: Page {
                        AppearanceGroup {
                            dark-changed(on) => { root.set-dark(on); }
                            accent-picked(c) => { root.set-accent(c); }
                        }
                    }
                }
            }
        }
    }
    ResizeFrame { width: 100%; height: 100%; resize(e) => { root.resize-window(e); } }
}
```

### Bước 4: nối Rust

```rust
slint::include_modules!();
use slint::ComponentHandle;

fn main() -> Result<(), slint::PlatformError> {
    let ui = MainWindow::new()?;
    let cfg = config::load(); // app tự lưu: dark: bool, accent: String "#rrggbb"

    // Áp theme TRƯỚC khi show để không nháy sai màu. Giá trị hỏng = giữ mặc định.
    ui.global::<Theme>().set_dark(cfg.dark);
    if let Some(c) = cino_ui::color::parse_slint(&cfg.accent) {
        ui.global::<Theme>().set_accent(c);
    }

    // Đổi là lưu ngay. Rust đặt lại Theme.accent: một nguồn sự thật duy nhất.
    ui.on_set_dark(|on| { /* cfg.dark = on; save */ });
    let w = ui.as_weak();
    ui.on_set_accent(move |c| {
        let hex = cino_ui::color::slint_to_hex(c); /* cfg.accent = hex; save */
        if let Some(ui) = w.upgrade() { ui.global::<Theme>().set_accent(c); }
    });

    // Khung cửa sổ không viền
    let w = ui.as_weak();
    ui.on_drag_window(move || { if let Some(ui) = w.upgrade() { cino_ui::window::drag(ui.window()) } });
    let w = ui.as_weak();
    ui.on_resize_window(move |e| { if let Some(ui) = w.upgrade() { cino_ui::window::resize(ui.window(), e) } });
    let w = ui.as_weak();
    ui.on_minimize_window(move || { if let Some(ui) = w.upgrade() { cino_ui::window::minimize(ui.window()) } });
    let w = ui.as_weak();
    ui.on_close_window(move || { if let Some(ui) = w.upgrade() { let _ = ui.hide(); } });

    ui.show()?;
    #[cfg(windows)]
    {
        cino_ui::windows::apply_chrome(ui.window(), Some(1)); // 1 = id icon trong file .rc
        cino_ui::windows::set_menu_theme(cfg.dark);
    }
    slint::run_event_loop_until_quit()
}
```

Mẫu đầy đủ, chạy được: [`examples/gallery`](examples/gallery).

### Icon khay sáng theo màu nhấn (tuỳ chọn)

1. Logo SVG đặt `id="logo-path"` cho path cần tô màu nhấn.
2. `python3 ../slint-ui/tools/make_icons.py --svg assets/logo/app.svg --out assets/icons --name app` (cần Pillow, numpy, rsvg-convert) -> `app.ico`, `app.png`, `tray.bin`.
3. Trong app (Windows, cùng crate `tray-icon`):

```rust
static ART: &[u8] = include_bytes!("../assets/icons/tray.bin");
let art = cino_ui::tray::TrayArt::parse(ART).expect("tray.bin");
let frame = art.pick(cino_ui::windows::tray_icon_size());
let accent = ui.global::<Theme>().get_accent();
let look = cino_ui::tray::Look {
    accent: app_on.then_some([accent.red(), accent.green(), accent.blue()]),
    recolor: cino_ui::tray::Recolor::Flat { from: [0x0a, 0x7a, 0xff] }, // màu logo trong SVG
    badge: update_available,
};
let icon = tray_icon::Icon::from_rgba(frame.render(&look), frame.size as u32, frame.size as u32)?;
```

Chỉ gọi `set_icon` khi `look` đổi; nếu lỗi (taskbar chưa lên lúc đăng nhập) thì thử lại mỗi giây. Logo dạng ombre như Yeager dùng `Recolor::Ombre { from, tip, start, end }`.

## Quy tắc thiết kế (giữ "simply the best")

- `Theme` chỉ có 2 đầu vào. Cần màu mới thì thêm token suy ra trong `theme.slint`, không thêm cài đặt.
- Không viết mã màu cứng trong component; trạng thái chọn, công tắc, nút chính, viền focus đều dùng `Theme.accent`, chữ trên nền nhấn dùng `Theme.on-accent`.
- 5 màu nhấn đã thử độ tương phản trên cả 2 theme, hơn hẳn bảng chọn màu tự do.
- Icon là `Path` vector, không tô màu ảnh SVG (renderer GPU đôi khi vẽ thiếu nét).
- Chữ người dùng thấy đi qua `Lang.t`; tránh chữ "vượt kiểm duyệt", "bypass".
- Mỗi cửa sổ phụ (Flyout, cửa sổ thứ 2) có global riêng: chép `dark`/`accent` sang trước khi show.

## Chạy gallery

```
cd D:\projects\slint-ui
cargo run -p cino-ui-gallery
```

Biến môi trường để chụp ảnh / thử nhanh: `GALLERY_LIGHT=1`, `GALLERY_EN=1`, `GALLERY_ACCENT=#34c759`, `GALLERY_PAGE=0..4`, `GALLERY_DIALOG=1`, `GALLERY_SHEET=1`.

## Đóng góp ngược về thư viện

Xem [CONTRIBUTING.md](CONTRIBUTING.md). Tóm tắt: dự án nào làm ra component dùng chung được thì chuyển nó vào `slint-ui`, bỏ phần riêng của app, thêm vào gallery, ghi CHANGELOG, tăng version.

## Phát hành và phiên bản

- Hiện thư viện chỉ ở máy: `D:\projects\slint-ui`, các app dùng `path`.
- Khi cần CI (GitHub Actions không thấy `D:\projects`), tạo repo `iamcino/slint-ui`, gắn tag `v0.1.0`, và app đổi sang `git` + `tag`. Mỗi app khoá một tag nên sửa thư viện không làm hỏng app khác; muốn nhận bản mới thì app tự nâng tag.
- Version theo SemVer, ghi trong `Cargo.toml` và `CHANGELOG.md`.
