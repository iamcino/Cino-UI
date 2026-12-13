# Changelog

Tất cả các thay đổi đáng chú ý của dự án được ghi lại trong tệp này.

Định dạng theo [Keep a Changelog](https://keepachangelog.com/en/1.1.0/). Theo [SemVer](https://semver.org/lang/vi/): đổi tên/xóa component hoặc thuộc tính, đổi ý nghĩa token = tăng số giữa khi còn 0.x (0.1 -> 0.2), số đầu từ 1.0 trở đi. Thêm mới = tăng số cuối.

## [Unreleased]

## [0.4.9] - 2026-12-14

### Added

- Bố cục cửa sổ `AppLayout`: dải caption (`TitleBar`) chiếm toàn bộ chiều ngang trên cùng, vùng nội dung (menu, thanh bên, thanh công cụ) nằm bên dưới dải caption, kèm hằng hợp đồng `cino_ui::layout::CAPTION_STRIP_HEIGHT` (44) và kiểm tra bố cục gallery.
- `AppLayout` window layout: the caption strip (`TitleBar`) spans the full width on top and the content row (menu, sidebar, toolbars) sits below the strip, with the `cino_ui::layout::CAPTION_STRIP_HEIGHT` (44) contract constant and a gallery layout test.

## [0.4.8] - 2026-12-13

### Added

- Ba biểu tượng màu mới cho nút Settings: `check-updates` (Check for Updates), `drop-target` (Open Drop Target), `instruction` (Instruction); hình Fluent gốc ở revision đã ghim, gradient hai mực theo bảng màu sẵn có (xanh dương, tím, hổ phách), PNG 96px, dùng chung cho cả bản tối và bản sáng.
- Three new colored icons for the Settings buttons: `check-updates` (Check for Updates), `drop-target` (Open Drop Target), `instruction` (Instruction), drawn from genuine Fluent geometry at the pinned revision with two-ink palette gradients (blue, violet, amber) as 96px PNGs shared by the dark and light themes.

## [0.4.7] - 2026-12-12

### Fixed

- TextField forwards accessible-label to inner text input (placeholder fallback), so UIA/AccessKit names the editable element instead of leaving it unnamed.

## [0.4.6] - 2026-12-12

### Fixed

- Nút thu nhỏ trên thanh tiêu đề tùy chỉnh nay thu nhỏ cửa sổ xuống thanh tác vụ; thả chuột ngoài nút hoặc hủy thao tác sẽ không thu nhỏ cửa sổ.
- The minimize button on custom title bars now minimizes the window to the taskbar; releasing outside the button or cancelling the press leaves the window unchanged.

## [0.4.4] - 2026-12-11

### Fixed

- Phân loại hit-test khung cửa sổ theo tọa độ window rect thay vì client rect: viền resize vô hình của DWM làm lệch điểm góc SE vào vùng nút đóng và điểm caption xuống dưới dải caption.

## [0.4.3] - 2026-12-11

### Fixed

- Khôi phục DWM non-client rendering (`DWMNCRP_ENABLED`): bản 0.4.2 tắt NC rendering để bỏ bóng ngoài, nhưng đó là nghi phạm chính khiến kéo cạnh và phóng to cửa sổ không hoạt động; phép đo bóng trước đó không hợp lệ nên bóng ngoài có thể quay lại cho tới khi có phép đo đúng.

## [0.4.1] - 2026-12-11

### Fixed

- Nút phóng to trên thanh tiêu đề tùy chỉnh nay nhận click đúng: bấm nút phóng to sẽ phóng to hoặc khôi phục cửa sổ như mong đợi.

## [0.4.0] - 2026-12-10

### Added

- Các thành phần khung cửa sổ dùng chung trạng thái native để đồng bộ nút phóng to, màu tiêu đề khi mất focus và bán kính bo góc; ứng dụng nối một thuộc tính `WindowFrame` với `windows::bind_frame`.

- Khung cửa sổ Windows dùng hit-test native cho kéo, đổi cỡ và các nút tiêu đề; gallery có nút phóng to hỗ trợ Snap Layouts. Hỗ trợ bán kính nhỏ 4 DIP và bán kính tùy chọn; trạng thái bo góc tách riêng cho từng cửa sổ, không phụ thuộc kết quả thiết lập DWM.

- CI chạy selftest cho mọi công cụ cổng của kit trước khi kiểm tra: công cụ hỏng thì cổng báo đỏ thay vì cho qua.

- Cổng kiểm tra tính năng phụ thuộc bị cấm (`tools/feature_check.py` + `tools/forbidden-features.toml`) chạy trong CI: bản dựng của kit không còn kéo theo feature bị cấm của thư viện phụ thuộc.

- Bộ phát hiện shadow (`tools/shadow_check.py`): bắt các bản sao Slint cục bộ trong app tiêu thụ khi chúng lệch khỏi kit.

- Ảnh mẫu trong `docs/screenshots/` có tệp provenance đi kèm (`*.png.json`) ghi commit, phiên bản kit và hash của ảnh; cổng độ tươi trong CI đỏ khi giao diện đã đổi mà ảnh chưa chụp lại.

### Changed

- Cổng drift của kit tự kiểm chứng trong CI và fail-closed: drift không còn qua được khi cổng tự hỏng. Danh sách ngoại lệ drift của Yeager đã gỡ bỏ, chế độ kiểm tra Yeager chuyển sang chặn cứng.

- Chụp lại toàn bộ 13 ảnh mẫu từ bản dựng gallery 0.4.0 (sáng + tối, khung 880x620, riêng ảnh cửa sổ nhỏ giữ 700x500); provenance của từng ảnh ghi phiên bản 0.4.0 và commit phát hành.

## [0.3.2] - 2026-12-09
### Added

- Hai feature passthrough chọn renderer: `renderer-femtovg` (`slint/renderer-femtovg`) và `renderer-software` (`slint/renderer-software`). Gallery giữ nguyên dựng hình `femtovg` bằng cách bật `renderer-femtovg` của kit.

### Fixed

- Feature `winit` không còn ép `slint/renderer-femtovg`: app tiêu thụ (gói SIZE của Yeager) đổi được sang renderer software. Renderer là lựa chọn của app.

## [0.3.1] - 2026-12-09

### Added

- Ba biểu tượng màu mới cho thanh điều hướng: `pack-shield` (Engine), `pack-bolt` (TCP), `pack-globe` (DNS); hình lấy từ Fluent gốc đã ghim, tô gradient hai màu theo bảng màu sẵn có (xanh lá, hổ phách, xanh dương). Các biểu tượng nét `shield`, `bolt`, `globe` giữ nguyên cho chỗ dùng nội tuyến.

## [0.3.0] - 2026-12-08

### Added

- Bốn icon pack mới cho sidebar (`lists`, `dialogs`, `shapes`, `theme`): hình Fluent gốc ở revision đã ghim, phủ gradient hai mực theo hue, PNG 96px.

### Changed

- Đổi tên `udm-*` sang tên chuẩn, không giữ alias: `settings`, `info-filled`, `check-circle`, `sync`, `chevron-right-filled`, `add-circle`. Sidebar dùng pack, nét mảnh chỉ còn là bộ inline utility.

- Tên hiển thị gallery: `Cino UI gallery` và `Cino UI`; ảnh chụp `controls-dark.png` và `controls-light-en.png` mới cho README.
### Fixed

- Sửa lỗi góc cửa sổ trên máy có GPU: `apply_chrome_when_ready()` thử lại bounded sau frame đầu để region không bao giờ mất vì HWND lên chậm, region dựng từ visible bounds (`DWMWA_EXTENDED_FRAME_BOUNDS`) nên cung luôn khớp góc nhìn thấy.

- Sửa khung cửa sổ frameless: Windows không còn vẽ lại thanh caption gốc lên caption tùy chỉnh, và vùng client khớp toàn bộ cửa sổ cả khi phóng to (chặn `WM_NCPAINT`, `WM_NCACTIVATE`, `WM_NCUAHDRAWCAPTION`, `WM_NCUAHDRAWFRAME`; xử lý `WM_NCCALCSIZE` khi `wparam = 0`).

## [0.2.2] - 2026-12-08

### Added

- Phát hành trên crates.io với trusted publishing qua GitHub Actions.

### Fixed

- Trang crates.io hiển thị đúng hình ảnh và badge phiên bản nhờ bổ sung metadata repository và badge động.

## [0.2.1] - 2026-12-08

Bản tiếp theo chưa định số hiệu. 0.2.0 đã gắn tag `v0.2.0` ngày 2026-12-07.

### Added

- Thêm `select_backend()` (corner preference ngay khi tạo HWND) và `apply_chrome_when_ready()` (gắn chrome khi HWND đã có); `apply_chrome` cũ vẫn gọi được như trước.

### Changed

- Khung cửa sổ: góc bo 8px bằng window region native (`CreateRoundRectRgn` + `SetWindowRgn`, bán kính 8 DIP nhân theo DPI), thay cung Slint 14px; `Theme.r-window` còn `8px`. Không bóng DWM theo thiết kế, mép cắt răng cưa khoảng 1px. Chi tiết ở `docs/DESIGN.md` mục 5.

## [0.2.0] - 2026-12-07

Tương thích: Slint 1.19.1, feature `compat-1-2`. Edition 1.18 là mặc định khi biên dịch `.slint` trực tiếp. Edition 1.19 là opt-in (`CompilerConfiguration::with_edition((1, 19))`), gallery của repo này đã bật. Không đổi dependency Cargo (D2 vẫn hoãn).

### Added

- `Motion`: mọi `duration` trong `ui/` đi qua global này. `reduced` đưa fast/base/slow về 0ms. Phần phát hiện reduced-motion của hệ điều hành là phần thay được.
- `FocusRing` và `InputModality`: vòng focus chỉ hiện khi Tab. Chuột tắt vòng cho đến lần Tab sau.
- `focus-ring`: tối là `#ffffff`, sáng là `#000000`, để vòng đạt 3:1 trên nền accent và trên `window-bg`, `group`, `group-alt`. Accent xanh lá và cam trên theme tối thêm vòng trong `#000000`, vì một màu không đạt 3:1 với cả nền đó và bề mặt tối.
- Dialog: `DialogFrame`, `DialogHeader`, `DialogBody`, `DialogFooter`, `NoticeStrip`, `CountdownPill`, `PathPicker`. Footer giãn hint theo chiều ngang, không dùng `alignment: end`. `expired` của CountdownPill bắn một lần khi chạm 0, và bắn lại sau khi được lên dây.
- `LinkRow`: logo, tên, địa chỉ, vòng focus khi Tab. `BrandMark` vẫn ở phía app.
- `PillButton` có `loading`: chấm 8px, nhóm nhãn vẫn giữa, bấm bị nuốt.
- `ProgressBar` xác định và không xác định, màu theo `Theme`. `ContextMenu` trong cửa sổ (menu khay vẫn là menu native).
- Chrome: `WindowShell` cắt hover nút đóng theo cung 14px. `WindowMoveArea` phủ thanh tiêu đề.
- Gallery probe và CLI chụp: `Window::take_snapshot`, dự phòng `tools/os_capture.ps1`.

### Changed

- Giấy phép PolyForm Noncommercial 1.0.0, hiệu lực từ 0.2.0. Tag baseline 0.1.0 giữ nguyên văn bản MIT lịch sử.
- Thang chữ: `fs-sub` giữ 11.5px. `lh-sub`, `lh-body`, `lh-title` là 1.21, sàn từ usWinAscent của Be Vietnam Pro (1.526em so với hhea 1.265em).

## [0.1.0] - 2026-11-04

Bản đầu, tách từ Yeager (master 7962d1e) và skill ui-theme-accent (EasyKey).

### Added

- `Theme`: 2 đầu vào `dark` + `accent`, mọi màu khác suy ra; thêm `accents`, `success`, `danger`, `warning`, `scrim`, `shadow`, `close-hover`, `close-pressed`.
- `Lang.t(vi, en)`.
- `Icons` + `Icon`: 14 icon vector 24 đơn vị (sliders, shield, bolt, globe, appearance, power, home, refresh, info, check, close, chevron-right, plus, minus).
- Widget: Switch, GroupBox, Row, RowSeparator, ToggleRow, Segmented, PillButton, RadioRow, Swatch, TextField, ValueRow, PowerButton, ScrollBar, Badge, LinkText.
- Điều hướng: Sidebar, SidebarBrand, SidebarItem (nhận `IconData` thay cho `kind` của Yeager), Page.
- Khung cửa sổ: CaptionButton, TitleBar, WindowShell, ResizeEdge, ResizeFrame.
- Popup: Dialog, ListSheet (DomainListSheet của Yeager, tổng quát hóa), Flyout (thử nghiệm).
- AccentPicker, AppearanceGroup, AccentLogo (BrandMark của Yeager, tổng quát hóa).
- Rust: `library_paths()`, `color`, `tray` (TrayArt, Recolor Flat/Ombre, badge cập nhật), `window` (feature `winit`), `windows` (feature `windows`: Mica + bo góc, menu khay tối/sáng, cỡ icon khay theo DPI, đọc theme Windows).
- `tools/make_icons.py` có tham số (`--svg --out --name --logo-id`).
- Gallery `examples/gallery`.

[Unreleased]: https://github.com/iamcino/Cino-UI/compare/v0.4.9...HEAD
[0.4.9]: https://github.com/iamcino/Cino-UI/compare/v0.4.8...v0.4.9
[0.4.8]: https://github.com/iamcino/Cino-UI/compare/v0.4.7...v0.4.8
[0.4.7]: https://github.com/iamcino/Cino-UI/compare/v0.4.6...v0.4.7
[0.4.6]: https://github.com/iamcino/Cino-UI/compare/v0.4.5...v0.4.6
[0.4.4]: https://github.com/iamcino/Cino-UI/compare/v0.4.3...v0.4.4
[0.4.3]: https://github.com/iamcino/Cino-UI/compare/v0.4.2...v0.4.3
[0.4.1]: https://github.com/iamcino/Cino-UI/compare/v0.4.0...v0.4.1
[0.4.0]: https://github.com/iamcino/Cino-UI/compare/v0.3.2...v0.4.0
[0.3.2]: https://github.com/iamcino/Cino-UI/compare/v0.3.1...v0.3.2
[0.3.1]: https://github.com/iamcino/Cino-UI/compare/v0.3.0...v0.3.1
[0.3.0]: https://github.com/iamcino/Cino-UI/compare/v0.2.2...v0.3.0
[0.2.2]: https://github.com/iamcino/Cino-UI/compare/v0.2.1...v0.2.2
[0.2.1]: https://github.com/iamcino/Cino-UI/compare/v0.2.0...v0.2.1
[0.2.0]: https://github.com/iamcino/Cino-UI/releases/tag/v0.2.0
[0.1.0]: https://github.com/iamcino/Cino-UI/releases/tag/canonical-as-found-2026-12-06
