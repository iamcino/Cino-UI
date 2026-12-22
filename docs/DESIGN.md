# Tài liệu thiết kế cino-ui

**Tiếng Việt** · [English](DESIGN.en.md)

> `Cargo.toml`: `cino-ui` `0.15.1` (`v0.15.1`). Slint `1.19.1` (`compat-1-2`). Windows 11 native.

Tài liệu này giải thích các quyết định thiết kế của `cino-ui`: mô hình token, thang chữ, lưới icon, quy tắc khung cửa sổ, điều hướng thời lượng animation, đóng băng tên, và quy ước tích hợp. Cách dùng nằm ở [README](../README.md), cách build và chạy cổng kiểm tra nằm ở [BUILD](BUILD.md).

## 1. Nguyên tắc

- **Nền móng, không phải luật kiểu**: `cino-ui` cung cấp token, control, hộp thoại và khung cửa sổ. Ứng dụng tự dựng màn hình nghiệp vụ, chữ riêng và logic riêng trên nền đó.
- **Vòng hai chiều**: thành phần dùng lại được từ ứng dụng (UDM, Yeager, hoặc app mới) được tổng quát hoá và đưa ngược về `cino-ui` qua `sync_vendor.py --promote`, thay vì giữ bản fork âm thầm ở phía app.
- **Đơn giản và nhất quán**: một tập nhỏ đầu vào giao diện (`family`, `dark` và `accent`; theme hiện có là Cinder), mọi chuỗi mặc định đi qua `Lang.t(vi, en)`, không telemetry, không quảng cáo.

## 2. Mô hình token

### Bề mặt native gọn - hợp đồng đề xuất

Đề xuất thiết kế chờ chủ kit đọc, tham chiếu `ui_ux_discipline` v1: UX-CONTRAST-01, UX-FOCUS-01, UX-TARGET-01, UX-NUM-01, UX-STATE-01, UX-SPACE-01, UX-ICON-01. Đây là tiêu chí nghiệm thu, không khẳng định đã triển khai token mới.

| Vai trò | Token hoặc metric đề xuất | Điều kiện |
|---|---|---|
| Chữ chính/phụ | `label` / `label2` trên `window-bg`, `group`, `group-alt`, `sidebar-bg` đã ghép alpha | >=4,5:1 đo ảnh ở từng theme/trạng thái, kể cả chữ disabled theo luật nhà |
| Chữ nút chính | `on-accent` trên nền accent thật | >=4,5:1 với mọi accent cho phép; suy ra cặp chữ/nền dễ đọc khi trắng không đạt |
| Icon có nghĩa / biên control thiết yếu | Mực ngữ nghĩa trên nền kề | >=3:1; đường phân cách trang trí không thay biên control |
| Focus bàn phím | `focus-ring` và các dải `FocusRing` hiện có | >=3:1 với nền trong/ngoài, nhìn thấy và không bị che |
| Vùng bấm tối thiểu | Đề xuất output suy ra `hit-target-min = 28px` | >=28x28 pixel logic (DIP), đo biên bấm thay vì hình icon |
| Khoảng giữa đích bấm | Đề xuất `target-gap-min = 8px` | >=8 DIP trống giữa hai vùng bấm; thao tác vượt chỗ vào menu tràn |
| Thang khoảng cách | Đề xuất `space-unit = 4px`, `space-group = 8px` | Bội số 4/8; khoảng giữa section lớn hơn khoảng trong nhóm |

Giữ đúng hai input `Theme` (`dark`, `accent`). Biến thể chữ/biên cần thêm là output suy ra. Tên metric trên chờ duyệt, chưa phải export hiện có. Ghép alpha lên nền thật trước khi đo. Ghi RGB, tọa độ, theme, trạng thái, DPI, tỷ lệ từ ảnh lossless; phép tính token chỉ bổ sung cho ảnh. `tools/contrast.py` hiện chỉ kiểm một số cặp và cho chữ disabled 3:1; tool xanh chưa chứng minh hợp đồng chữ 4,5:1 này.

Dùng định tuyến modality bàn phím và `FocusRing` hiện có; chừa vùng vòng focus trong viewport, tránh ancestor cắt hình. Tab/Shift+Tab theo thứ tự thị giác; overlay không che focus; dialog đóng trả focus về điểm mở. Chụp từng loại control, gồm focus trên accent xanh lá/cam, và thao tác entry point thật.

