# Changelog

Theo [SemVer](https://semver.org/lang/vi/): đổi tên/xoá component hoặc thuộc tính, đổi ý nghĩa token = tăng số giữa khi còn 0.x (0.1 -> 0.2), số đầu từ 1.0 trở đi. Thêm mới = tăng số cuối.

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
