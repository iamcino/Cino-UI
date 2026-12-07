# Tài liệu thiết kế cino-ui

**Tiếng Việt** · [English](DESIGN.en.md)

> `Cargo.toml`: `cino-ui` `0.2.0` (`v0.2.0`). Slint `1.19.1` (`compat-1-2`). Windows 11 native.

Tài liệu này giải thích các quyết định thiết kế của `cino-ui`: mô hình token, thang chữ, lưới icon, quy tắc khung cửa sổ, điều hướng thời lượng animation, đóng băng tên, và quy ước tích hợp. Cách dùng nằm ở [README](../README.md), cách build và chạy cổng kiểm tra nằm ở [BUILD](BUILD.md).

## 1. Nguyên tắc

- **Nền móng, không phải luật kiểu**: `cino-ui` cung cấp token, control, hộp thoại và khung cửa sổ. Ứng dụng tự dựng màn hình nghiệp vụ, chữ riêng và logic riêng trên nền đó.
- **Vòng hai chiều**: thành phần dùng lại được từ ứng dụng (UDM, Yeager, hoặc app mới) được tổng quát hoá và đưa ngược về `cino-ui` qua `sync_vendor.py --promote`, thay vì giữ bản fork âm thầm ở phía app.
- **Đơn giản và nhất quán**: chỉ hai đầu vào giao diện (`dark` và `accent`), mọi chuỗi mặc định đi qua `Lang.t(vi, en)`, không telemetry, không quảng cáo.

## 2. Mô hình token

`Theme` (`ui/theme.slint`) chỉ nhận đúng hai đầu vào:

- `in-out property <bool> dark: true;`
- `in-out property <color> accent: #0a7aff;`

Mọi token màu, bo góc, cỡ chữ và line-height còn lại đều là `out property` suy ra từ `dark` và `accent`. Khi cần màu mới cho component dùng chung, thêm một `out property` vào `ui/theme.slint`, không thêm đầu vào thứ ba và không hard-code mã màu trong component.

- **Bảng màu nhấn tuyển chọn (`Theme.accents`)**: `#0a7aff`, `#34c759`, `#ff9500`, `#ff375f`, `#af52de` (khớp với `cino_ui::color::ACCENTS`).
- **Ba token có kênh alpha**: `label2` (`#ebebf5a6` tối / `#3c3c43c7` sáng), `sidebar-bg` (`#26262899` tối / `#f6f6f8cc` sáng), và `scrim` (`#00000080`). Mọi thay đổi trên ba token này cần kiểm tra tương phản qua `tools/contrast.py` và đối chiếu ảnh trên cả hai backend (`femtovg` và `software`).
- **Vòng focus (`focus-ring` và `FocusRing`)**: `focus-ring` là `#ffffff` ở chế độ tối và `#000000` ở chế độ sáng để đạt ngưỡng `3:1` trên cả nền accent lẫn các bề mặt `window-bg`, `group`, `group-alt`. Với hai màu nhấn sáng hơn (`#34c759` và `#ff9500`) ở chế độ tối, `FocusRing` vẽ thêm một viền trong `#000000` (2px) để giữ tách bạch. Vòng focus chỉ hiện khi `InputModality.keyboard` bật (nhấn Tab) và tự ẩn khi có thao tác chuột.

## 3. Thang chữ

`ui/index.slint` nạp sẵn hai trọng lượng của **Be Vietnam Pro** (`BeVietnamPro-Regular.ttf` và `BeVietnamPro-SemiBold.ttf`, giấy phép SIL OFL 1.1).

| Token | Giá trị | Ghi chú |
|---|---|---|
| `font` | `"Be Vietnam Pro"` | Đặt `default-font-family: Theme.font;` ở `Window` |
| `fs-title` | `15px` | Tiêu đề hộp thoại / mục lớn |
| `fs-body` | `13px` | Chữ nội dung chuẩn |
| `fs-sub` | `11.5px` | Chữ phụ (giữ nguyên 11.5px) |
| `lh-title` / `lh-body` / `lh-sub` | `1.21` | Hệ số line-height tính từ `usWinAscent` (`1526 / 1265 = 1.21`) để dấu tiếng Việt chồng tầng không bị cắt mép |

## 4. Lưới icon 24 đơn vị

`ui/icons.slint` quy chuẩn icon trên lưới **24x24** với 5 export: `Icons`, `Icon`, `IconData`, `IconPart`, `IconPalette`.