Ngưỡng 28 DIP chọn đầu bảo thủ của khoảng desktop 24-28 để giảm bấm nhầm trong popup/tray mà vẫn gọn cho chuột. Icon 16/24 có thể nằm trong vùng bấm lớn hơn. Win32 đổi DIP theo DPI màn hình; chia pixel ảnh cho hệ số scale và bấm cạnh trên rig thật để kiểm vùng bấm vô hình.

Dùng chữ số tabular cho tốc độ, dung lượng, thời gian còn lại, bộ đếm. Kiểm độ rộng bằng nhau trên font/render path thật; nếu thiếu, font số dự phòng đã kiểm cần chủ kit đọc. Chừa cột số ổn định, thử 111/888 và giá trị rộng nhất. Đây là yêu cầu typography, chưa phải API tabular mới.

Normal/hover/pressed/selected/disabled dùng token ngữ nghĩa, phân biệt được ở hai theme, giữ nguyên biên bố cục. Giữ bộ icon màu đã đặt hàng và asset chuẩn thật; dấu tiện ích inline không thay icon màu. Ở kích thước/mức phóng chữ nhỏ nhất hỗ trợ, nhãn wrap hoặc có đường xem đủ, không cắt im lặng. Bộ sưu tập wrap hoặc +n thao tác được; thao tác phụ vượt chỗ vào menu tràn, mỗi bề mặt có thao tác giữ một hành động chính. Kiểm hai ngôn ngữ, tên tệp/đường dẫn dài.

`Theme` (`ui/theme.slint`) chỉ nhận các đầu vào sau:

- `in-out property <int> family: 0;` (chỉ số trong `Theme.families`, mặc định `0` = Cinder)
- `in-out property <bool> dark: true;`
- `in-out property <color> accent: #0a7aff;`
- `in-out property <float> glass-opacity: 0.45;` (Liquid Glass, 0 đến 1)
- `in-out property <int> glass-style: 0;` (Thường/Trong/Pha lê, tiếng Anh Regular/Clear/Crystal)
- `in-out property <bool> reduced-transparency: false;`
- `in-out property <bool> frosted: false;`
- `in-out property <bool> high-contrast: false;` và `in-out property <ContrastColors> contrast-colors;` (chủ đề tương phản của Windows)
- `in-out property <float> text-scale: 1.0;` (cỡ chữ Windows, 1.0 đến 2.25)

Mọi token màu, bo góc, cỡ chữ và line-height còn lại đều là `out property` suy ra từ các đầu vào trên. Khi cần màu mới cho component dùng chung, thêm một `out property` vào `ui/theme.slint`, không thêm đầu vào mới và không hard-code mã màu trong component. Không thêm đầu vào mà chưa được chủ repo đồng ý.

- **Bảng màu nhấn tuyển chọn (`Theme.accents`)**: `#0a7aff`, `#34c759`, `#ff9500`, `#ff375f`, `#af52de` (khớp với `cino_ui::color::ACCENTS`).
- **Các token có kênh alpha**: `label2`, `label3`, `separator`, `sidebar-sel`, `sidebar-hover`, `scrim` và `shadow` có alpha ở Cinder; mọi bề mặt Liquid Glass đều có alpha. Đổi các token này cần chạy contrast và chụp trên cả femtovg và Skia.
- **Vòng focus (`focus-ring` và `FocusRing`)**: `focus-ring` là `#ffffff` ở chế độ tối và `#000000` ở chế độ sáng để đạt ngưỡng `3:1` trên cả nền accent lẫn các bề mặt `window-bg`, `group`, `group-alt`. Với hai màu nhấn sáng hơn (`#34c759` và `#ff9500`) ở chế độ tối, `FocusRing` vẽ thêm một viền trong `#000000` (2px) để giữ tách bạch. Vòng focus chỉ hiện khi `InputModality.keyboard` bật (nhấn Tab) và tự ẩn khi có thao tác chuột.

### Theme families

