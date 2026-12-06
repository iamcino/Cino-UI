# cino-ui

Hệ thiết kế Slint dùng chung cho các app của Cino (UDM, Yeager): native Windows 11, tiếng Việt và tiếng Anh.

![version](https://img.shields.io/badge/version-0.2.0-2ea44f)
![Slint](https://img.shields.io/badge/Slint-1.19.1-blue)
![license](https://img.shields.io/badge/license-PolyForm%20Noncommercial%201.0.0-lightgrey)
![platform](https://img.shields.io/badge/platform-Windows%2011-0078D4)

| | | |
|---|---|---|
| ![Controls, dark](docs/screenshots/controls-dark.png) | ![Controls, light, English](docs/screenshots/controls-light-en.png) | ![Appearance, dark](docs/screenshots/appearance-dark.png) |
| ![Dialog, dark](docs/screenshots/dialog-dark.png) | ![Icons, light](docs/screenshots/icons-light.png) | ![Sheet, light](docs/screenshots/sheet-light.png) |

## Trạng thái

Phiên bản 0.2.0-rc1 đã chuẩn bị trên nhánh `feat/unit4-dialog-type-focus`. Chưa gắn tag. Đã build và thử với Slint 1.19.1. Giữ `compat-1-2`. Edition 1.18 là mặc định, edition 1.19 là opt-in đã được kiểm chứng. App tiêu thụ theo đúng phiên bản Slint của cino-ui tại lúc sync (chính sách đứng, Cino 2026-12-06).

Xem [CHANGELOG.md](CHANGELOG.md).

## Bên trong

`ui/` là phần Slint. Import bằng `@cino-ui`, điểm vào là [ui/index.slint](ui/index.slint).

```
ui/
├─ index.slint          # re-export toàn bộ catalog, nạp font Be Vietnam Pro
├─ theme.slint          # Theme: dark + accent, mọi màu khác suy ra
├─ lang.slint           # Lang.t(vi, en)
├─ icons.slint          # Icons, Icon, IconData
├─ widgets.slint        # control cho cửa sổ kiểu Settings
├─ navigation.slint     # Sidebar, Page
├─ chrome.slint         # cửa sổ không viền
├─ dialogs.slint        # Dialog, ListSheet, Flyout
├─ appearance.slint     # AccentPicker, AppearanceGroup
├─ logo.slint           # AccentLogo
└─ fonts/               # BeVietnamPro-Regular.ttf, BeVietnamPro-SemiBold.ttf, OFL.txt (SIL OFL 1.1)
```

Crate Rust, đối chiếu `src/` và workspace:

| Module / crate | File | Việc |
|---|---|---|
| `cino-ui` | [src/lib.rs](src/lib.rs) | `library_paths()`, `ui_dir()`, `LIBRARY_NAME` (`cino-ui`) |
| `color` | [src/color.rs](src/color.rs) | `#rrggbb` và `ACCENTS`; helper Slint nằm sau feature `runtime` |
| `tray` | [src/tray.rs](src/tray.rs) | Đọc `tray.bin`, tô icon khay theo màu nhấn; không cần feature |
| `window` | [src/window.rs](src/window.rs) | Feature `winit`: `drag`, `resize`, `minimize`, `bring_to_front`, `win32_handle` |
| `windows` | [src/windows.rs](src/windows.rs) | Feature `windows`: `apply_chrome`, `set_menu_theme`, `tray_icon_size`, `windows_prefers_dark` |
| `cino-ui-gallery` | [examples/gallery](examples/gallery) | Một cửa sổ gồm mọi component: `cargo run -p cino-ui-gallery` |

Feature: `runtime` (mặc định) bật helper màu; `winit` bật khung cửa sổ không viền (kèm `renderer-femtovg`); `windows` bật chrome Windows 11 và kéo theo `winit`. `tools/make_icons.py` render `.ico` và `tray.bin` từ SVG. Ảnh gallery nằm ở `docs/screenshots/` (sáu PNG ở trên).

## Bảng component

Đủ 53 export của [ui/index.slint](ui/index.slint).

| Tên | File | Việc |
|---|---|---|
| `Theme` | ui/theme.slint | Global: hai đầu vào `dark` và `accent`, mọi màu khác suy ra |
| `Lang` | ui/lang.slint | Global: `Lang.t(vi, en)` chọn ngôn ngữ |
| `Motion` | ui/motion.slint | Thời lượng animation; `reduced` đưa về 0ms |
| `InputModality` | ui/focus.slint | Bàn phím hay chuột; Tab bật vòng focus |
| `FocusRing` | ui/focus.slint | Vòng focus chỉ khi điều hướng bằng bàn phím |
| `Icons` | ui/icons.slint | Bộ icon vector lưới 24 |
| `Icon` | ui/icons.slint | Vẽ một `IconData` theo màu |
| `IconData` | ui/icons.slint | Path stroke và fill của một icon |
| `IconPart` | ui/icons.slint | Một lớp stroke, fill, và ink |
| `IconPalette` | ui/icons.slint | Global mực cho glyph nhiều màu |
| `Switch` | ui/widgets.slint | Công tắc trượt |
| `GroupBox` | ui/widgets.slint | Thẻ nhóm kiểu System Settings |
| `RowSeparator` | ui/widgets.slint | Vạch ngăn giữa các dòng |
| `Row` | ui/widgets.slint | Dòng tiêu đề, phụ đề, và nội dung đuôi |
| `ToggleRow` | ui/widgets.slint | Dòng có công tắc |
| `Segmented` | ui/widgets.slint | Chọn một trong vài lựa chọn ngang |
| `PillButton` | ui/widgets.slint | Nút viên; `primary` tô màu nhấn |
| `RadioRow` | ui/widgets.slint | Dòng lựa chọn dọc |
| `Swatch` | ui/widgets.slint | Ô màu trong bộ chọn nhấn |
| `TextField` | ui/widgets.slint | Ô nhập một dòng |
| `ValueRow` | ui/widgets.slint | Dòng giá trị bấm được |
| `LinkRow` | ui/widgets.slint | Dòng liên kết: logo, tên, địa chỉ |
| `PowerButton` | ui/widgets.slint | Nút nguồn tròn, sáng màu nhấn khi bật |
| `ScrollBar` | ui/widgets.slint | Thanh cuộn mảnh cho Flickable |
| `Badge` | ui/widgets.slint | Nhãn viên nhỏ |
| `LinkText` | ui/widgets.slint | Chữ dạng liên kết, màu nhấn |
| `ProgressBar` | ui/widgets.slint | Thanh tiến độ xác định hoặc không xác định |
| `ProgressState` | ui/widgets.slint | normal, paused, error, indeterminate |
| `Sidebar` | ui/navigation.slint | Thanh bên đầy chiều cao |
| `SidebarBrand` | ui/navigation.slint | Tên và dấu ứng dụng trên thanh bên |
| `SidebarItem` | ui/navigation.slint | Một mục trên thanh bên |
| `Page` | ui/navigation.slint | Trang cài đặt tự cuộn |
| `CaptionButton` | ui/chrome.slint | Nút thu nhỏ hoặc đóng |
| `TitleBar` | ui/chrome.slint | Thanh tiêu đề kéo được |
| `WindowShell` | ui/chrome.slint | Thân cửa sổ bo góc, có viền |
| `ResizeEdge` | ui/chrome.slint | Một cạnh đổi cỡ cửa sổ không viền |
| `ResizeFrame` | ui/chrome.slint | Đủ tám cạnh đổi cỡ |
| `Dialog` | ui/dialogs.slint | Hộp thoại trong cửa sổ; nút cuối là nút chính |
| `ListSheet` | ui/dialogs.slint | Bảng sửa danh sách chuỗi |
| `Flyout` | ui/dialogs.slint | Thông báo nổi; phần Rust chưa có trong thư viện |
| `DialogFrame` | ui/dialogs.slint | Khung ba vùng: đầu, thân, chân |
| `DialogHeader` | ui/dialogs.slint | Tiêu đề và phụ đề |
| `DialogBody` | ui/dialogs.slint | Thân cuộn, có trần chiều cao |
| `DialogFooter` | ui/dialogs.slint | Gợi ý giãn bên trái, nút nằm bên phải |
| `NoticeKind` | ui/dialogs.slint | info, success, warning, danger |
| `NoticeStrip` | ui/dialogs.slint | Dải thông báo theo token |
| `CountdownPill` | ui/dialogs.slint | Đếm ngược trình bày; `expired` bắn một lần |
| `PathPicker` | ui/dialogs.slint | Đường dẫn, tooltip, danh sách gần đây |
| `ContextEntry` | ui/dialogs.slint | Một dòng menu: key, label, enabled |
| `ContextMenu` | ui/dialogs.slint | Menu trong cửa sổ, có dòng được chọn |
| `AccentPicker` | ui/appearance.slint | Hàng ô chọn màu nhấn |
| `AppearanceGroup` | ui/appearance.slint | Nhóm giao diện: tối, màu nhấn, ngôn ngữ |
| `AccentLogo` | ui/logo.slint | Logo vẽ từ path, ombre từ màu nhấn |

## App dùng thư viện thế nào

Chưa có dependency Cargo. Quyết định D2 hoãn: app không thêm cino-ui vào `[dependencies]` trên crates.io hay bằng git dependency.

Mô hình vendor-sync:

1. App lấy bản vendor từ git repo này.
2. Script sync chép cây canonical vào bản vendor. Hash gate phân loại lệch. App không sửa bản vendor trong im lặng. Phần mở rộng đã ghi tài liệu thì đưa lên thư viện, rồi sync lại. Xem [CONTRIBUTING.md](CONTRIBUTING.md).
3. Bề mặt import là `@cino-ui`. File `.slint` của app: `import { Theme, Lang, Switch } from "@cino-ui";`. Cửa sổ re-export global để Rust gọi được: `export { Theme, Lang } from "@cino-ui";`.
4. `library_paths()` trong [src/lib.rs](src/lib.rs) là ánh xạ cho `build.rs`: `@cino-ui` tới `ui/index.slint`. Vì chưa có Cargo dependency, `build.rs` của app truyền cùng ánh xạ đó vào `with_library_paths`, trỏ tới `ui/index.slint` của bản vendor. Khi D2 cho phép phụ thuộc crate, lời gọi là `cino_ui::library_paths()`.
5. Rust sinh ra được commit trong app và chỉ tạo lại lúc merge (regen-at-merge). Bản generated đã check-in là bản được biên dịch, không phải sản phẩm của mỗi lần `cargo build` phía app.

```rust
// Same map library_paths() returns. No Cargo dependency yet (D2).
let config = slint_build::CompilerConfiguration::new()
    .with_library_paths(HashMap::from([(
        "cino-ui".into(),
        vendor.join("ui/index.slint"),
    )]));
slint_build::compile_with_config("ui/app.slint", config).expect("slint");
```

Biên dịch `.slint` trực tiếp vẫn là edition 1.18. Edition 1.19 là opt-in tường minh, không phải mặc định. Gallery của repo này gọi `CompilerConfiguration::with_edition((1, 19))` trên đường build của gallery. App nào muốn cùng edition thì thêm cùng lời gọi đó vào `build.rs` của mình:

```rust
let config = slint_build::CompilerConfiguration::new()
    .with_library_paths(/* map @cino-ui */)
    .with_edition((1, 19));
```

Bỏ `.with_edition((1, 19))` thì compiler giữ edition 1.18.

## Vòng hai chiều

App nào làm ra phần dùng lại được thì đưa về thư viện này, không giữ một bản sao lệch trong im lặng. Quy tắc tổng quát hoá, gallery, và test nằm ở [CONTRIBUTING.md](CONTRIBUTING.md).

## Hai máy chủ

Repo private trên cả hai máy chủ. Nội dung giống nhau.

- GitHub (origin): `https://github.com/iamcino/Cino-UI.git`
- GitLab (mirror, remote `gitlab`): `https://gitlab.com/cino-group/cino-ui.git`

```
git clone https://github.com/iamcino/Cino-UI.git
git clone git@gitlab.com:cino-group/cino-ui.git
```

Mọi lần push đi cả hai remote:

```
git push origin HEAD
git push gitlab HEAD
```

Quyết định merge là của chủ repo.

## Nguyên tắc thiết kế

- Nền móng, không phải luật kiểu. App dựng màn hình của mình trên component này.
- `Theme` chỉ nhận `dark` và `accent`. Mọi màu, bo góc, và cỡ chữ khác đều suy ra.
- Chữ giao diện tiếng Việt đi qua `Lang.t`, kèm cặp tiếng Anh.
- Chỉ Windows 11 native.
- Không telemetry, không quảng cáo.

## Giấy phép

[PolyForm Noncommercial License 1.0.0](LICENSE), Copyright (c) 2026 Cino. Văn bản trong LICENSE không sửa. Diễn giải thường và luật điều chỉnh nằm ở [NOTICE.md](NOTICE.md).

Ai cũng được dùng, sao chép, sửa và phân phối cino-ui cho mục đích phi thương mại. Dùng thương mại (bán sản phẩm hoặc dịch vụ có gắn cino-ui, hoặc đưa cino-ui vào một chào bán có thu tiền) cần phép viết trước của chủ sở hữu. Sản phẩm của chính chủ sở hữu (UDM, Yeager, EasyKey) là của chủ sở hữu và không bị hạn chế này.

Đổi giấy phép MIT sang PolyForm Noncommercial có hiệu lực từ 0.2.0. Tag baseline 0.1.0 giữ nguyên văn bản MIT lịch sử. Font Be Vietnam Pro trong `ui/fonts/` theo SIL Open Font License 1.1 ([ui/fonts/OFL.txt](ui/fonts/OFL.txt)).

## English

Shared Slint design system for Cino apps (UDM, Yeager) - Windows 11 native, VI/EN.

The badges and the screenshot strip above are the same on GitHub and GitLab. Paths are relative.

### Status

Version 0.2.0-rc1 is prepared on `feat/unit4-dialog-type-focus`. The tag is not cut. Built and tested against Slint 1.19.1. `compat-1-2` retained. Edition 1.18 by default, edition 1.19 opt-in validated. Consumers follow the cino-ui Slint version at sync time (standing policy, Cino 2026-12-06).

### What is inside

`ui/` is the Slint library. The import surface is `@cino-ui`, rooted at [ui/index.slint](ui/index.slint). The tree in the Vietnamese section matches `git ls-files` for `ui/`.

Rust crate map:

| Module / crate | File | Role |
|---|---|---|
| `cino-ui` | [src/lib.rs](src/lib.rs) | `library_paths()`, `ui_dir()`, `LIBRARY_NAME` |
| `color` | [src/color.rs](src/color.rs) | `#rrggbb` and `ACCENTS`; Slint helpers behind `runtime` |
| `tray` | [src/tray.rs](src/tray.rs) | `tray.bin` accent recolor; no feature flag |
| `window` | [src/window.rs](src/window.rs) | Feature `winit`: drag, resize, minimize, bring to front, Win32 handle |
| `windows` | [src/windows.rs](src/windows.rs) | Feature `windows`: no system backdrop (DWMSBT_NONE) and DWM corner preference, tray menu theme, DPI tray size, Windows dark preference. The 14px curve is Slint's. backdrop-blur is Skia only; the house feature set uses femtovg and does not paint that blur |
| `cino-ui-gallery` | [examples/gallery](examples/gallery) | Every component on one window |

`tools/make_icons.py` builds the `.ico` set and `tray.bin`. Screenshots live in `docs/screenshots/`.

### Component catalog

The table below lists every export of [ui/index.slint](ui/index.slint): 53 names. English one-liners:

| Name | File | Purpose |
|---|---|---|
| `Theme` | ui/theme.slint | Global: inputs `dark` and `accent`; every other color is derived |
| `Lang` | ui/lang.slint | Global: `Lang.t(vi, en)` picks the language |
| `Motion` | ui/motion.slint | Animation durations; `reduced` zeroes them |
| `InputModality` | ui/focus.slint | Keyboard versus pointer; Tab turns the ring on |
| `FocusRing` | ui/focus.slint | Focus ring only while navigating by keyboard |
| `Icons` | ui/icons.slint | Vector icon set on a 24-unit grid |
| `Icon` | ui/icons.slint | Draws one `IconData` in a given color |
| `IconData` | ui/icons.slint | Stroke and fill paths for one icon |
| `IconPart` | ui/icons.slint | One layer: stroke, fill, and ink |
| `IconPalette` | ui/icons.slint | Global inks for a multicolor glyph |
| `Switch` | ui/widgets.slint | Sliding switch |
| `GroupBox` | ui/widgets.slint | Grouped settings card |
| `RowSeparator` | ui/widgets.slint | Hairline between rows |
| `Row` | ui/widgets.slint | Title, subtitle, and trailing content |
| `ToggleRow` | ui/widgets.slint | Row with a switch |
| `Segmented` | ui/widgets.slint | One choice among a horizontal set |
| `PillButton` | ui/widgets.slint | Pill button; `primary` fills with the accent |
| `RadioRow` | ui/widgets.slint | Vertical single-choice row |
| `Swatch` | ui/widgets.slint | Accent color chip |
| `TextField` | ui/widgets.slint | Single-line text field |
| `ValueRow` | ui/widgets.slint | Clickable value row |
| `LinkRow` | ui/widgets.slint | Link row: logo, name, address |
| `PowerButton` | ui/widgets.slint | Large round power button; glows in the accent when on |
| `ScrollBar` | ui/widgets.slint | Thin scrollbar for a Flickable |
| `Badge` | ui/widgets.slint | Small pill label |
| `LinkText` | ui/widgets.slint | Accent-colored link text |
| `ProgressBar` | ui/widgets.slint | Determinate or indeterminate progress |
| `ProgressState` | ui/widgets.slint | normal, paused, error, indeterminate |
| `Sidebar` | ui/navigation.slint | Full-height sidebar |
| `SidebarBrand` | ui/navigation.slint | App name and mark at the top of the sidebar |
| `SidebarItem` | ui/navigation.slint | One sidebar entry |
| `Page` | ui/navigation.slint | Self-scrolling settings page |
| `CaptionButton` | ui/chrome.slint | Minimize or close button |
| `TitleBar` | ui/chrome.slint | Draggable title bar |
| `WindowShell` | ui/chrome.slint | Rounded, bordered window body |
| `ResizeEdge` | ui/chrome.slint | One edge of a frameless resize |
| `ResizeFrame` | ui/chrome.slint | All eight resize edges |
| `Dialog` | ui/dialogs.slint | In-window dialog; the last button is primary |
| `ListSheet` | ui/dialogs.slint | Sheet for editing a list of strings |
| `Flyout` | ui/dialogs.slint | Floating notice; Rust glue is not in the library yet |
| `DialogFrame` | ui/dialogs.slint | Three-zone frame: header, body, footer |
| `DialogHeader` | ui/dialogs.slint | Title and subtitle |
| `DialogBody` | ui/dialogs.slint | Scrolling body with a height cap |
| `DialogFooter` | ui/dialogs.slint | Hint stretches on the left, buttons sit on the right |
| `NoticeKind` | ui/dialogs.slint | info, success, warning, danger |
| `NoticeStrip` | ui/dialogs.slint | Token-colored notice strip |
| `CountdownPill` | ui/dialogs.slint | Presentational countdown; `expired` fires once |
| `PathPicker` | ui/dialogs.slint | Path field, tooltip, and recents |
| `ContextEntry` | ui/dialogs.slint | One menu row: key, label, enabled |
| `ContextMenu` | ui/dialogs.slint | In-window menu with a selected row |
| `AccentPicker` | ui/appearance.slint | Row of accent swatches |
| `AppearanceGroup` | ui/appearance.slint | Appearance group: dark, accent, language |
| `AccentLogo` | ui/logo.slint | Logo drawn from a path, ombre from the accent |

### How apps consume cino-ui

There is no Cargo dependency yet (deferred decision D2). Do not add cino-ui under `[dependencies]`, on crates.io or as a git dependency.

Vendor-sync model:

1. The app vendors a copy taken from this git repo.
2. A sync script copies the canonical tree into that copy. A hash gate classifies drift. Apps never edit the vendored copy silently. Documented extensions are promoted upstream, then synced back. See [CONTRIBUTING.md](CONTRIBUTING.md).
3. Import surface: `@cino-ui`. Re-export the globals so Rust can reach them: `export { Theme, Lang } from "@cino-ui";`.
4. `library_paths()` in [src/lib.rs](src/lib.rs) is the `build.rs` map: `@cino-ui` to `ui/index.slint`. Until D2, the app `build.rs` passes that same map to `with_library_paths`, pointed at the vendored `ui/index.slint`. The snippet in the Vietnamese section is that map.
5. Generated Rust is checked in and regenerated at merge (regen-at-merge). The checked-in file is what the consumer compiles.

Direct `.slint` compilation stays on edition 1.18. Edition 1.19 is an explicit opt-in, not the default. This repo's gallery calls `CompilerConfiguration::with_edition((1, 19))` on the gallery build path. A consumer that wants the same edition adds that call in its own `build.rs`. Leaving it out keeps edition 1.18. The call is the block under the Vietnamese vendor snippet.

### Two-way loop

Apps feed reusable work back here. Generalization rules, the required gallery cell, and the Rust characterization test are in [CONTRIBUTING.md](CONTRIBUTING.md).

### Dual host

Both hosts are private. Content is the same.

- GitHub origin: `https://github.com/iamcino/Cino-UI.git`
- GitLab mirror, remote `gitlab`: `https://gitlab.com/cino-group/cino-ui.git`

Clone either URL in the Vietnamese section. Every push goes to both remotes (`origin` and `gitlab`). Merge decisions are the owner's.

### Design principles

- Foundation, not a style law. Apps build their own screens on these components.
- Theme inputs are `dark` and `accent`. Everything else is derived.
- Vietnamese UI strings go through `Lang.t` with an English pair.
- Native Windows 11 only.
- No telemetry, no ads.

### License

[PolyForm Noncommercial License 1.0.0](LICENSE), Copyright (c) 2026 Cino. The LICENSE text is unmodified. Plain-language terms and the governing-law clause are in [NOTICE.md](NOTICE.md).

Anyone may use, copy, modify, and distribute cino-ui for noncommercial purposes. Commercial use (selling products or services that incorporate cino-ui, or offering cino-ui as part of a paid offering) requires the owner's prior written permission. The owner's own products (UDM, Yeager, EasyKey) are the owner's and are unrestricted.

The MIT to PolyForm Noncommercial change is effective with 0.2.0. The 0.1.0 baseline tag keeps its historical MIT text. Be Vietnam Pro in `ui/fonts/` stays under the SIL Open Font License 1.1 ([ui/fonts/OFL.txt](ui/fonts/OFL.txt)).