- **Legacy vector (`parts` rỗng, `uses-asset: false`)**: vẽ `stroke` (mặc định `stroke-width: 1.4px`, `round` cap/join) và `fill` tuỳ chọn bằng `Icon.color`.
- **Nhiều màu (`parts` không rỗng)**: vẽ từng `IconPart` từ sau ra trước (`fill` rồi `stroke`), mỗi lớp lấy màu từ `IconPalette` (tự đổi theo `Theme.dark`, không nhận `Icon.color`).
- **Glyph PNG (`uses-asset: true`)**: hiển thị ảnh từ `ui/glyphs/` (`image-fit: contain`), mờ `opacity: 0.45` khi `enabled: false`. Các tên `udm-*` được giữ tới `0.3.0`.

## 5. Quy tắc khung cửa sổ (Chrome)

Cửa sổ không viền dùng `WindowShell`, `TitleBar`, `CaptionButton`, `ResizeEdge` và `ResizeFrame` trong `ui/chrome.slint`, kết hợp helper Rust trong `src/window.rs` (feature `winit`) và `src/windows.rs` (feature `windows`).

- **Cung bo 14px**: `WindowShell` đặt `border-radius: root.maximized ? 0px : Theme.r-window` (`14px`) với `clip: true` để hover của nút đóng (`CaptionButton`) được cắt gọn theo cung bo và 4 tam giác góc ngoài vẫn trong suốt.
- **Tắt Mica (`DWMSBT_NONE`)**: `cino_ui::windows::apply_chrome` giữ `DWMWCP_ROUND` (giúp thumbnail trên taskbar giữ đúng dáng) nhưng đặt `DWMWA_SYSTEMBACKDROP_TYPE = DWMSBT_NONE`. Nếu bật Mica của DWM, nền Mica sẽ vẽ tràn ra các tam giác góc ngoài cung 14px của Slint. Ngoài ra, bộ feature mặc định của house dùng renderer `femtovg`, còn `backdrop-blur` chỉ hỗ trợ trên Skia.
- **Thanh tiêu đề**: `TitleBar` dùng `WindowMoveArea` phủ toàn bộ thanh tiêu đề để kéo cửa sổ native (hỗ trợ Snap Layouts), trong khi `CaptionButton` con vẫn nhận click bình thường.

## 6. Điều hướng thời lượng chuyển động (`Motion`)

Mọi `animate ... { duration: ...; }` trong `ui/` đều đọc thời lượng từ global `Motion` (`ui/motion.slint`), không viết cứng hằng số thời gian trong widget:

| Thuộc tính | Giá trị khi `reduced: false` | Giá trị khi `reduced: true` |
|---|---|---|
| `Motion.none` | `0ms` | `0ms` |
| `Motion.fast` | `90ms` | `0ms` |
| `Motion.base` | `160ms` | `0ms` |
| `Motion.slow` | `260ms` | `0ms` |

`Motion.reduced` là `in-out property <bool>` (mặc định `false`). Khi cờ này bật (ví dụ khi Windows yêu cầu giảm chuyển động hoặc khi chạy gallery probe với `--freeze`), mọi thời lượng chuyển động về `0ms`. Các giá trị nội dung như đếm ngược hay chấm loading không đi qua `Motion`.

## 7. Tóm tắt đóng băng tên (`naming-freeze`)

Chi tiết đầy đủ nằm tại [naming-freeze.md](naming-freeze.md). Các điểm chốt cho nhánh `0.2.0`:

- Khóa thư viện: `@cino-ui`.
- Global của kit giữ nguyên tên trần: `Theme`, `Lang`, `Icons`, `Motion` (không đổi thành `CinoTheme`).
- Token dùng kebab-case chuẩn (`window-bg`, `group`, `group-alt`, `label`, `label2`, ...).
- Tên glyph `udm-*` giữ nguyên cho tới `0.3.0`.
- Tệp ghim `KIT-VERSION` gồm đúng 5 dòng UTF-8 LF (`kit-version`, `commit`, `manifest-sha256`, `slint`, `edition`).

## 8. Quy ước tích hợp phía ứng dụng

- Trong `build.rs`, ánh xạ khóa `"cino-ui"` tới `ui/index.slint` bằng `with_library_paths(...)`.
- Trong file `.slint` chính của app:
  - Import từ `"@cino-ui"`, không import tương đối các file như `"theme.slint"`, `"lang.slint"`, `"widgets.slint"` (bị cổng `G5` chặn).
  - Re-export global để Rust gọi được: `export { Theme, Lang } from "@cino-ui";` (thêm `InputModality`, `Motion` nếu app điều khiển từ Rust).
  - Không khai báo đè `export global Theme` hay các component chuẩn của kit (bị cổng `G2` chặn).
  - Đặt `default-font-family: Theme.font;` trên `Window`.
- Biên dịch `.slint` trực tiếp giữ mặc định **edition 1.18**; chỉ bật **edition 1.19** khi app chủ động gọi `.with_edition((1, 19))`.