Hai theme chính (`Theme.family`): **Cinder** (`0`, mặc định) dùng bề mặt đặc kiểu Windows 11; **Liquid Glass** (`1`) dùng bề mặt trong mờ với `backdrop-blur`, viền Fresnel (`glass-border`), và bo góc lớn hơn. Ba preset kính (`glass-style`): Thường, Trong, Pha lê (Regular, Clear, Crystal; tên theo `Lang`). Điều chỉnh độ đục bằng `glass-opacity` (mặc định 0.45; chọn preset sẽ đặt về `glass-style-opacity`: 0.45, 0.20, 0.05). `reduced-transparency` bật thì bỏ blur, dùng nền đặc. `frosted` làm kính đục hơn. `glass-popup` tạo sàn đục tối thiểu cho popup để chữ đọc được. Xem [liquid-glass.md](liquid-glass.md).

## 3. Thang chữ

`ui/index.slint` nạp sẵn bốn trọng lượng của **Inter** (`Inter-Regular.ttf` 400, `Inter-Medium.ttf` 500, `Inter-SemiBold.ttf` 600, `Inter-Bold.ttf` 700; giấy phép SIL OFL 1.1), đã cắt gọn còn chữ Latin và tiếng Việt (khoảng 89 KB mỗi tệp). Inter có chữ số đều độ rộng và nét rõ ở cỡ nhỏ trên màn hình Windows; dấu tiếng Việt chồng tầng vẫn nằm gọn trong dòng.

| Token | Giá trị | Bậc Fluent 2 | Dùng cho |
|---|---|---|---|
| `font` | `"Inter"` (đầu vào) | | Họ chữ giao diện; đặt `default-font-family: Theme.font;` ở `Window` |
| `fs-title-large` | `40px` | Title Large | Màn chào, số rất lớn |
| `fs-display` | `28px` (trước 26) | Title | Con số lớn (`StatTile`), tiêu đề trạng thái chính |
| `fs-subtitle` | `20px` | Subtitle | Tiêu đề mục lớn |
| `fs-page` | `20px` (trước 22) | Subtitle | Tiêu đề trang |
| `fs-title` | `18px` | Body Large | Tiêu đề trên thanh tiêu đề, tiêu đề hộp thoại |
| `fs-body` | `14px` | Body | Chữ nội dung, tiêu đề dòng |
| `fs-heading` | `14px` (trước 13) | Body Strong (đậm 600) | Tiêu đề nhóm (`GroupBox`) |
| `fs-sub` | `12px` (trước 12.5) | Caption | Phụ đề dòng, mô tả |
| `fs-caption` | `12px` | Caption | Nhãn (`Badge`), chú thích. Không chữ nào nhỏ hơn 12px |
| `lh-title` / `lh-body` / `lh-sub` | `1.25` / `1.3` / `1.36` | | Hộp dòng của Inter là (1984 + 494) / 2048 = 1.21em; `lh-sub` rộng hơn để phụ đề xuống dòng không đè dấu. Be Vietnam Pro cộng thêm `0.08` |

Mọi cỡ nhân với `text-scale` (cỡ chữ Windows) và với hệ số bù của họ chữ, để 14px của font nào trông cũng to bằng 14px của Inter (chiều cao chữ thường so với 0.546 em của Inter): IBM Plex Sans 1.05, Lexend 1.04, Be Vietnam Pro và Geist 1.03, Noto Sans 1.02; Inter, Segoe UI Variable và họ chữ lạ giữ nguyên.

**Gói font tuỳ chọn** (từ 0.11). Năm gói trong `ui/fonts`, mỗi gói bốn độ đậm cắt còn Latin và tiếng Việt như Inter. App chỉ nhúng gói nó import, nên gói không dùng không làm exe nặng thêm:

| Gói | Import | Dung lượng | Hợp với |
|---|---|---|---|
| Be Vietnam Pro | `import { BeVietnamPro } from "@cino-ui-fonts/be-vietnam-pro.slint";` | 300 KB | Tiêu đề và thương hiệu, do người Việt thiết kế |
| IBM Plex Sans | `import { IbmPlexSans } from "@cino-ui-fonts/ibm-plex-sans.slint";` | 364 KB | Công cụ kỹ thuật, phân biệt rõ I l 1 |
| Noto Sans | `import { NotoSans } from "@cino-ui-fonts/noto-sans.slint";` | 316 KB | Trung tính, dấu nằm gọn trong dòng |
| Lexend | `import { Lexend } from "@cino-ui-fonts/lexend.slint";` | 224 KB | Trợ năng: chữ rộng, dễ đọc |
| Geist | `import { Geist } from "@cino-ui-fonts/geist.slint";` | 236 KB | Kiểu hiện đại của công cụ lập trình |
| Segoe UI Variable | không cần import | 0 KB | Đặt `Theme.font = "Segoe UI Variable Text"` để giống app hệ thống Windows 11 |

