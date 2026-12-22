<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="web/brand/cino-logo-dark.svg">
  <img src="web/brand/cino-logo-light.svg" width="72" alt="Cino">
</picture>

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

Bố cục dùng chung Cinder / Liquid Glass ở 0.9.0 - trang Appearance tối, sáng và Crystal sáng:

<img src="docs/screenshots/layout-parity/appearance-dark.png" width="520" alt="Gallery Appearance - bố cục dùng chung, chế độ tối">
<br>
<img src="docs/screenshots/layout-parity/appearance-light.png" width="520" alt="Gallery Appearance - bố cục dùng chung, chế độ sáng">
<br>
<img src="docs/screenshots/layout-parity/crystal-light.png" width="520" alt="Gallery Crystal - Liquid Glass, chế độ sáng">

Ảnh layout-parity chụp trên Linux bằng `GALLERY_SNAPSHOT` trên nền wallpaper tổng hợp (xem [ghi chú nguồn gốc](docs/screenshots/layout-parity/README.md)); toàn bộ ảnh gallery hiện hành nằm ở [docs/screenshots/](docs/screenshots/).

</div>

---

## cino-ui là gì

`cino-ui` là thư viện component Slint và bộ helper Rust đi kèm, được tách ra từ các ứng dụng Windows 11 thật của Cino (UDM và Yeager) để dùng chung giao diện, màu sắc, kiểu chữ, hộp thoại và khung cửa sổ không viền.

Thư viện được thiết kế theo hướng **nền móng, không phải luật kiểu**: ứng dụng tự dựng màn hình và luồng nghiệp vụ của mình trên các khối có sẵn, thay vì ép mọi app phải giống hệt nhau. Mọi chuỗi giao diện mặc định đều đi qua `Lang.t(vi, en)` với cặp tiếng Việt và tiếng Anh. Không telemetry, không quảng cáo, chỉ nhắm Windows 11 native.

## Bắt đầu

`cino-ui` đã phát hành trên crates.io (phiên bản hiện hành 0.15.2). Ứng dụng tiêu thụ khai báo dependency Cargo tới crate thay vì vendor code nguồn. UDM dùng ghim registry chính xác (`=x.y.z`) và không bao giờ vendor; Yeager dùng ghim registry tương tự và giữ một `[patch.crates-io]` tùy chọn tới commit đã kiểm thử trên main khi cần. Cách tích hợp hiện hành:

1. Thêm `cino-ui` vào `[dependencies]` trong `Cargo.toml` của ứng dụng (kèm feature phía Windows cần thiết).
2. Trong `build.rs` của ứng dụng, ánh xạ khóa thư viện `@cino-ui` tới `ui/index.slint` của crate qua `cino_ui::library_paths()` và `slint_build::CompilerConfiguration::with_library_paths`.
3. Trong `.slint` của ứng dụng, import qua `@cino-ui` và re-export các global để Rust gọi được.
4. Trong `main.rs`, gọi `let _kit = cino_ui::bootstrap!(ui, "ten-app");` ngay sau khi tạo cửa sổ. Lệnh này nạp lựa chọn giao diện đã lưu (chủ đề, tối/sáng, màu nhấn, kính, nền mờ, ngôn ngữ), theo cài đặt trợ năng của Windows (giảm trong suốt, tương phản cao, cỡ chữ), theo chế độ màu, ngôn ngữ và màu nhấn của Windows khi người dùng chọn "Tự động" (mặc định ở lần mở đầu) và lưu mỗi thay đổi người dùng làm trong `AppearanceGroup` vào `%APPDATA%\ten-app\appearance.ini`. `.slint` gốc cần `export { Theme, Lang, AppearanceEvents } from "@cino-ui";`. Khung cửa sổ và nền Mica/kính vẫn do app tự gọi (`windows::bind_frame`, `windows::set_window_backdrop`).

App mẫu nhỏ nhất ở [`examples/starter`](examples/starter): chép cả thư mục để bắt đầu app mới. Trước khi nâng phiên bản cino-ui, đọc [docs/UPGRADING.md](docs/UPGRADING.md) và chạy `python tools/upgrade_check.py <thư mục app>`.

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

Và đặt `default-font-family: Theme.font;` trên `Window` để toàn bộ giao diện dùng font **Inter** (4 trọng lượng 400/500/600/700, đã cắt gọn còn chữ Latin và tiếng Việt). Muốn font khác, import một gói trong `@cino-ui-fonts` (Be Vietnam Pro, IBM Plex Sans, Noto Sans, Lexend, Geist) rồi đặt `Theme.font`; xem [DESIGN.md mục 3](docs/DESIGN.md).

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

