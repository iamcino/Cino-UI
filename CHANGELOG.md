# Changelog

Theo [SemVer](https://semver.org/lang/vi/): đổi tên/xoá component hoặc thuộc tính, đổi ý nghĩa token = tăng số giữa khi còn 0.x (0.1 -> 0.2), số đầu từ 1.0 trở đi. Thêm mới = tăng số cuối.

## Unreleased

Chưa gắn tag 0.2.0. Bản chuẩn bị là 0.2.0-rc1 trên nhánh `feat/unit4-dialog-type-focus`. Tag chỉ khi Cino quyết định.

## 0.2.0 - chưa gắn tag

Tương thích: Slint 1.19.1, feature `compat-1-2`. Edition 1.18 là mặc định khi biên dịch `.slint` trực tiếp. Edition 1.19 là opt-in (`CompilerConfiguration::with_edition((1, 19))`), gallery của repo này đã bật. Không đổi dependency Cargo (D2 vẫn hoãn).

- Giấy phép PolyForm Noncommercial 1.0.0, hiệu lực từ 0.2.0. Tag baseline 0.1.0 giữ nguyên văn bản MIT lịch sử.
- `Motion`: mọi `duration` trong `ui/` đi qua global này. `reduced` đưa fast/base/slow về 0ms. Phần phát hiện reduced-motion của hệ điều hành là phần thay được.
- `FocusRing` và `InputModality`: vòng focus chỉ hiện khi Tab. Chuột tắt vòng cho đến lần Tab sau.
- Thang chữ: `fs-sub` giữ 11.5px. `lh-sub`, `lh-body`, `lh-title` là 1.21, sàn từ usWinAscent của Be Vietnam Pro (1.526em so với hhea 1.265em).
- `focus-ring`: tối là `#ffffff`, sáng là `#000000`, để vòng đạt 3:1 trên nền accent và trên `window-bg`, `group`, `group-alt`. Accent xanh lá và cam trên theme tối thêm vòng trong `#000000`, vì một màu không đạt 3:1 với cả nền đó và bề mặt tối.
- Dialog: `DialogFrame`, `DialogHeader`, `DialogBody`, `DialogFooter`, `NoticeStrip`, `CountdownPill`, `PathPicker`. Footer giãn hint theo chiều ngang, không dùng `alignment: end`. `expired` của CountdownPill bắn một lần khi chạm 0, và bắn lại sau khi được lên dây.
- `LinkRow`: logo, tên, địa chỉ, vòng focus khi Tab. `BrandMark` vẫn ở phía app.
- `PillButton` có `loading`: chấm 8px, nhóm nhãn vẫn giữa, bấm bị nuốt.
- `ProgressBar` xác định và không xác định, màu theo `Theme`. `ContextMenu` trong cửa sổ (menu khay vẫn là menu native).
- Chrome: `WindowShell` cắt hover nút đóng theo cung 14px. `WindowMoveArea` phủ thanh tiêu đề.
- Gallery probe và CLI chụp: `Window::take_snapshot`, dự phòng `tools/os_capture.ps1`.

## 0.1.0 - 2026-11-04

Bản đầu, tách từ Yeager (master 7962d1e) và skill ui-theme-accent (EasyKey).

- `Theme`: 2 đầu vào `dark` + `accent`, mọi màu khác suy ra; thêm `accents`, `success`, `danger`, `warning`, `scrim`, `shadow`, `close-hover`, `close-pressed`.
- `Lang.t(vi, en)`.
- `Icons` + `Icon`: 14 icon vector 24 đơn vị (sliders, shield, bolt, globe, appearance, power, home, refresh, info, check, close, chevron-right, plus, minus).
- Widget: Switch, GroupBox, Row, RowSeparator, ToggleRow, Segmented, PillButton, RadioRow, Swatch, TextField, ValueRow, PowerButton, ScrollBar, Badge, LinkText.
- Điều hướng: Sidebar, SidebarBrand, SidebarItem (nhận `IconData` thay cho số `kind` của Yeager), Page.
- Khung cửa sổ: CaptionButton, TitleBar, WindowShell, ResizeEdge, ResizeFrame.
- Popup: Dialog, ListSheet (DomainListSheet của Yeager, tổng quát hoá), Flyout (thử nghiệm).
- AccentPicker, AppearanceGroup, AccentLogo (BrandMark của Yeager, tổng quát hoá).
- Rust: `library_paths()`, `color`, `tray` (TrayArt, Recolor Flat/Ombre, badge cập nhật), `window` (feature `winit`), `windows` (feature `windows`: Mica + bo góc, menu khay tối/sáng, cỡ icon khay theo DPI, đọc theme Windows).
- `tools/make_icons.py` có tham số (`--svg --out --name --logo-id`).
- Gallery `examples/gallery`.