Rồi đặt `Theme.font = BeVietnamPro.family;` (hoặc từ Rust). `AppearanceGroup.fonts: ["Inter", BeVietnamPro.family]` thêm lựa chọn Phông chữ cho người dùng, mỗi tên hiện bằng chính font đó; `bootstrap!` lưu lựa chọn. `tools/font_pack.py` dựng lại gói từ file gốc của Google Fonts.

Trọng lượng: 400 cho nội dung, 500 cho giá trị, 600 cho tiêu đề và nút, 700 cho tiêu đề trang. Khoảng cách theo lưới 4px (`sp-1` 4 đến `sp-8` 32); `Page` giới hạn cột ở `content-max` 760px và canh giữa khi cửa sổ rộng hơn.

## 4. Lưới icon 24 đơn vị, pack là chính

`ui/icons.slint` quy chuẩn icon trên lưới **24x24** với 5 export: `Cino`, `Icon`, `IconData`, `IconPart`, `IconPalette`.

- **Icon giao diện một màu (`Fluent`, từ 0.11)**: điều hướng, nút và control dùng global `Fluent` (Fluent UI System Icons, MIT): một path tô kín trên lưới 20 đơn vị, nhuộm bằng `Icon.color`, bản Regular và `-filled`. Mục đang chọn đổi sang bản Filled thay vì nhuộm lại ảnh màu. Pack màu bên dưới chỉ còn cho ô danh mục (nhóm tải xuống, loại tệp).

- **Pack màu (`uses-asset: true`)**: ngôn ngữ chính. Ảnh PNG 96px trong `ui/glyphs/`, chiết xuất từ hình Fluent gốc ở đúng revision đã ghim (nguồn và sha256 trong `ui/glyphs/sources/FLUENT-PROVENANCE.md`), phủ gradient hai mực theo hue; `Icon` vẽ nguyên màu, `Icon.color` không nhuộm. Icon pack đã chọn giữ nguyên màu; trạng thái chọn đọc từ nền dòng và chữ đậm, không nhuộm lại art. Các mặt kit (sidebar, control dạng toolbar, hộp thoại chỗ hợp) dùng pack. Pack icon thanh bên (`pack-*`, `settings`, `theme`) đóng gói dưới dạng SVG; các asset khác là PNG 96px.
- **Vector nét (`parts` rỗng, `uses-asset: false`)**: chỉ còn là bộ inline utility - nét mảnh nội tuyến (check, chevron, plus/minus, close), vẽ `stroke` (mặc định `stroke-width: 1.4px`, `round` cap/join) và `fill` tuỳ chọn, nhuộm bằng `Icon.color`. Không mặt nào dùng lẫn hai ngôn ngữ cho cùng một vai.
- **Nhiều lớp (`parts` không rỗng)**: vẽ từng `IconPart` từ sau ra trước (`fill` rồi `stroke`), mỗi lớp lấy màu từ `IconPalette` (tự đổi theo `Theme.dark`, không nhận `Icon.color`).
- **Thêm icon pack**: ghim nguồn Fluent (revision + sha256), render PNG 96px qua pipeline pack, đăng ký asset entry, thêm ô gallery. Icon pack mờ `opacity: 0.45` khi `enabled: false`, như asset cũ.

## 5. Quy tắc khung cửa sổ (Chrome)

Cửa sổ không viền dùng `WindowShell`, `TitleBar`, `CaptionButton`, `ResizeEdge` và `ResizeFrame` trong `ui/chrome.slint`, kết hợp helper Rust trong `src/window.rs` (feature `winit`) và `src/windows.rs` (feature `windows`).