`Theme` (trong `ui/theme.slint`) nhận **mười ba đầu vào**: `family` (`int`, chỉ số trong `Theme.families`, mặc định `0` = **Cinder**), `dark` (`bool`, mặc định `true`), `accent` (`color`, mặc định `#0a7aff`); bốn đầu vào chỉ dùng cho Liquid Glass: `glass-opacity` (`float`, 0 đến 1, mặc định 0.45), `glass-style` (`int`, 0 = Thường, 1 = Trong, 2 = Pha lê; tiếng Anh Regular/Clear/Crystal), `glass-icon-style` (`int`, 0 = Line, 1 = Clear, 2 = Color, mặc định 1; xem [Biểu tượng](#biểu-tượng)), `reduced-transparency` (`bool`, theo cài đặt hiệu ứng trong suốt của Windows); và hai đầu vào cho tuỳ chọn Nền mờ dùng chung hai theme: `frosted` (`bool`, mặc định tắt) và `mica-active` (`bool`, app đặt khi Mica đã áp xong); ba đầu vào trợ năng `high-contrast`, `contrast-colors`, `text-scale` (xem bên dưới); và `font` (`string`, họ font, mặc định `"Inter"`). Mọi màu sắc, bo góc, cỡ chữ và line-height khác đều suy ra từ đó. Có hai theme: **Cinder** (bề mặt xám trung tính kiểu Windows 11, nền tối màu than) và **Liquid Glass** (bề mặt trong mờ có backdrop-blur, viền phản xạ Fresnel). `AppearanceGroup` có hàng "Chủ đề" để chọn theme (`show-family: false` để ẩn, `family-changed(int)` để lưu). Năm màu nhấn tuyển chọn (`Theme.accents`, khớp với `cino_ui::color::ACCENTS`) gồm `#0a7aff`, `#34c759`, `#ff9500`, `#ff375f`, `#af52de`. Xem thêm [docs/liquid-glass.md](docs/liquid-glass.md).

**Tương phản cao và cỡ chữ.** Ba đầu vào trợ năng theo cài đặt Windows: `high-contrast` (`bool`) và `contrast-colors` (struct `ContrastColors`: tám màu hệ thống `window`, `window-text`, `hotlight`, `gray-text`, `highlight`, `highlight-text`, `button-face`, `button-text`), và `text-scale` (`float`, 1.0 đến 2.25, "Cỡ chữ" trong Trợ năng). Khi `high-contrast` bật, kit chỉ vẽ bằng bảng màu hệ thống như WinUI: mọi bề mặt là `window`, chữ và viền là `window-text`, nút chính và công tắc bật là `highlight` dưới `highlight-text`, liên kết là `hotlight`, hover và mục chọn là viền `highlight`, biểu tượng một màu, không bóng, gradient hay trong suốt (cả Liquid Glass). `text-scale` nhân mọi token `fs-*`; control một dòng cao thêm `Theme.line-grow` để chữ không bị cắt. Trên Windows, đọc cả hai rồi đọc lại khi nhận `WM_SETTINGCHANGE`:

```rust
let theme = ui.global::<Theme>();
match cino_ui::windows::contrast_palette() {
    Some(p) => {
        theme.set_contrast_colors(cino_ui::contrast_colors!(ContrastColors, p));
        theme.set_high_contrast(true);
    }
    None => theme.set_high_contrast(false),
}
theme.set_text_scale(cino_ui::windows::text_scale_factor());
```

Struct `ContrastColors` có sẵn trong Rust khi app re-export `Theme`. `cino_ui::bootstrap!` (mục Bắt đầu) làm sẵn cả đoạn trên và đổi theo ngay khi Windows báo cài đặt thay đổi. `tools/contrast.py` kiểm hai bảng Aquatic (tối) và Desert (sáng) cho cả hai theme.

| Nhóm | Token | Cinder tối (`dark: true`) | Cinder sáng (`dark: false`) |
|---|---|---|---|
| Chữ | `label` | `#ffffff` | `#1b1b1b` |
| Chữ phụ | `label2` | `#ffffffc5` | `#0000009e` |
| Mực cấp ba (chevron, glyph phụ; không dùng cho chữ) | `label3` | `#ffffff8b` | `#00000080` |
| Nền nhấn (nút chính, công tắc bật, thanh trượt, tiến độ) | `accent-fill` | `#4caeff` | `#004ed0` |
| Chữ màu nhấn (liên kết, badge nhấn, delta) | `accent-text` | `#64c5ff` | `#0047c9` |
| Chữ và núm trên nền nhấn | `on-accent` / `knob-on` | `#000000` | `#ffffff` |
| Núm thanh trượt (có chấm `accent-fill`) | `slider-thumb` | `#454545` | `#ffffff` |
| Nền cửa sổ | `window-bg` | `#202020` | `#f3f3f3` |
| Nền thanh bên | `sidebar-bg` | `#1c1c1c` | `#f9f9f9` |
| Thẻ nhóm | `group` | `#2b2b2b` | `#ffffff` |
| Thẻ nhóm phụ | `group-alt` | `#323232` | `#f5f5f5` |
| Đường ngăn | `separator` | `#ffffff17` | `#00000017` |
| Nền công tắc tắt / viền | `control-off` / `control-off-ring` | `#3d3d3d` / `#8e8e93` | `#e5e5e5` / `#8e8e93` |
| Mục thanh bên chọn | `sidebar-sel` | `#ffffff1a` | `#0000000d` |
| Mục thanh bên khi rê chuột | `sidebar-hover` | `#ffffff0f` | `#00000008` |
| Lớp phủ / bóng | `scrim` / `shadow` | `#00000080` / `#00000040` | `#00000080` / `#00000040` |
| Trạng thái (nền) | `success` / `danger` / `warning` | `#34c759` / `#ff3b30` / `#ff9500` | `#34c759` / `#ff3b30` / `#ff9500` |
| Trạng thái (chữ, nhãn, thanh tiến độ) | `success-text` / `danger-text` / `warning-text` | `#5de879` / `#ff7d6a` / `#ffaa32` | `#006e00` / `#b40000` / `#943100` |
| Nút đóng | `close-hover` / `close-pressed` | `#c42b1c` / `#c83c31` | `#c42b1c` / `#c83c31` |
| Bo góc | `r-window` / `r-group` / `r-hero` / `r-popup` / `r-control` / `r-window-small` | `8px` / `12px` / `14px` / `12px` / `8px` / `4px` | như bản tối |
| Khoảng cách (lưới 4px) | `sp-1` / `sp-2` / `sp-3` / `sp-4` / `sp-6` / `sp-8` | `4` / `8` / `12` / `16` / `24` / `32px` | như bản tối |
| Cột nội dung tối đa | `content-max` | `760px` | `760px` |
| Kiểu chữ (thang Fluent 2, nhân `text-scale`) | `fs-title-large` / `fs-display` / `fs-subtitle` / `fs-page` / `fs-title` / `fs-body` / `fs-heading` / `fs-sub` / `fs-caption` | `40` / `28` / `20` / `20` / `18` / `14` / `14` / `12` / `12px` | như bản tối |
| Giãn dòng & font | `lh-title` / `lh-body` / `lh-sub` / `font` | `1.25` / `1.3` / `1.36` / `"Inter"` (đầu vào, đổi được) | như bản tối |
| Vòng focus | `focus-ring` | `#ffffff` | `#000000` |

Liquid Glass: `r-group` 16px, `r-hero` 18px, `r-control` 10px, `r-popup` 16px (r-window giữ 8px). Các token màu trong bảng trên áp dụng cho Cinder; Liquid Glass dùng màu trong suốt theo `glass-opacity`; xem [docs/liquid-glass.md](docs/liquid-glass.md).

Hai theme dùng **cùng một bố cục**: thanh bên là ô phẳng đầy chiều cao chạy lên tới mép trên, mục chọn là hình chữ nhật bo `r-control`, icon thanh bên nằm trong ô 22px nên chữ thẳng hàng ở cả hai theme. Đổi theme chỉ đổi bề mặt và màu, không đổi cấu trúc.

Token dùng cho hiển thị dữ liệu và mép thanh bên (đều suy ra, app không cần đặt):

| Token | Dùng cho | Cinder | Liquid Glass |
|---|---|---|---|
| `sidebar-edge` | Vạch 1px ở mép phải thanh bên | `transparent` | `separator` |
| `chart-track` | Rãnh cột của `MiniBarChart` | `control-off` | `#ffffff10` tối / `#0f172a0e` sáng |
| `chart-bar` | Cột thường (không nổi bật) của `MiniBarChart` | mực Cinder, alpha 0.133 tối / 0.11 sáng | `#ffffff22` tối / `#0f172a1c` sáng |
| `bead-highlight` / `bead-rim` | Điểm sáng và viền của giọt kính trên `ProgressBar` và `RingProgress` | `#ffffffd8` / `#ffffffcc` tối, `#fffffff2` sáng | như Cinder |

Đường ngăn (`separator`) của Liquid Glass đạt tối thiểu **1.3:1** trên thẻ ở mọi kiểu kính và mọi nền; `tools/contrast.py` kiểm tra ngưỡng này.

Độ tương phản của `label2` thấp nhất ở nền sáng là **6.03:1** trên `window-bg`. `label3` (sáng **4.0:1**) chỉ dùng cho chevron và glyph phụ, không dùng cho chữ; mọi chữ phụ dùng `label2`.

**Màu nhấn suy ra (cách của WinUI).** Màu nhấn người dùng chọn (`accent`) chỉ hiện nguyên trên ô chọn màu. Control dùng màu suy ra: giữ sắc và độ đậm (Oklch hue, chroma), chỉ dời độ sáng vào dải đạt WCAG AA. Chế độ sáng: `accent-fill` sẫm hơn (độ sáng Oklch tối đa 0.47) với chữ trắng; chế độ tối: `accent-fill` sáng hơn (tối thiểu 0.76) với chữ đen, như Windows 11. `accent-text` dùng 0.45 / 0.83; `success-text`, `warning-text`, `danger-text` dùng cùng quy tắc. Áp dụng cho mọi màu nhấn, kể cả màu app tự đặt. `tools/contrast.py` kiểm năm màu tuyển chọn ở mọi theme và quét mọi sắc độ Oklch.

**Liquid Glass và Nền mờ.** Bật Nền mờ (`frosted`), mọi chữ (chính, phụ, màu nhấn, trạng thái, badge, chữ trên nền cửa sổ) đạt 4.5:1 trên mọi hình nền ở cả ba kiểu kính, và mọi biên control đạt 3:1. Tắt Nền mờ, chữ chính và chữ phụ trên thẻ vẫn đạt (trừ chữ phụ ở Crystal); chữ màu và chữ đặt thẳng trên nền cửa sổ phụ thuộc hình nền. Nút chính, công tắc bật và chữ trên chúng là màu đặc nên đạt ở mọi trường hợp.

## Danh mục component

`ui/index.slint` export đầy đủ **80** thành phần, chia theo file nguồn và trang tương ứng trong `examples/gallery`:

### Global nền tảng (`theme.slint`, `lang.slint`, `motion.slint`, `focus.slint`)

| Tên | File | Công dụng | Trang gallery |
|---|---|---|---|
| `Theme` | `ui/theme.slint` | Global chứa các đầu vào theme (family, dark, accent, kính) và mọi token suy ra | Tất cả trang |
| `Lang` | `ui/lang.slint` | Global `Lang.t(vi, en)` chọn chuỗi theo `english` | Appearance |
| `Motion` | `ui/motion.slint` | Thời lượng animation (`none` 0ms, `fast` 90ms, `base` 160ms, `slow` 260ms); `reduced` đưa về 0ms | Probe (`--freeze`) |
| `InputModality` | `ui/focus.slint` | Theo dõi thao tác bàn phím hay chuột; Tab bật vòng focus | Probe `focus` |
| `FocusRing` | `ui/focus.slint` | Vòng focus chỉ hiện khi điều hướng bằng bàn phím; `returns-focus` + `note()` + `restore` cho control tự viết muốn nhận lại focus khi hộp thoại đóng (`FocusReturn`) | Probe `focus` |

### Điều khiển (`ui/widgets.slint`)

| Tên | Công dụng | Trang gallery |
|---|---|---|
| `Switch` | Công tắc trượt bật/tắt | Controls |
| `ThemeSwitch` | Công tắc Sáng/Tối có icon mặt trời và mặt trăng; `light-label`/`dark-label` mặc định "Sáng"/"Tối" theo `Lang`; trình đọc màn hình đọc "Chế độ tối" kèm giá trị hiện tại | Appearance (Liquid Glass) |
| `Slider` | Thanh trượt chọn giá trị trong khoảng `minimum`–`maximum`, bước `step`, callback `changed` | Appearance (Liquid Glass) |
| `GroupBox` | Thẻ nhóm cài đặt bo góc | Controls |
| `RowSeparator` | Vạch ngăn mảnh giữa các dòng | Controls |
| `ListRow` | Một dòng của danh sách phẳng (lượt tải, tệp, lịch sử): không thẻ riêng, vạch mảnh giữa các dòng, nền nhạt khi rê chuột hoặc chọn, vạch nhấn ngắn ở mép trái dòng đang chọn | Danh sách |
| `Row` | Dòng tiêu đề, phụ đề và nội dung đuôi | Controls |
| `ToggleRow` | Dòng có sẵn `Switch` | Controls |
| `Segmented` | Thanh chọn một trong nhiều lựa chọn ngang; `icons` thêm icon trước nhãn | Controls |
| `PillButton` | Nút viên; `primary` tô màu nhấn, hỗ trợ `loading` | Controls |
| `RadioRow` | Dòng lựa chọn dọc; `logo` thay tên bằng logo, `icon` đặt biểu tượng vuông trước tên | Lists |
| `Swatch` | Ô chọn màu nhấn | Appearance |
| `TextField` | Ô nhập văn bản một dòng; `label` là tên cho trình đọc màn hình (mặc định là `placeholder`) | Lists |
| `ValueRow` | Dòng hiển thị giá trị bấm được | Controls |
| `LinkRow` | Dòng liên kết gồm icon, tiêu đề, phụ đề | Controls |
| `PowerButton` | Nút nguồn tròn cỡ lớn, sáng màu nhấn khi bật | Controls |
| `ScrollBar` | Thanh cuộn mảnh cho `Flickable` | Lists / Page |
| `Badge` | Nhãn viên nhỏ; `tone` chọn màu theo token trạng thái; `icon` thêm icon 12px trước chữ | Controls |
| `BadgeTone` | Enum tông nhãn: `accent`, `success`, `warning`, `danger`, `neutral` | Controls |
| `StatTile` | Ô số liệu: một con số lớn và nhãn; `idle` làm mờ khi chưa có số. Kế thừa `GlassSurface` nên viền và bóng giống thẻ nhóm ở cả hai theme; `icon`, `note`, `value-color`, và `dense` cho ô nhỏ | Controls |
| `SummaryCard` | Thẻ tóm tắt bấm được: icon, tiêu đề, mô tả, nhãn trạng thái, mũi tên | Controls |
| `LinkText` | Chữ dạng liên kết theo màu nhấn | Controls |
| `ProgressBar` | Thanh tiến độ xác định hoặc không xác định; `glass-droplet` (mặc định bật ở Liquid Glass) gắn giọt kính ở đầu thanh; `bar-height` đổi độ dày | Probe `components` |
| `ProgressState` | Enum trạng thái: `normal`, `paused`, `error`, `indeterminate`, `success` | Probe `components` |
| `RingProgress` | Vòng tiến độ: `value` 0 đến 1, `center-text` ở giữa (mặc định phần trăm), `size`, `stroke-width`, `color`; `glass-droplet` như `ProgressBar` | Controls |
| `BarDatum` | Struct một cột: `label`, `value` (0 đến 1), `highlight` | Controls |
| `MiniBarChart` | Biểu đồ cột nhỏ từ `bars: [BarDatum]`; cột `highlight` tô màu nhấn. `title` là tên biểu đồ cho trình đọc màn hình (mặc định "Biểu đồ cột"), `value-texts` là chữ đọc cho từng cột (mặc định phần trăm) | Controls |

### Nhập liệu và hiển thị (`ui/controls.slint`, 0.12)

| Tên | Công dụng | Trang gallery |
|---|---|---|
| `Checkbox` | Hộp chọn có nhãn; `indeterminate` hiện gạch ngang (chọn một phần), lần bấm sau thành dấu tích; Space bật tắt | Nhập liệu |
| `ComboBox` | Danh sách thả xuống từ `model: [string]`; khi đóng, Lên/Xuống đổi ngay; Alt+Xuống, F4, Enter, Space mở danh sách; `current-index: -1` hiện `placeholder`; `label` là tên đọc | Nhập liệu |
| `SearchBox` | Ô tìm có kính lúp và nút xoá; Esc xoá chữ; `edited` chạy mỗi phím để lọc ngay | Nhập liệu |
| `NumberBox` | Ô số có nút tăng giảm; Lên/Xuống theo `step`, Page Up/Down gấp 10; chữ sai thì trả giá trị cũ, ngoài khoảng thì kẹp lại; `unit`, `decimals` | Nhập liệu |
| `TooltipBubble` | Hình dạng gợi ý theo kit, đặt trong phần tử `Tooltip` có sẵn của Slint | Nhập liệu |
| `Expander` | Thẻ có tiêu đề mở hoặc gập phần nội dung con | Nhập liệu |
| `SelectorBar` | Hàng tab trên cùng trang (bố cục 4); Trái/Phải đổi tab ngay, Home/End; hẹp thì cuộn ngang và giữ tab đang chọn trong khung | Bố cục |
| `Breadcrumb` | Đường dẫn "Dự án › Cino UI › Cài đặt"; bấm mục trước gọi `clicked(i)`, mục cuối là trang hiện tại | Nhập liệu |
| `CommandBar`, `CommandButton`, `CommandSeparator` | Hàng lệnh trên nội dung (bố cục 5); `show-label: false` chỉ hiện icon, tên thành gợi ý; `checked` cho nút bật tắt | Nhập liệu, Bố cục |
| `EmptyState` | Trạng thái rỗng (quy tắc 10): icon, một câu, một nút chính | Nhập liệu |
| `Skeleton` | Khối xám khi đang tải, nhấp nháy nhẹ trừ khi hệ thống giảm chuyển động | Nhập liệu |
| `Avatar` | Ảnh tròn, hoặc chữ viết tắt (`initials`) trên màu nhấn | Nhập liệu |

### Bảng dữ liệu (`ui/table.slint`, 0.13)

| Tên | Công dụng | Trang gallery |
|---|---|---|
| `DataTable`, `TableColumn`, `SortOrder` | Bảng chữ có hàng tiêu đề; cột rộng cố định hoặc chia phần còn lại, `end` căn phải; bấm tiêu đề gọi `sort-requested` để app sắp xếp; Lên/Xuống, Page Up/Down, Home/End chọn dòng, Enter hoặc bấm đúp gọi `row-activated`; `empty-text` khi rỗng | Danh sách |

### Khối bố cục (`ui/layouts.slint`, 0.12)

| Tên | Công dụng | Trang gallery |
|---|---|---|
| `SidePane` | Bảng thuộc tính bên phải (bố cục 5): nằm cạnh nội dung từ `dock-from` (1008px), hẹp hơn thì nổi lên trên có bóng; Esc hoặc nút đóng gọi `closed`; nội dung tự cuộn | Bố cục |
| `WizardSteps` | Tên bước, "Bước 2/4" và thanh chia đoạn dưới tiêu đề trình hướng dẫn (bố cục 6) | Bố cục |
| `ActionBar` | Thanh nút dưới cùng đứng yên: ghi chú trái, nút phải (Quay lại, Huỷ, rồi nút chính) | Bố cục |
| `CompactShell` | Tiện ích gọn hoặc bảng khay khoảng 320x480 (bố cục 7): đầu có tên và nút cài đặt, thân cuộn, dòng trạng thái dưới | Bố cục |

### Di động (`ui/mobile.slint`, `mobile-parts.slint`, `mobile-pages.slint`, 0.14.2)

| Tên | Công dụng | Trang gallery |
|---|---|---|
| `MobileShell`, `MobileBreakpoints` | Khung app điện thoại và máy tính bảng: thanh tab dưới 600px, rail từ 600px, rail mở từ 840px; nhận vùng an toàn, vuốt chuyển tab; `content-top`, `content-bottom` cho trang | Di động |
| `NavBar`, `NavDestination` | Thanh tab dưới đáy, 3-5 mục: dính đáy hoặc viên nang nổi (`floating`) thu nhỏ khi cuộn (`minimized`), nút tìm riêng (`show-search`), chấm hoặc số trên icon (`badge`), phím mũi tên | Di động |
| `NavRail` | Rail bên cạnh: thu gọn 96px hoặc mở 220px (nút menu), `Fab` tùy chọn | Di động |
| `TopAppBar` | Thanh tiêu đề 64px: nút quay lại, tiêu đề, nút thao tác; tiêu đề lớn gập lại theo `collapse` | Di động |
| `MobilePage` | Trang cuộn dưới `TopAppBar` có tiêu đề lớn; báo `scrolled-down` khi cuộn xuống; kéo xuống để làm mới (`refreshable`), nút trên thanh tiêu đề (`actions`) | Di động |
| `FloatingToolbar`, `ToolbarButton` | Thanh công cụ nổi dạng viên nang (thường hoặc `vibrant`), nút icon tròn 48px | Di động |
| `Fab` | Nút hành động nổi 56px; có `text` thì là nút mở rộng | Di động |
| `BottomSheet` | Tấm trượt từ dưới lên có thanh kéo: kéo xuống, chạm nền mờ hoặc Esc để đóng | Di động |
| `BackScope` | Nút Back của Android (và Esc): lớp đang mở đóng trước, rồi tới `back` của app, hết thì thoát app | App mẫu |
| `SubPage`, `ListDetail` | Trang con trượt vào từ phải (nút quay lại, vuốt phải, Back); danh sách + chi tiết: một trang trên điện thoại, hai khung từ 600px | Di động |
| `SearchView` | Tìm kiếm toàn màn hình: lịch sử, chip lọc, kết quả | Di động |
| `Onboarding`, `AuthPage`, `OtpField` | Giới thiệu lần đầu có chấm trang; trang đăng nhập; ô mã một lần 4-6 số, dán được cả mã | Di động |
| `NowBar` | Thanh nhỏ trên thanh tab cho việc đang chạy (tải, phát), có tiến độ và một nút | Di động |
| `CardGrid` | Lưới thẻ hoặc ảnh 2-4 cột theo bề rộng, nhấn giữ để chọn | Di động |
| `SwipeRow`, `Snackbar` | Dòng vuốt hai bên, nhấn giữ, chọn nhiều; thông báo ngắn có nút Hoàn tác | Di động |
| `FilterChips`, `ActionSheet` | Hàng chip lọc; bảng lệnh trượt từ dưới lên | Di động |
| `DatePicker`, `TimePicker`, `Calendar` | Lịch tháng (tuần từ thứ Hai, phím mũi tên, `minimum`/`maximum`); giờ phút 24 giờ | Di động |
| `Haptics` | Rung nhẹ khi vuốt, nhấn giữ; nối với `cino_ui::haptics::play` (feature `android`) | App mẫu |

### Hộp thoại và popup (`ui/dialogs.slint`)

| Tên | Công dụng | Trang gallery |
|---|---|---|
| `Dialog` | Hộp thoại modal trong cửa sổ; nút cuối là nút chính (đổi bằng `primary-index`), Esc chọn `cancel-index`, Tab không ra khỏi hộp thoại, đóng thì trả focus về nút đã mở (`return-focus`) | Dialogs |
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
| `ContextMenu` | Menu ngữ cảnh trong cửa sổ; mũi tên lên xuống vòng quanh, Esc gọi `dismissed()` | Probe `components` |
| `Toast` | Báo ngắn nổi, tự ẩn sau `duration` (mặc định 3 giây) | Dialogs |

### Khung cửa sổ (`ui/chrome.slint`)

| Tên | Công dụng | Trang gallery |
|---|---|---|
| `WindowFrame` | Struct trạng thái native dùng chung cho một cửa sổ (`active`, `maximized`, `hover-hit`, `pressed-hit`, `smooth`, kích thước tiêu đề/nút) | Tất cả trang / `bind_frame` |
| `CaptionButton` | Nút thu nhỏ, phóng to hoặc đóng cửa sổ | Probe `chrome` |
| `TitleBar` | Thanh tiêu đề kéo được qua `WindowMoveArea`; `title-parent` hiện tiêu đề trang con dạng "Chung › Giấy phép"; `icon` đặt icon app 16px trước tiêu đề canh trái (kiểu Windows 11) | Tất cả trang, Hộp thoại / Probe `chrome` |
| `AppLayout` | Bố cục cửa sổ: dải caption full-width trên cùng, nội dung bên dưới; `sidebar-width` tô màu thanh bên lên tới mép trên (chỉ là màu, dải vẫn kéo được); `title-alignment`, `title-inset`, `icon` chuyển cho `TitleBar` | Tất cả trang |
| `WindowShell` | Thân cửa sổ bo cung 8px, có viền | Tất cả trang / Probe `chrome` |
| `ResizeEdge` | Một cạnh đổi cỡ cửa sổ không viền | Probe `chrome` |
| `ResizeFrame` | Đủ 8 cạnh đổi cỡ quanh cửa sổ | Tất cả trang / Probe `chrome` |

### Điều hướng, giao diện và logo (`ui/navigation.slint`, `ui/appearance.slint`, `ui/logo.slint`)

| Tên | File | Công dụng | Trang gallery |
|---|---|---|---|
| `Sidebar` | `ui/navigation.slint` | Thanh bên đầy chiều cao, cùng bố cục ở cả hai theme (Liquid Glass dùng nền kính trong và thêm vạch `sidebar-edge`); tự giãn hết chiều cao cửa sổ, các mục xếp từ trên xuống | Tất cả trang |
| `SidebarBrand` | `ui/navigation.slint` | Tên và dấu ứng dụng trên đầu thanh bên | Tất cả trang |
| `SidebarSection` | `ui/navigation.slint` | Nhãn nhóm nhỏ chia các mục thanh bên | Tất cả trang |
| `SidebarItem` | `ui/navigation.slint` | Một mục điều hướng trên thanh bên; `dot` hiện chấm trạng thái; `indicator` thêm vạch nhấn ngắn ở mục đang chọn (dùng cho thanh trang Cài đặt); `compact` chỉ hiện icon (thanh icon 48px), `selected-icon` là bản Filled khi chọn; `badge` hiện số đếm ở cuối dòng; `has-focus` báo dòng đang giữ focus | Tất cả trang, Danh sách |
| `Page` | `ui/navigation.slint` | Trang nội dung tự cuộn; `title` đặt tiêu đề trang khi cửa sổ không có hàng tiêu đề hợp nhất, `description` đặt câu mô tả đầu trang, cột rộng tối đa `content-max` và canh giữa | Tất cả trang |
| `NavigationView` | `ui/navigation.slint` | Khung điều hướng tự đổi theo bề rộng cửa sổ: thanh 220px có nhãn từ 1008px, thanh icon 48px từ 641px, nút menu khi hẹp hơn; mục cuối (`footer-items`) ghim dưới cùng; `pane-width` để tô dải tiêu đề. Xem [docs/layouts.md](docs/layouts.md) | Bố cục |
| `NavItem` | `ui/navigation.slint` | Struct một mục: `text`, `icon`, `selected-icon` (bản Filled khi chọn), `dot`, `section` | Bố cục |
| `NavPaneMode` | `ui/navigation.slint` | Enum: `auto`, `expanded`, `compact`, `minimal` | Bố cục |
| `Breakpoints` | `ui/navigation.slint` | Global điểm ngắt Fluent (641px, 1008px), `size-class(w)`, `columns(...)` và `cell-width(...)` cho lưới thẻ | Bố cục |
| `Splitter` | `ui/navigation.slint` | Thanh kéo đổi cỡ khung, giữ trong `minimum`/`maximum`; mũi tên, Home/End | Bố cục |
| `Pane` | `ui/navigation.slint` | Một khung (danh sách, chi tiết) có hàng tiêu đề và mũi tên quay lại khi cửa sổ hẹp | Bố cục |
| `PageHeader` | `ui/navigation.slint` | Đầu trang cố định: tiêu đề, breadcrumb (`parent`), mô tả, nút hành động canh phải; `inset: false` bỏ lề khi nằm trong cột đã có lề | Bố cục |
| `AccentPicker` | `ui/appearance.slint` | Hàng ô chọn màu nhấn; có ô "Tự động" khi biết màu nhấn của hệ thống | Appearance |
| `AppearanceGroup` | `ui/appearance.slint` | Nhóm Giao diện: chủ đề, kiểu kính, kiểu biểu tượng và độ đục (khi Liquid Glass), nền mờ (`show-frosted`), chế độ màu, màu nhấn, ngôn ngữ (mỗi mục có "Tự động" khi app cho kit biết giá trị của hệ thống, `bootstrap!` tự làm trên Windows) | Appearance |
| `AccentLogo` | `ui/logo.slint` | Logo vẽ từ SVG path, tô ombre từ màu nhấn, ô nền theo theme: than ở Cinder tối, sáng ở chế độ sáng (đầu ombre đổi sang mực tối `tip-light`), ô kính ở Liquid Glass, một màu ở tương phản cao; `follow-theme: false` giữ kiểu than cũ | Thanh bên gallery, Biểu tượng |
| `GlassSurface` | `ui/glass.slint` | Bề mặt dùng chung cho thẻ: ở Liquid Glass làm mờ nền phía sau, có viền phản quang và vòng bóng trên nền sáng; ở Cinder là thẻ đặc. `GroupBox`, `StatTile`, `SummaryCard` đều dựng trên nó | Controls |
| `SmoothRect` | `ui/smooth.slint` | Hình tròn, viên thuốc hoặc chữ nhật bo góc có mép mịn trên mọi renderer: vẽ mép bằng gradient thay vì đường path, nên FemtoVG ở 125-200% không còn răng cưa. `fill`, `stroke`/`stroke-width` (màu đặc), `rim-stops`/`rim-width` (viền gradient cho bằng điểm dừng màu `RimGradient`, vẽ mịn; `rim` kiểu brush cũ vẫn chạy nhưng vẽ như viền thường), `radius`, `shadow-*`. Các control, thẻ và hộp thoại của kit đều dùng nó | Controls |

## Biểu tượng

`ui/icons.slint` định nghĩa hệ thống icon trên lưới **24x24** với 5 export: `Cino`, `Icon`, `IconData`, `IconPart`, `IconPalette`.

**Icon giao diện một màu (từ 0.11): global `Fluent`** (`ui/fluent.slint`). 58 icon của [Fluent UI System Icons](https://github.com/microsoft/fluentui-system-icons) (Microsoft, giấy phép MIT, `ui/glyphs/fluent/LICENSE`), mỗi icon có bản Regular (`Fluent.home`) và Filled (`Fluent.home-filled`), vẽ một đường path trên lưới 20 đơn vị bằng `Icon.color`. Vì vậy chúng theo theme, màu nhấn và tương phản cao, và không có ô kính ở Liquid Glass. Dùng cho điều hướng, nút và control; bản Filled cho mục đang chọn (`NavItem.selected-icon`, `SidebarItem.selected-icon`). Các control của kit (mũi tên ở `ValueRow`, `LinkRow`, nút đóng của `ListSheet` và `NoticeStrip`, `PathPicker`, nút menu và quay lại của `NavigationView`) đã dùng bộ này. Danh sách nằm trong `ui/glyphs/fluent/icons.txt`; `tools/fluent_icons.py --package <thư mục gói @fluentui/svg-icons>` sinh lại file, và `--list <danh sách của app> --out <file>` sinh một file chỉ chứa icon app dùng. Gói ảnh màu `Icons` bên dưới vẫn giữ, dùng cho ô danh mục.

**Hai bộ riêng trong `Cino`:** tải về, danh mục và loại tệp (`all-downloads`, `active-downloads`, `unfinished`, `failed`, `all-categories`, `custom-category`, `documents`, `music`, `videos`, `images`, `archives`, `programs`, `disk-images`, `other`), làm cho UDM và dùng được cho mọi app quản lý tệp hoặc extension trình duyệt; và logo trình duyệt (`chrome`, `firefox`). Logo trình duyệt là thương hiệu của Google và Mozilla: chỉ dùng để báo app hoặc extension chạy được với trình duyệt đó, đặt cạnh tên trình duyệt, giữ nguyên màu và hình (không nhuộm, kéo giãn hay sửa), không dùng làm icon của app, theo hướng dẫn thương hiệu của Google (Chrome) và Mozilla (Firefox).

- **Icon vector một màu (legacy)**: dùng `stroke` và tuỳ chọn `fill` trong `IconData` (`parts` rỗng, `uses-asset: false`), vẽ bằng `Path` với `stroke-width: 1.4px` và đầu nét bo tròn, nhận màu qua `Icon.color`.
- **Icon nhiều lớp (`IconPart`)**: để `parts` chứa danh sách `{ stroke, fill, ink }`, lấy màu từ `IconPalette` (tự thích ứng `Theme.dark`). `IconPalette.slate` là màu xám xanh trung tính cho icon tiện ích hoặc chung chung; để dành tím (`violet`) cho logo và số ít icon thật sự cần, để một trang nhiều icon không ngả hết về tím.
- **Glyph ảnh (`uses-asset: true`)**: đọc ảnh từ `ui/glyphs/` (40 tệp PNG 96x96 và 9 glyph SVG mà `icons.slint` dùng; `widgets.slint` dùng thêm 2, và `ui/glyphs/sources/` giữ 15 SVG nguồn). Các icon điều hướng và thanh bên (`pack-*`, `settings`, `theme`) là SVG: Slint vẽ SVG đúng kích thước hiển thị nên mép mượt, không răng cưa ở mọi mức thu phóng; PNG 96px khi thu nhỏ còn 18px bằng trình vẽ phần mềm sẽ bị răng cưa. Các tên `udm-*` đã được đổi thành tên chuẩn (`settings`, `info-filled`, `check-circle`, `sync`, `chevron-right-filled`, `add-circle`), không còn bí danh, theo [tài liệu đóng băng tên](docs/naming-freeze.md).

Ở Liquid Glass, `Theme.glass-icon-style` chọn cách vẽ icon nhiều lớp và glyph ảnh (Cinder không đổi):

- `0` **Line**: icon nét, không có ô nền.
- `1` **Clear** (mặc định): icon nằm trên ô kính mờ, các lớp `IconPart` in nổi trên ô.
- `2` **Color**: icon dùng glyph ảnh màu trên ô kính.

`AppearanceGroup` có hàng "Kiểu biểu tượng" cho tuỳ chọn này; lưu lựa chọn qua `glass-icon-style-changed(int)`.

Để thêm một glyph mới: vẽ trên lưới 24x24 (hoặc xuất PNG sắc nét vào `ui/glyphs/`), khai báo `out property <IconData>` trong `Cino`, và đưa vào trang Biểu tượng của `examples/gallery/ui/gallery.slint` (và `probes.slint` nếu cần).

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

- Chế độ gallery tương tác đầy đủ: `cargo run -p cino-ui-gallery -- --gallery [--page controls|lists|dialogs|icons|appearance|sheet|dialog]`. Bật Liquid Glass: `GALLERY_GLASS=1`, `GALLERY_GLASS_STYLE=clear`, `SLINT_BACKEND=winit-skia`. Xem [docs/liquid-glass.md](docs/liquid-glass.md) mục 5.
- Thêm `--snapshot` để chụp ảnh renderer (không dùng cho ảnh release); trên Windows `--out` chụp OS mặc định.
- Thêm `--close-hover`, `--pointer` cho ảnh có trạng thái hover/con trỏ.
- Thêm `--capture-os` để ép chụp cửa sổ qua `tools/os_capture.py` trên Windows.
- Chạy tự kiểm tra từ CLI: `--selftest dlg` hoặc `--selftest focus`.
- Biến môi trường: `GALLERY_GLASS` (bật kính), `GALLERY_GLASS_STYLE` (regular/clear/crystal hoặc 0/1/2), `GALLERY_GLASS_OPACITY` (0..1), `GALLERY_LIGHT` (chế độ sáng), `GALLERY_EN` (tiếng Anh), `GALLERY_ACCENT` (màu nhấn), `GALLERY_PAGE` (số 0..4), `GALLERY_DIALOG`, `GALLERY_SHEET`.

## Câu hỏi thường gặp

**`cino-ui` được phân phối thế nào?**
Crate đã phát hành trên crates.io (phiên bản hiện hành 0.15.2) và ứng dụng tiêu thụ UDM, Yeager đều khai báo dependency Cargo ở đó: UDM ghim chính xác `=x.y.z` và không vendor, Yeager ghim tương tự kèm một `[patch.crates-io]` tùy chọn tới commit main đã kiểm thử. `build.rs` trỏ `with_library_paths` tới `ui/index.slint` của crate qua `cino_ui::library_paths()`. Vendor-sync với `KIT-VERSION` là quy trình legacy cho bản sao được vendor hóa.

**Khung cửa sổ và khay hệ thống hoạt động thế nào?**
Kit tự vẽ toàn bộ khung cửa sổ theo hướng Yeager (không dùng khung cửa sổ gốc của Windows): `src/windows.rs` giữ `WS_OVERLAPPEDWINDOW` và thu hồi toàn bộ `WM_NCCALCSIZE` làm vùng client, còn `WindowShell`, `TitleBar` và `CaptionButton` vẽ nền đặc `Theme.window-bg` với cung bo 8px (`Theme.r-window`, hoặc `Theme.r-window-small` 4px). Các góc được cắt bằng window region native (`CreateRoundRectRgn` + `SetWindowRgn`, bán kính 8 DIP theo DPI) kèm hit-test thật (`WM_NCHITTEST`: kéo tiêu đề, thu nhỏ, phóng to, đóng, cạnh/góc đổi cỡ và vùng loại trừ `exclusions`) nên **Snap** và **Snap Layouts** trên nút phóng to vẫn hoạt động tự nhiên như cửa sổ Windows gốc. `CornerMode::Auto` giao góc cho DWM trên Windows 11 có GPU thật (góc mịn, có bóng). `FrameConfig.backdrop` mặc định `None`; Liquid Glass dùng `ClearGlass` cùng `Smooth` hoặc `Auto`. Thay backdrop lúc chạy bằng `set_window_backdrop`. Khay hệ thống vẫn dùng icon vẽ riêng (`cino_ui::tray::TrayArt` tô `tray.bin` theo màu nhấn, `windows::tray_icon_size`, `windows::set_menu_theme`).

**Renderer nào dựng hình, `femtovg`, `skia` hay `software`?**
App tiêu thụ tự chọn: feature `winit` không kéo theo renderer nào, app bật một trong ba feature passthrough của kit: `renderer-femtovg`, `renderer-software`, hoặc `renderer-skia`. Liquid Glass làm mờ trong app chỉ với Skia (`SLINT_BACKEND=winit-skia`); với femtovg nền DWM vẫn trong và mờ, thẻ không mờ phần tử phía sau. Đợt spike đo gallery `femtovg` 12.52 MB, bản software nhẹ hơn 5.3%. Vết cắt góc là window region ở tầng OS nên giống hệt trên cả hai renderer (đã xác nhận trên máy desktop thật: legs tối+sáng 15/15, bảng góc 4/4). Gallery của repo chạy cả `renderer-femtovg` và `renderer-skia` để trình diễn đầy đủ hiệu ứng kính.

**Khi nào nên bật edition 1.19?**
Biên dịch `.slint` trực tiếp mặc định giữ edition 1.18. Chỉ thêm `.with_edition((1, 19))` vào `CompilerConfiguration` nếu ứng dụng của bạn chủ động nâng cùng gallery.

**Nên dùng hồ sơ release nào để giảm dung lượng?**
Dùng khối `[profile.release]` trong `Cargo.toml` ở gốc repo (`opt-level = "z"`, `lto = true`, `codegen-units = 1`, `strip = true`): gallery đo được từ 20.17 MB (A) xuống 9.80 MB exe (C, giảm 51%). Số đo đủ bốn biến thể A/B/C/D và đánh đổi (build lâu hơn, `opt-z` đổi tốc độ lấy dung lượng, giữ `panic` unwind) nằm ở [mục 9 tài liệu thiết kế](docs/DESIGN.md).

## Dành cho lập trình viên

Tích hợp khung cửa sổ kit trên Windows (`src/windows.rs`):

- Gọi `windows::apply_frame_when_ready(&ui, FrameConfig { radius: ui.global::<Theme>().get_r_window() as i32, ..Default::default() })` sau `show()`, hoặc dùng `windows::bind_frame(&ui, config, ...)` để đồng bộ `WindowFrame` (trạng thái `active`, `maximized`, `hover-hit`, `pressed-hit`, `smooth`).
- Giữ khớp `TitleBar.show-maximize`, cờ `minimize`/`maximize`, `WindowShell.radius` (8 DIP từ `Theme.r-window` hoặc 4 DIP từ `Theme.r-window-small`), và khai báo các vùng tương tác trên thanh tiêu đề vào `FrameConfig.exclusions` (pixel logic).
- Liquid Glass: `corners: CornerMode::Auto`, `backdrop: BackdropMode::ClearGlass` (dùng `None` khi `should_reduce_transparency()`), đặt `Theme.reduced-transparency` theo cùng hàm; đổi theme lúc chạy bằng `set_window_backdrop`.
- Trợ năng: đặt `Theme.high-contrast`, `Theme.contrast-colors` theo `contrast_palette()` và `Theme.text-scale` theo `text_scale_factor()` (xem mục Tương phản cao và cỡ chữ trong [Giao diện và token](#giao-diện-và-token)).

Kiểm tra nhanh từ gốc repo:

```bash
cargo test --lib --no-default-features
cargo check --all-features # bao gồm renderer-skia và glass-optics; Skia build lâu, cần toolchain C++
cargo build -p cino-ui-gallery
cargo test --workspace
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

- Font **Inter** trong `ui/fonts/`: [SIL Open Font License 1.1](ui/fonts/OFL.txt). Các gói font tuỳ chọn trong `ui/fonts/<tên>/` cũng theo SIL OFL 1.1, mỗi gói kèm `OFL.txt` của nó.
- Icon **Fluent UI System Icons** (`ui/fluent.slint`): giấy phép MIT của Microsoft, [ui/glyphs/fluent/LICENSE](ui/glyphs/fluent/LICENSE).
- Dựng trên [Slint](https://slint.dev) `1.19.1` (`compat-1-2`).

