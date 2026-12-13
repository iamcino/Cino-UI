<div align="center">

<img src="ui/glyphs/grid.png" width="72" alt="cino-ui">

# cino-ui

Hệ thiết kế Slint dùng chung cho các ứng dụng Windows 11 của Cino, hỗ trợ tiếng Việt và tiếng Anh.

**Tiếng Việt** · [English](README.en.md)

[![Phiên bản](https://img.shields.io/crates/v/cino-ui)](https://crates.io/crates/cino-ui)
[![Slint](https://img.shields.io/badge/Slint-1.19.1-0a7aff)](https://slint.dev)
[![Giấy phép: PolyForm Noncommercial 1.0.0](https://img.shields.io/badge/license-PolyForm%20Noncommercial%201.0.0-lightgrey)](LICENSE)
![Nền tảng](https://img.shields.io/badge/platform-Windows%2011-0078D4)

[GitHub](https://github.com/iamcino/Cino-UI) · [GitLab](https://gitlab.com/cino-group/cino-ui) · [Có gì mới](CHANGELOG.md) · [Báo lỗi](https://github.com/iamcino/Cino-UI/issues)

<img src="docs/screenshots/yeager-dark.png" width="520" alt="Yeager - ứng dụng mạng chạy trên cino-ui, chế độ tối">
<br>
<img src="docs/screenshots/udm-dark.png" width="520" alt="UDM - ứng dụng tải xuống chạy trên cino-ui, chế độ tối">
<br>
<img src="docs/screenshots/yeager-light.png" width="520" alt="Yeager - ứng dụng mạng chạy trên cino-ui, chế độ sáng">
<br>
<img src="docs/screenshots/udm-light.png" width="520" alt="UDM - ứng dụng tải xuống chạy trên cino-ui, chế độ sáng">

Các sản phẩm thật xây dựng trên cino-ui: Yeager và UDM, chế độ tối và sáng. Ảnh gallery của bộ kit vẫn nằm ở `docs/screenshots/` cho các trang tài liệu component.

</div>

---

## cino-ui là gì

`cino-ui` là thư viện component Slint và bộ helper Rust đi kèm, được tách ra từ các ứng dụng Windows 11 thật của Cino (UDM và Yeager) để dùng chung giao diện, màu sắc, kiểu chữ, hộp thoại và khung cửa sổ không viền.

Thư viện được thiết kế theo hướng **nền móng, không phải luật kiểu**: ứng dụng tự dựng màn hình và luồng nghiệp vụ của mình trên các khối có sẵn, thay vì ép mọi app phải giống hệt nhau. Mọi chuỗi giao diện mặc định đều đi qua `Lang.t(vi, en)` với cặp tiếng Việt và tiếng Anh. Không telemetry, không quảng cáo, chỉ nhắm Windows 11 native.

## Bắt đầu

`cino-ui` đã phát hành trên crates.io (phiên bản hiện hành 0.4.7). Ứng dụng tiêu thụ khai báo dependency Cargo tới crate thay vì vendor code nguồn. UDM dùng ghim registry chính xác (`=0.4.6`) và không bao giờ vendor; Yeager dùng ghim registry tương tự và giữ một `[patch.crates-io]` tùy chọn tới commit đã kiểm thử trên main khi cần. Cách tích hợp hiện hành:

1. Thêm `cino-ui` vào `[dependencies]` trong `Cargo.toml` của ứng dụng (kèm feature phía Windows cần thiết).
2. Trong `build.rs` của ứng dụng, ánh xạ khóa thư viện `@cino-ui` tới `ui/index.slint` của crate qua `cino_ui::library_paths()` và `slint_build::CompilerConfiguration::with_library_paths`.
3. Trong `.slint` của ứng dụng, import qua `@cino-ui` và re-export các global để Rust gọi được.

Mô hình vendor-sync cũ (chép cây canonical kèm `KIT-VERSION` và `upstream-files.sha256`) vẫn giữ làm quy trình legacy cho bản sao được vendor hóa; ứng dụng mới nên dùng crates.io.

Ví dụ thực tế từ `examples/gallery/build.rs` (công cụ `cino_ui::library_paths()` trả về cùng ánh xạ `"cino-ui" -> ui/index.slint`):

```rust
fn main() {
    let config = slint_build::CompilerConfiguration::new()
        .with_library_paths(cino_ui::library_paths())
        .with_edition((1, 19));
    slint_build::compile_with_config("ui/gallery.slint", config)
        .expect("Slint UI failed to compile");
}
```

Với bản sao vendor legacy (ứng dụng không dùng Cargo dependency trực tiếp), truyền trực tiếp `HashMap` trỏ tới bản vendor (ví dụ chưa biên dịch riêng ngoài gallery - UNTESTED):

```rust
// UNTESTED: ví dụ tối thiểu cho app dùng bản vendor, chưa biên dịch độc lập
use std::collections::HashMap;
use std::path::PathBuf;

let vendor = PathBuf::from("vendor/cino-ui");
let config = slint_build::CompilerConfiguration::new()
    .with_library_paths(HashMap::from([(
        "cino-ui".into(),
        vendor.join("ui/index.slint"),
    )]));
slint_build::compile_with_config("ui/app.slint", config).expect("slint");
```

Lưu ý về Slint edition: biên dịch `.slint` trực tiếp mặc định dùng **edition 1.18** (như ghi trong `KIT-VERSION`). Edition **1.19** là tuỳ chọn tường minh qua `.with_edition((1, 19))`, đã được kiểm chứng trên `examples/gallery`.

Trong `.slint` đầu vào của ứng dụng (lấy từ `examples/gallery/ui/gallery.slint`):

```slint
import { Theme, Lang, Switch, Sidebar, Page } from "@cino-ui";
export { Theme, Lang, InputModality, Motion } from "@cino-ui";
```

Và đặt `default-font-family: Theme.font;` trên `Window` để toàn bộ giao diện dùng font **Be Vietnam Pro**.

### Ghim phiên bản (`KIT-VERSION`) và đồng bộ hai chiều (`sync_vendor.py`)

`KIT-VERSION` trong ứng dụng tiêu thụ có đúng 5 dòng UTF-8 (LF), ghi rõ `kit-version`, `commit`, `manifest-sha256`, `slint`, và `edition`. Thư viện chỉ giữ mẫu kiểm thử tại `tools/testdata/KIT-VERSION.specimen`, không phải tệp ghim phiên bản hiện hành.

Công cụ `tools/sync_vendor.py` đồng bộ giữa cây canonical và bản vendor theo từng chiều một, từ chối ghi đè nếu phát hiện chỉnh sửa xung đột (mã thoát `1`):

- Đẩy cập nhật từ thư viện sang ứng dụng:

```bash
python tools/sync_vendor.py --to vendor --canonical <canon-root> --downstream <vendor-root> --manifest <vendor-root>/upstream-files.sha256
```

- Đẩy phần mở rộng đã tổng quát hoá từ ứng dụng ngược về thư viện:

```bash
python tools/sync_vendor.py --promote --canonical <canon-root> --downstream <vendor-root> --manifest <vendor-root>/upstream-files.sha256
```

- Khôi phục đúng byte từ một git tag:

```bash
python tools/sync_vendor.py --tag v0.2.0 --repo <canon-root> --downstream <vendor-root> --manifest <vendor-root>/upstream-files.sha256
```

Thêm `--dry-run` để xem trước danh sách file sẽ chép mà không ghi xuống đĩa.

## Giao diện và token

`Theme` (trong `ui/theme.slint`) chỉ nhận **hai đầu vào**: `dark` (`bool`, mặc định `true`) và `accent` (`color`, mặc định `#0a7aff`). Mọi màu sắc, bo góc, cỡ chữ và line-height khác đều suy ra từ hai biến này. Năm màu nhấn tuyển chọn (`Theme.accents`, khớp với `cino_ui::color::ACCENTS`) gồm `#0a7aff`, `#34c759`, `#ff9500`, `#ff375f`, `#af52de`.

| Nhóm | Token | Giá trị tối (`dark: true`) | Giá trị sáng (`dark: false`) |
|---|---|---|---|
| Chữ | `label` | `#f5f5f7` | `#1d1d1f` |
| Chữ phụ | `label2` | `#ebebf5a6` | `#3c3c43c7` |
| Chữ trên nền nhấn | `on-accent` | `#ffffff` | `#ffffff` |
| Nền cửa sổ | `window-bg` | `#1c1c1e` | `#ececf0` |
| Nền thanh bên | `sidebar-bg` | `#26262899` | `#f6f6f8cc` |
| Thẻ nhóm | `group` | `#2c2c2e` | `#ffffff` |
| Thẻ nhóm phụ | `group-alt` | `#3a3a3c` | `#f2f2f5` |
| Đường ngăn | `separator` | `#ffffff14` | `#0000000d` |
| Nền công tắc tắt | `control-off` | `#48484a` | `#e3e3e8` |
| Mục thanh bên chọn | `sidebar-sel` | `#ffffff1a` | `#0000000d` |
| Lớp phủ / bóng | `scrim` / `shadow` | `#00000080` / `#00000040` | `#00000080` / `#00000040` |
| Trạng thái | `success` / `danger` / `warning` | `#34c759` / `#ff3b30` / `#ff9500` | `#34c759` / `#ff3b30` / `#ff9500` |
| Nút đóng | `close-hover` / `close-pressed` | `#e81123` / `#c42b1c` | `#e81123` / `#c42b1c` |
| Bo góc | `r-window` / `r-group` / `r-popup` / `r-control` | `8px` / `10px` / `11px` / `7px` | `8px` / `10px` / `11px` / `7px` |
| Kiểu chữ | `fs-title` / `fs-body` / `fs-sub` | `15px` / `13px` / `11.5px` | `15px` / `13px` / `11.5px` |
| Giãn dòng & font | `lh-title` / `lh-body` / `lh-sub` / `font` | `1.21` / `"Be Vietnam Pro"` | `1.21` / `"Be Vietnam Pro"` |
| Vòng focus | `focus-ring` | `#ffffff` | `#000000` |

Độ tương phản của `label` và `label2` trên cả 4 bề mặt (`window-bg`, `sidebar-bg`, `group`, `group-alt`) được kiểm tra tự động bằng `tools/contrast.py` theo chuẩn WCAG AA (`>= 4.5`). Điểm thấp nhất của `label2` ở chế độ sáng là `5.06` trên `window-bg`.

## Danh mục component

`ui/index.slint` export đầy đủ **56** thành phần, chia theo file nguồn và trang tương ứng trong `examples/gallery`:

### Global nền tảng (`theme.slint`, `lang.slint`, `motion.slint`, `focus.slint`)

| Tên | File | Công dụng | Trang gallery |
|---|---|---|---|
| `Theme` | `ui/theme.slint` | Global giữ `dark`, `accent` và toàn bộ token suy ra | Tất cả trang |
| `Lang` | `ui/lang.slint` | Global `Lang.t(vi, en)` chọn chuỗi theo `english` | Appearance |
| `Motion` | `ui/motion.slint` | Thời lượng animation (`none` 0ms, `fast` 90ms, `base` 160ms, `slow` 260ms); `reduced` đưa về 0ms | Probe (`--freeze`) |
| `InputModality` | `ui/focus.slint` | Theo dõi thao tác bàn phím hay chuột; Tab bật vòng focus | Probe `focus` |
| `FocusRing` | `ui/focus.slint` | Vòng focus chỉ hiện khi điều hướng bằng bàn phím | Probe `focus` |

### Điều khiển (`ui/widgets.slint`)

| Tên | Công dụng | Trang gallery |
|---|---|---|
| `Switch` | Công tắc trượt bật/tắt | Controls |
| `GroupBox` | Thẻ nhóm cài đặt bo góc | Controls |
| `RowSeparator` | Vạch ngăn mảnh giữa các dòng | Controls |
| `Row` | Dòng tiêu đề, phụ đề và nội dung đuôi | Controls |
| `ToggleRow` | Dòng có sẵn `Switch` | Controls |
| `Segmented` | Thanh chọn một trong nhiều lựa chọn ngang | Controls |
| `PillButton` | Nút viên; `primary` tô màu nhấn, hỗ trợ `loading` | Controls |
| `RadioRow` | Dòng lựa chọn dọc | Lists |
| `Swatch` | Ô chọn màu nhấn | Appearance |
| `TextField` | Ô nhập văn bản một dòng | Lists |
| `ValueRow` | Dòng hiển thị giá trị bấm được | Controls |
| `LinkRow` | Dòng liên kết gồm icon, tiêu đề, phụ đề | Controls |
| `PowerButton` | Nút nguồn tròn cỡ lớn, sáng màu nhấn khi bật | Controls |
| `ScrollBar` | Thanh cuộn mảnh cho `Flickable` | Lists / Page |
| `Badge` | Nhãn viên nhỏ | Controls |
| `LinkText` | Chữ dạng liên kết theo màu nhấn | Controls |
| `ProgressBar` | Thanh tiến độ xác định hoặc không xác định | Probe `components` |
| `ProgressState` | Enum trạng thái: `normal`, `paused`, `error`, `indeterminate` | Probe `components` |

### Hộp thoại và popup (`ui/dialogs.slint`)

| Tên | Công dụng | Trang gallery |
|---|---|---|
| `Dialog` | Hộp thoại modal trong cửa sổ; nút cuối là nút chính | Dialogs |
| `ListSheet` | Bảng chỉnh sửa danh sách chuỗi | Lists / Dialogs |
| `Flyout` | Thông báo nổi trong cửa sổ (phần Rust chưa nằm trong thư viện) | Dialogs |
| `DialogFrame` | Khung ba vùng: đầu, thân, chân | Probe `components` |
| `DialogHeader` | Tiêu đề và phụ đề hộp thoại | Probe `components` |
| `DialogBody` | Thân hộp thoại tự cuộn, có trần chiều cao | Probe `components` |
| `DialogFooter` | Chân hộp thoại: gợi ý giãn trái, nút nằm phải | Probe `components` |
| `NoticeKind` | Enum mức thông báo: `info`, `success`, `warning`, `danger` | Probe `components` |
| `NoticeStrip` | Dải thông báo theo token màu | Probe `components` |
| `CountdownPill` | Nhãn đếm ngược; callback `expired` bắn một lần khi chạm 0 | Probe `components` |
| `PathPicker` | Ô chọn đường dẫn kèm tooltip và danh sách gần đây | Probe `components` |
| `ContextEntry` | Struct một dòng menu: `key`, `label`, `enabled` | Probe `components` |
| `ContextMenu` | Menu ngữ cảnh trong cửa sổ | Probe `components` |

### Khung cửa sổ (`ui/chrome.slint`)

| Tên | Công dụng | Trang gallery |
|---|---|---|
| `WindowFrame` | Struct trạng thái native dùng chung cho một cửa sổ (`active`, `maximized`, `hover-hit`, `pressed-hit`, kích thước tiêu đề/nút) | Tất cả trang / `bind_frame` |
| `CaptionButton` | Nút thu nhỏ, phóng to hoặc đóng cửa sổ | Probe `chrome` |
| `TitleBar` | Thanh tiêu đề kéo được qua `WindowMoveArea` | Tất cả trang / Probe `chrome` |
| `AppLayout` | Bố cục cửa sổ: dải caption full-width trên cùng, nội dung bên dưới | Tất cả trang |
| `WindowShell` | Thân cửa sổ bo cung 8px, có viền | Tất cả trang / Probe `chrome` |
| `ResizeEdge` | Một cạnh đổi cỡ cửa sổ không viền | Probe `chrome` |
| `ResizeFrame` | Đủ 8 cạnh đổi cỡ quanh cửa sổ | Tất cả trang / Probe `chrome` |

### Điều hướng, giao diện và logo (`ui/navigation.slint`, `ui/appearance.slint`, `ui/logo.slint`)

| Tên | File | Công dụng | Trang gallery |
|---|---|---|---|
| `Sidebar` | `ui/navigation.slint` | Thanh bên đầy chiều cao | Tất cả trang |
| `SidebarBrand` | `ui/navigation.slint` | Tên và dấu ứng dụng trên đầu thanh bên | Tất cả trang |
| `SidebarItem` | `ui/navigation.slint` | Một mục điều hướng trên thanh bên | Tất cả trang |
| `Page` | `ui/navigation.slint` | Trang nội dung tự cuộn | Tất cả trang |
| `AccentPicker` | `ui/appearance.slint` | Hàng ô chọn màu nhấn | Appearance |
| `AppearanceGroup` | `ui/appearance.slint` | Nhóm cài đặt tối/sáng, màu nhấn, ngôn ngữ | Appearance |
| `AccentLogo` | `ui/logo.slint` | Logo vẽ từ SVG path, tô ombre từ màu nhấn | Thanh bên gallery |

## Biểu tượng

`ui/icons.slint` định nghĩa hệ thống icon trên lưới **24x24** với 5 export: `Icons`, `Icon`, `IconData`, `IconPart`, `IconPalette`.

- **Icon vector một màu (legacy)**: dùng `stroke` và tuỳ chọn `fill` trong `IconData` (`parts` rỗng, `uses-asset: false`), vẽ bằng `Path` với `stroke-width: 1.4px` và đầu nét bo tròn, nhận màu qua `Icon.color`.
- **Icon nhiều lớp (`IconPart`)**: để `parts` chứa danh sách `{ stroke, fill, ink }`, lấy màu từ `IconPalette` (tự thích ứng `Theme.dark`).
- **Glyph PNG (`uses-asset: true`)**: đọc ảnh từ `ui/glyphs/` (39 tệp PNG 96x96 trong repo hiện tại). Các tên `udm-*` đã được đổi thành tên chuẩn (`settings`, `info-filled`, `check-circle`, `sync`, `chevron-right-filled`, `add-circle`), không còn bí danh, theo [tài liệu đóng băng tên](docs/naming-freeze.md).

Để thêm một glyph mới: vẽ trên lưới 24x24 (hoặc xuất PNG sắc nét vào `ui/glyphs/`), khai báo `out property <IconData>` trong `Icons`, và đưa vào trang `Icons` của `examples/gallery/ui/gallery.slint` (và `probes.slint` nếu cần).

## Gallery

Chạy ứng dụng gallery tương tác với 5 trang (**Điều khiển**, **Danh sách**, **Hộp thoại**, **Biểu tượng**, **Giao diện**):

```bash
cargo run -p cino-ui-gallery
```

Gallery cũng cung cấp chế độ chụp ảnh và tự kiểm tra (probe) ở `examples/gallery/src/main.rs`:

- Các trang probe (`--page`): `chrome`, `contrast`, `vi-stress`, `focus`, `components`, `icons`.
- Chụp ảnh tĩnh kích thước `1280x800`, đóng băng animation (`--freeze`):

```bash
cargo run -p cino-ui-gallery -- --page chrome --theme dark --lang en --size 1280x800 --freeze --out shot.png
```

- Thêm `--capture-os` để ép chụp cửa sổ qua `tools/os_capture.py` trên Windows.
- Chạy tự kiểm tra từ CLI: `--selftest dlg` hoặc `--selftest focus`.

## Câu hỏi thường gặp

**`cino-ui` được phân phối thế nào?**
Crate đã phát hành trên crates.io (phiên bản hiện hành 0.4.7) và ứng dụng tiêu thụ UDM, Yeager đều khai báo dependency Cargo ở đó: UDM ghim chính xác `=0.4.6` và không vendor, Yeager ghim tương tự kèm một `[patch.crates-io]` tùy chọn tới commit main đã kiểm thử. `build.rs` trỏ `with_library_paths` tới `ui/index.slint` của crate qua `cino_ui::library_paths()`. Vendor-sync với `KIT-VERSION` là quy trình legacy cho bản sao được vendor hóa.

**Khung cửa sổ và khay hệ thống hoạt động thế nào ở bản 0.4.7?**
Kit tự vẽ toàn bộ khung cửa sổ theo hướng Yeager (không dùng khung cửa sổ gốc của Windows): `src/windows.rs` giữ `WS_OVERLAPPEDWINDOW` và thu hồi toàn bộ `WM_NCCALCSIZE` làm vùng client, còn `WindowShell`, `TitleBar` và `CaptionButton` vẽ nền đặc `Theme.window-bg` với cung bo 8px (`Theme.r-window`, hoặc `Theme.r-window-small` 4px). Các góc được cắt bằng window region native (`CreateRoundRectRgn` + `SetWindowRgn`, bán kính 8 DIP theo DPI) kèm hit-test thật (`WM_NCHITTEST`: kéo tiêu đề, thu nhỏ, phóng to, đóng, cạnh/góc đổi cỡ và vùng loại trừ `exclusions`) nên **Snap** và **Snap Layouts** trên nút phóng to vẫn hoạt động tự nhiên như cửa sổ Windows gốc. Do dùng window region, cửa sổ không có bóng đổ DWM (viền 1px `Theme.separator` giữ mép) và `DWMSBT_NONE` tắt Mica để không tràn qua vết cắt góc. Khay hệ thống vẫn dùng icon vẽ riêng (`cino_ui::tray::TrayArt` tô `tray.bin` theo màu nhấn, `windows::tray_icon_size`, `windows::set_menu_theme`).

**Renderer nào dựng hình, `femtovg` hay `software`?**
App tiêu thụ tự chọn: feature `winit` không kéo theo renderer nào, app bật một trong hai feature passthrough của kit là `renderer-femtovg` hoặc `renderer-software`. Đợt spike đo gallery `femtovg` 12.52 MB, bản software nhẹ hơn 5.3%. Vết cắt góc là window region ở tầng OS nên giống hệt trên cả hai renderer (đã xác nhận trên máy desktop thật: legs tối+sáng 15/15, bảng góc 4/4). Gallery của repo giữ dựng hình `femtovg` bằng cách bật `renderer-femtovg` của kit.

**Khi nào nên bật edition 1.19?**
Biên dịch `.slint` trực tiếp mặc định giữ edition 1.18. Chỉ thêm `.with_edition((1, 19))` vào `CompilerConfiguration` nếu ứng dụng của bạn chủ động nâng cùng gallery.

**Nên dùng hồ sơ release nào để giảm dung lượng?**
Dùng khối `[profile.release]` trong `Cargo.toml` ở gốc repo (`opt-level = "z"`, `lto = true`, `codegen-units = 1`, `strip = true`): gallery đo được từ 20.17 MB (A) xuống 9.80 MB exe (C, giảm 51%). Số đo đủ bốn biến thể A/B/C/D và đánh đổi (build lâu hơn, `opt-z` đổi tốc độ lấy dung lượng, giữ `panic` unwind) nằm ở [mục 9 tài liệu thiết kế](docs/DESIGN.md).

## Dành cho lập trình viên

Tích hợp khung cửa sổ kit trên Windows (`src/windows.rs`):

- Gọi `windows::apply_frame_when_ready(&ui, FrameConfig { radius: ui.global::<Theme>().get_r_window() as i32, ..Default::default() })` sau `show()`, hoặc dùng `windows::bind_frame(&ui, config, ...)` để đồng bộ `WindowFrame` (trạng thái `active`, `maximized`, `hover-hit`, `pressed-hit`).
- Giữ khớp `TitleBar.show-maximize`, cờ `minimize`/`maximize`, `WindowShell.radius` (8 DIP từ `Theme.r-window` hoặc 4 DIP từ `Theme.r-window-small`), và khai báo các vùng tương tác trên thanh tiêu đề vào `FrameConfig.exclusions` (pixel logic).

Kiểm tra nhanh từ gốc repo:

```bash
cargo test --lib --no-default-features
cargo check --all-features
cargo build -p cino-ui-gallery
```

Các cổng kiểm tra Python (chỉ dùng thư viện chuẩn):

- Cổng G1-G5 cho merge và CI: `python tools/gate_check.py --selftest`
- Kiểm tra độ lệch 3 chiều (`udm` và `yeager`): `python tools/drift_check.py --selftest`
- Kiểm tra độ tương phản token (`label`, `label2`): `python tools/contrast.py --theme ui/theme.slint`
- Kiểm tra định dạng `KIT-VERSION`: `python tools/kit_version.py --selftest`

Tài liệu chi tiết:

- [Hướng dẫn build và kiểm tra](docs/BUILD.md)
- [Tài liệu thiết kế](docs/DESIGN.md)
- [Mục lục tài liệu](docs/README.md)
- [Hướng dẫn đóng góp](CONTRIBUTING.md)

## Giấy phép và ghi công

Copyright (c) 2026 Cino.

`cino-ui` được cấp phép theo [PolyForm Noncommercial License 1.0.0](LICENSE) (có hiệu lực từ phiên bản `0.2.0`; tag baseline `0.1.0` giữ nguyên văn bản MIT lịch sử). Bản diễn giải ngắn gọn và điều khoản luật điều chỉnh nằm tại [NOTICE.md](NOTICE.md).

- Font **Be Vietnam Pro** trong `ui/fonts/`: [SIL Open Font License 1.1](ui/fonts/OFL.txt).
- Dựng trên [Slint](https://slint.dev) `1.19.1` (`compat-1-2`).