- **Vùng cắt 8px native**: các góc cửa sổ được cắt bằng window region hình chữ nhật bo (`CreateRoundRectRgn` + `SetWindowRgn`), bán kính 8 DIP nhân theo DPI của cửa sổ. `WindowShell` vẽ cung 8px khớp (`border-radius: root.maximized ? 0px : Theme.r-window`) với `clip: true` để hover của nút đóng (`CaptionButton`) nằm gọn trong cung bo. Cửa sổ maximized không có region (vuông sát mép màn hình, đúng kiểu Windows). Một subclass nhỏ dựng lại region khi đổi cỡ hoặc DPI.
- **Tắt Mica (`DWMSBT_NONE`)**: `cino_ui::windows::apply_chrome` giữ `DWMWCP_ROUND` (giúp thumbnail trên taskbar giữ đúng dáng) nhưng đặt `DWMWA_SYSTEMBACKDROP_TYPE = DWMSBT_NONE`. Vật liệu nền của DWM (Mica) sẽ vẽ tràn sau vết cắt góc nên luôn tắt. Còn `backdrop-blur` chỉ hỗ trợ trên Skia. Mặc định `BackdropMode::None`; từ 0.7.0 có `ClearGlass`, `CrystalAcrylic`, `Mica`, `Acrylic`, `Tabbed`. Liquid Glass dùng `ClearGlass` với `Smooth`/`Auto`; đổi lúc chạy bằng `set_window_backdrop`.
- **Renderer do app tiêu thụ chọn**: feature `winit` không kéo theo renderer nào. App chọn một trong ba feature passthrough của kit: `renderer-femtovg`, `renderer-software`, hoặc `renderer-skia`. Liquid Glass làm mờ nội bộ cần Skia (`SLINT_BACKEND=winit-skia`). Đợt spike đo gallery `femtovg` 12.52 MB, bản software nhẹ hơn 5.3% (bảng biến thể A/B ở mục 9: 20.17 MB so với 19.10 MB trên cây này). Gallery của repo chạy cả `renderer-femtovg` và `renderer-skia`.
- **Góc cửa sổ không phụ thuộc renderer**: vết cắt góc là window region ở tầng OS (`CreateRoundRectRgn` + `SetWindowRgn`), giống hệt trên cả `femtovg` và `software`. Đã xác nhận trên máy desktop thật (reference PC, DWM composition bật, màn hình cơ bản không 3D): legs tối+sáng đều 15/15, bảng góc 4/4 trên cả 8 ảnh chụp.
- **Chế độ góc (`FrameConfig.corners`, kiểu `CornerMode`)**: `Classic` (mặc định) giữ hợp đồng region bên dưới. `Smooth` không đặt region mà để DWM bo góc (`DWMWCP_ROUND`): mép mịn khử răng cưa, có lại bóng đổ và viền hệ thống của Windows 11; trên máy không có GPU phần cứng (máy ảo, driver cơ bản) hoặc Windows 10 thì góc vuông. `Auto` tự chọn mỗi cửa sổ một lần khi gắn khung: `Smooth` khi thuộc tính bo góc của DWM nhận (chỉ Windows 11 mới có) và adapter hiển thị chính là PCI của hãng thật (không phải Microsoft `1414`, VMware `15AD`, VirtualBox `80EE`, Parallels `1AB8`, QEMU `1234`, virtio `1AF4`, hay màn hình gián tiếp như RDP); ngược lại là `Classic`. App muốn góc mịn nên dùng `Auto`.
- **Không bóng DWM theo thiết kế** (Classic only; `Smooth`/`Auto` get the DWM shadow): cửa sổ Classic có region thì DWM không vẽ bóng đổ. Viền shell 1px (`Theme.separator`) giữ mép cửa sổ thay cho bóng.
- **Nền shell đặc** (Cinder). `WindowShell` vẽ `Theme.window-bg` đặc. Under Liquid Glass `window-bg` is translucent and requires DWM-rounded corners (`Smooth`/`Auto`) plus a backdrop. App dùng kit không được trông chờ nền cửa sổ trong suốt để bo góc; region lo việc cắt góc ở Cinder.
- **Máy có GPU**: region dựng từ visible bounds (`DWMWA_EXTENDED_FRAME_BOUNDS`, rớt về `GetWindowRect` khi DWM không có số liệu) nên cung luôn khớp góc nhìn thấy, kể cả khi DWM chêm viền vô hình quanh `GetWindowRect`. `apply_chrome_when_ready` thử lại bounded sau frame đầu để region không bao giờ mất vì HWND lên chậm. Thiếu region mà DWM cũng không bo (đã thấy trên máy field) thì góc chỉ còn nét vẽ của scene và sidebar tràn qua cung - đúng lỗi D1, đã sửa ở gốc.
- **Khung cửa sổ do kit định nghĩa (từ 0.4.0, theo mô hình Yeager)**: không dùng khung cửa sổ gốc của Windows. `windows::apply_frame_when_ready` / `windows::apply_window_frame` giữ `WS_OVERLAPPEDWINDOW`, thu hồi cả hai dạng `WM_NCCALCSIZE` để toàn bộ cửa sổ là vùng client, và trả về mã hit-test native (`WM_NCHITTEST`: tiêu đề `2`, thu nhỏ `8`, phóng to `9`, đóng `20`, client/loại trừ `1`, cạnh `10`/`11`/`12`/`15`, góc `13`/`14`/`16`/`17`). Nhờ đó **Snap** và **Snap Layouts** trên nút phóng to vẫn hoạt động tự nhiên. `FrameConfig` nhận `radius` (`8` DIP từ `Theme.r-window`, `4` DIP từ `Theme.r-window-small`, hoặc tuỳ chỉnh), `caption_height`, `button_width`, `button_height`, `corners` (`CornerMode`), `backdrop` (`BackdropMode`), cờ `minimize`/`maximize`/`resizable`, và danh sách `exclusions` (pixel logic) cho các nút tương tác trên thanh tiêu đề.
- **Trạng thái `WindowFrame` và `bind_frame`**: `windows::bind_frame` gắn khung native và đồng bộ `FrameVisualState` (`native`, `active`, `maximized`, `hover_hit`, `pressed_hit`, `smooth`) vào `WindowFrame` của Slint, giữ đồng bộ hover nút caption, màu tiêu đề khi mất focus và bán kính bo góc trên một nguồn thật duy nhất.
- **Khay hệ thống giữ nguyên**: `cino_ui::tray::TrayArt` đọc `tray.bin` và tô lại viền/logo theo màu nhấn; `Frame::render_on(look, Taskbar::Light)` đổi ô nền sang sáng và đầu ombre sang mực tối khi thanh tác vụ sáng (đọc bằng `windows::taskbar_prefers_light()`, khác với chế độ của app); `windows::tray_icon_size()` và `windows::set_menu_theme()` lo cỡ icon theo DPI và chủ đề tối/sáng cho menu khay.
- **Cách gắn**: gọi `cino_ui::windows::select_backend()` trước khi tạo component đầu tiên, rồi `apply_frame_when_ready` hoặc `bind_frame` sau `show()` (giữ timer trả về suốt vòng đời cửa sổ). Các caller cũ vẫn dùng được `apply_chrome_when_ready` hoặc `apply_chrome` sau `show()`.
- **Thanh tiêu đề**: khi `WindowFrame.native` tắt, `TitleBar` dùng `WindowMoveArea` phủ thanh tiêu đề; khi `WindowFrame.native` bật, `WM_NCHITTEST` phụ trách kéo cửa sổ và các nút caption native.
- **Caption-strip**: hàng thanh tiêu đề chỉ gồm tên đầy đủ của ứng dụng/cửa sổ đặt giữa và các nút caption; menu, thương hiệu và vùng tương tác khác nằm dưới dải này, không nằm trong dải.
- **Icon app trong hàng tiêu đề (từ 0.11)**: `TitleBar.icon` đặt icon app 16px trước tiêu đề canh trái, như Windows 11. Hàng tiêu đề vẫn chỉ có chữ và icon; nút quay lại, ô tìm, nút lệnh đặt ở `PageHeader` dưới dải. Bố cục và mười quy tắc: [layouts.md](layouts.md).
- **Hàng tiêu đề hợp nhất (tuỳ chọn, kiểu macOS mới)**: `TitleBar` nhận `title-alignment: left`, `title-inset`, `title-size`, `title-weight` để tiêu đề trang nằm trái ngay trên cột nội dung, và `WindowFrame.button-height` để nút caption cao 36px trong hàng 52px. Thanh bên có thể chạy lên tận đỉnh cửa sổ, nhưng phần nằm trong dải tiêu đề chỉ là vùng kéo: mọi mục bấm được phải bắt đầu dưới `caption-height`. Nút caption vẫn đúng chuẩn Windows (thu nhỏ, phóng to có Snap Layouts, đóng màu `#c42b1c`), nằm phải.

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
- Global của kit giữ nguyên tên trần: `Theme`, `Lang`, `Cino`, `Fluent`, `Motion` (không đổi thành `CinoTheme`).
- Token dùng kebab-case chuẩn (`window-bg`, `group`, `group-alt`, `label`, `label2`, ...).
- Đợt đổi tên `udm-*` sang tên chuẩn đã về trước từ `0.3.0`, không giữ alias: `settings`, `info-filled`, `check-circle`, `sync`, `chevron-right-filled`, `add-circle`, cộng `lists`, `dialogs`, `shapes`, `theme`. App cập nhật theo trong lane của mình.
- Tệp ghim `KIT-VERSION` gồm đúng 5 dòng UTF-8 LF (`kit-version`, `commit`, `manifest-sha256`, `slint`, `edition`).

## 8. Quy ước tích hợp phía ứng dụng

- Trong `build.rs`, ánh xạ khóa `"cino-ui"` tới `ui/index.slint` bằng `with_library_paths(...)`.
- Trong file `.slint` chính của app:
  - Import từ `"@cino-ui"`, không import tương đối các file như `"theme.slint"`, `"lang.slint"`, `"widgets.slint"` (bị cổng `G5` chặn).
  - Re-export global để Rust gọi được: `export { Theme, Lang } from "@cino-ui";` (thêm `InputModality`, `Motion` nếu app điều khiển từ Rust).
  - Không khai báo đè `export global Theme` hay các component chuẩn của kit (bị cổng `G2` chặn).
  - Đặt `default-font-family: Theme.font;` trên `Window`.
- Biên dịch `.slint` trực tiếp giữ mặc định **edition 1.18**; chỉ bật **edition 1.19** khi app chủ động gọi `.with_edition((1, 19))`.

## 9. Hồ sơ release khuyến nghị (giảm dung lượng)

`Cargo.toml` ở gốc workspace giữ hồ sơ release ưu tiên dung lượng, đo ngày 2026-12-09 trên gallery:

```toml
[profile.release]
opt-level = "z"
lto = true
codegen-units = 1
strip = true
```

Hồ sơ chỉ có hiệu lực ở gốc workspace, nên khối trên ràng buộc bản dựng gallery tại đây và là khuyến nghị cho app tiêu thụ (UDM / Yeager / EasyKey-settings): chép khối này vào gốc workspace của app. Không đặt `panic = "abort"`: đó là lựa chọn ngữ nghĩa của từng app (không unwind, `catch_unwind` mất tác dụng, `Mutex` nhiễm độc giết tiến trình thay vì phục hồi được).

| Biến thể | exe | so với A | build | chạy/dựng hình |
|---|---|---|---|---|
| A gốc (như hiện tại) | 20.17 MB | - | 227 s | PASS tối+sáng |
| B renderer software | 19.10 MB | -5.3% | 164 s | PASS tối+sáng |
| C hồ sơ size, femtovg | 9.80 MB | -51.4% | 190 s | PASS tối+sáng |
| D B+C kết hợp | 9.28 MB | -54.0% | 202 s | PASS tối+sáng |

Đánh đổi:

- Thời gian build tăng: `lto = true` và `codegen-units = 1` kéo dài khâu liên kết trên cây lớn (lần đo đơn ở đây C 190 s so với A 227 s; cây app lớn hơn trả nhiều hơn).
- `opt-level = "z"` đổi tốc độ lấy dung lượng trong code hiếm khi nóng ở cửa sổ cài đặt.
- Giữ `panic` unwind nên không đổi ngữ nghĩa. Giữ lại một bản không strip lúc phát hành, nếu không backtrace khi crash mất ký hiệu.
- Không lấy B chỉ vì dung lượng (tiết kiệm khoảng 1 MB). Chỉ lấy B khi cần chắc chắn (không phụ thuộc driver OpenGL) hoặc khi gặp lỗi driver GPU; raster toàn bộ về CPU nên tốn CPU và pin khi cuộn và animation.
