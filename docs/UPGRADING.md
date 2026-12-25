# Nâng phiên bản cino-ui

**Tiếng Việt** · [English](UPGRADING.en.md)

Mỗi bản có thay đổi phá tương thích có một mục ở đây: app phải sửa gì, nên sửa gì, và có thể bật thêm gì. Trước khi nâng, chạy:

```bash
python tools/upgrade_check.py <thư mục app>
```

Công cụ đọc file `.slint` và `.rs` của app rồi in ERROR (phải sửa), WARN (nên sửa) và INFO (tùy chọn). Thoát với mã 1 khi còn ERROR.

## 0.19.0 lên 0.20.0

App dùng OpenGL phải đổi renderer. Còn lại thường không phải sửa.

- Đổi `renderer-femtovg` thành `renderer-femtovg-wgpu` ở cả `slint` và `cino-ui`, giữ `renderer-software`. Feature `gl` nay tên là `gpu`; tên cũ vẫn chạy và kéo theo renderer mới. Đừng bật cả hai bản FemtoVG, file exe sẽ mang cả hai.
- App Windows gọi `windows::select_backend()` trước cửa sổ đầu tiên. App tự gọi `slint::BackendSelector` thì đưa `windows::graphics()` vào `require_wgpu_30`, nhận `None` thì chọn renderer `software`. Xem [Windows](windows.md).
- App có giọt kính (`bind_drops!`) mà cửa sổ không dùng `WindowShell` thì đặt `DropLayer { }` cuối cùng trong cửa sổ.
- App tự vẽ bằng `scene::gpu::Gpu` hoặc `BorrowedOpenGLTexture` thì chuyển sang wgpu: `Gpu::new` nhận `GraphicsAPI`, `Gpu::draw` trả về `Image`.
- App có `match` liệt kê đủ các `scene::Look`, thường là trong `Mark.paint`, thêm một nhánh cho `Look::Cinder`. Chưa có hình riêng thì dùng hình của `Look::Porcelain`.
- `SetupLayout` với `material: 6` nay hiện bếp than thay cho Sứ.
- `scene::mark::Mark` có thêm trường `adapt`. `Mark` đang liệt kê đủ mọi trường thì kết thúc bằng `..Mark::default()`.

## 0.18.0 lên 0.19.0

Liquid Glass cũ được gộp vào chất liệu Kính, nên chỉ còn một theme kính. App chỉ dùng Cinder hoặc các chất liệu thì hầu như không phải sửa.

Phải sửa:

- `Theme.family`, `Theme.families`, `Theme.glass` và mọi `Theme.glass-*` không còn. Dùng `Material.kind: 1` cho kính, `Material.glass` để hỏi đang là kính hay không. Bỏ các lệnh `set_family(...)` bên Rust.
- `Theme.glass-popup` thành `Theme.popup-bg`. `Theme.glass-track-bg` thành `Theme.control-off`.
- `AppearanceGroup` bỏ `show-family`, `family-changed`, `glass-style-changed`, `glass-icon-style-changed`, `glass-opacity-changed`. Thanh độ trong mới báo qua `clarity-changed`.
- Bỏ `ThemeSwitch`, thuộc tính `glass-droplet`, `GlassSurface.blur` và `StatTile.blur`.
- `Material.ember` thành `Material.cinder`, `Material.ember-name` thành `Material.cinder-name`, `Kind::Ember` thành `Kind::Cinder` (tên cũ bên Rust còn chạy, có cảnh báo). Số vẫn là 6, nên lựa chọn đã lưu giữ nguyên.
- `FlowMap`, `FlowEnd`, `FlowStream` nhường chỗ cho `StatRows`: mỗi đầu bên trái thành một hàng, các dòng của nó thành `parts`. Xem [Biểu đồ](charts.md). Bên Rust, `cino_ui::chart::flow` cũng không còn.
- Bỏ feature `glass-optics` và module `cino_ui::glass`.
- `prefs::Appearance`: `family`, `glass_style`, `glass_opacity`, `glass_icon_style` nhường chỗ cho `material` và `clarity`. Người từng chọn Liquid Glass sẽ mở app ở Kính. App không dùng chất liệu thì mở ở Cinder.

Nên xem lại:

- Nền thanh bên đi theo chất liệu đang dùng.
- `MobileTabBar` và các thanh trên điện thoại dính cạnh theo mặc định. Muốn dạng viên nang thì đặt `floating: true`.
- `AppLayout.sidebar-width: 220px` nên thành `Theme.side-pane`, vì `Sidebar` nay rộng theo cỡ chữ Windows (tới 300px). Ở 100% vẫn là 220px.
- App tự tạo `OsSettings { ... }` cần thêm `reduced_motion`. App có mục giảm chuyển động riêng: `bootstrap!` chỉ đặt `Motion.reduced` khi Windows đổi, nên đặt lựa chọn của app sau `bootstrap!`.
- Hàng `Row` có control rộng sẽ xếp control xuống dưới nhãn khi chật.
- Thẻ lồng trong thẻ, ví dụ `DataTable` trong `GroupBox`: đặt `framed: false` cho `GroupBox`.

Có thể bật thêm: `WindowShell { ground: true; }` và desktop hiện qua kính, xem [Kính](glass.md).

## 0.17.0 lên 0.18.0

- Phá tương thích nhỏ: `material::Kind` và `Look` có thêm `Ember`. `match` nào không có nhánh `_` cần thêm một nhánh.
- App đã gọi `bind_materials!`: các control thường (nút, field, `Slider`, `Checkbox`, `ComboBox`, menu, hộp thoại, `DataTable`) giờ vẽ theo chất liệu đang chọn. Mở lại từng màn hình để xem, nhất là chỗ app tự đặt nền phía sau control. App không dùng chất liệu thì không đổi gì.
- App từng tự vẽ than với số riêng: Than của kit là `Material.kind: 6`. Đổi cả giá trị đã lưu của người dùng.

## 0.15.0 lên 0.15.3

Không cần sửa code, chỉ đổi số phiên bản. Những gì tự đổi:

- **"Tự động" theo Windows nhanh hơn:** kit nghe thông báo của Windows thay cho việc hỏi mỗi giây. App không phải làm gì.
- **`NumberBox` nhận giá trị app đặt sau khi người dùng đã sửa.** Nối hai chiều `value <=> root.x` là đủ. Nếu app từng tạo lại ô để ép nó cập nhật thì bỏ cách đó được.
- Bản 0.15.1 thêm mẫu email trong `web/email`, không ảnh hưởng app Slint.

## 0.14.x lên 0.15.0

- `AppearanceGroup` có thêm "Tự động" cho chế độ màu, ngôn ngữ và màu nhấn. App dùng `bootstrap!` trên Windows không phải sửa gì: file cũ giữ nguyên lựa chọn, chỉ máy chưa có file mới bắt đầu ở "Tự động".
- App dùng `bootstrap!` mà đổi thứ gì ngoài Slint theo tối/sáng, ngôn ngữ hay màu nhấn (icon khay, nền cửa sổ, chuỗi bên Rust): đọc giá trị sau khi gọi `bootstrap!`, vì "Tự động" có thể đã đổi nó, rồi nối thêm `ui.global::<AppearanceEvents>().on_os_changed(...)`.
- App tự lưu cài đặt: lưu thêm `AppearanceEvents.auto-dark`, `auto-language`, `auto-accent` (nối `AppearanceGroup.auto-changed`). Lúc mở, đặt lại ba giá trị đó, gọi `cino_ui::set_os_look!(ui.global::<AppearanceEvents>(), cino_ui::prefs::os_look())` rồi `invoke_apply_auto()`. Giữ timer của `cino_ui::prefs::watch_look` để theo thay đổi, trong đó gọi `set_os_look!` và `invoke_follow_os()`. Không làm thì giao diện giữ như cũ.
- App có công tắc riêng cho `Theme.dark`, `Theme.accent` hay `Lang.english`: đặt `AppearanceEvents.auto-...` tương ứng về `false` khi người dùng đổi.
- Phá tương thích nhỏ: `prefs::Appearance` có ba trường mới `auto_dark`, `auto_language`, `auto_accent`. Code tạo struct này bằng literal cần thêm chúng hoặc `..Default::default()` (cả ba tắt). `Appearance::load` trả về `Appearance::first_run()` khi chưa có file.

## 0.13.x lên 0.14.0

- Có chế độ mật độ gọn: `Theme.compact: true` lấy 4px khỏi mọi chiều cao cố định (nút 28px, mục danh sách 32px, thanh 36px). Mặc định tắt, nên app không đổi gì nếu không bật.
- Token mới `Theme.h-control`, `Theme.h-item`, `Theme.h-bar`: component tự viết trong app nên dùng chúng (cộng `Theme.line-grow`) thay cho 32px, 36px, 40px viết cứng, để theo mật độ.
- `AppearanceGroup { show-density: true; }` thêm dòng "Mật độ gọn"; `bootstrap!` lưu lựa chọn (`compact = true|false` trong file appearance).
- Phá tương thích nhỏ: `prefs::Appearance` có trường mới `compact`. Code tạo struct này bằng literal cần thêm `compact` hoặc `..Default::default()`.

## 0.12.x lên 0.13.0

Không cần sửa code, chỉ đổi số phiên bản. Những gì tự đổi:

- **Trang hiện lên có chuyển động:** mỗi `Page` mờ dần và trượt lên 8px trong 200 ms khi được tạo. Trang nào muốn hiện ngay thì đặt `entrance: false`. Ảnh chụp và test nên đặt `Motion.reduced = true`, hoặc chờ khoảng 300 ms, để không bắt được lúc trang đang hiện.
- **Đường cong chuyển động:** hiệu ứng của kit dùng global `Curves` mới. Control tự viết của app có thể dùng `easing: Curves.decelerate;` (hoặc `standard`, `accelerate`) bằng cách import `Curves` từ `@cino-ui`. Đừng re-export `Curves` ở file `.slint` gốc của app, vì Slint không đưa kiểu `easing` sang Rust được và sẽ in cảnh báo.

Có thể bật thêm:

- **Bảng dữ liệu:** `DataTable` thay cho danh sách nhiều cột app tự dựng.
- **Ảnh cho trang web:** bật feature `render` rồi dùng `cino_ui::render` để vẽ các màn hình ra PNG sáng/tối × vi/en trên CI Linux, đúng tên mà `cino-themed` của web cần.

Lưu ý về độ nặng:

- **SmoothRect trong danh sách dài:** mỗi `SmoothRect` có `rim-stops` tạo khoảng 20 đến 30 phần tử con. Đừng đặt nó trong từng dòng của danh sách hàng trăm dòng. Dùng `Rectangle` có `border-radius` cho nền dòng, như `DataTable` làm.
- **Stack trên Windows:** Slint dựng component trên stack. Cửa sổ có nhiều trang và nhiều control có thể vượt stack 1 MB mặc định của luồng chính trên Windows, nhất là ở bản debug. Thêm vào `build.rs` của app:

  ```rust
  if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
      if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
          println!("cargo:rustc-link-arg-bins=/STACK:8388608");
      } else {
          println!("cargo:rustc-link-arg-bins=-Wl,--stack,8388608");
      }
  }
  ```

## 0.12.0 lên 0.12.1

Không phá tương thích, chỉ cần đổi số phiên bản. Icon kính kiểu Nét và Trong tự mịn hơn và rõ hơn. Icon riêng của app có `parts` có thể thêm `line` (và `line-fill`) là SVG một màu đen để được vẽ giống icon của kit; xem `tools/line_svg.py`.

## 0.11.x lên 0.12.0

Không phá tương thích, chỉ cần đổi số phiên bản. `@cino-ui` có thêm các tên `Checkbox`, `ComboBox`, `SearchBox`, `NumberBox`, `TooltipBubble`, `Expander`, `SelectorBar`, `Breadcrumb`, `CommandBar`, `CommandButton`, `CommandSeparator`, `EmptyState`, `Skeleton`, `Avatar`, `SidePane`, `WizardSteps`, `ActionBar`, `CompactShell`. Import theo tên nên không đụng component riêng của app, trừ khi app import cùng một tên từ hai nơi (ví dụ `ComboBox` của `std-widgets.slint`): đổi tên một bên bằng `as`. Gate G2 của `tools/gate_check.py` cũng báo lỗi nếu app tự `export component` trùng một tên mới. Có thể bật thêm:

- **Thay control tự viết:** hộp chọn, danh sách thả xuống, ô tìm, ô số, tab trên cùng, trạng thái rỗng của app chuyển sang bản của kit để có sẵn bàn phím, tên đọc và tương phản cao.
- **Bố cục mới:** xem mục 4 đến 7 trong docs/layouts.md.
- **Trang web:** `web/components.css` và `web/examples/` cho landing page.

## 0.11.1 lên 0.11.2

Không phá tương thích, chỉ cần đổi số phiên bản. Có thể bật thêm:

- **Chấm cập nhật kiểu Windows 11 trên icon khay:** thay `frame.render_on(&look, bar)` bằng `frame.render_badged(&look, bar, cino_ui::tray::Badge::Dot { fill: cino_ui::tray::DOT_BLUE })`. App đang tự vẽ chấm (hàm `paint_update_dot` riêng) xoá hàm đó và dùng của kit. Mũi tên xanh lá cũ vẫn là mặc định của `render_on`.
- **Tên cho ô nhập:** `TextField { label: Lang.t("...", "..."); }` thay vì để trình đọc màn hình đọc `placeholder`.
- **Trả focus khi đóng hộp thoại:** tự có với `PillButton`, `ValueRow`, `LinkRow`, `LinkText`. App đang tự gọi `take-focus()` sau khi đóng `Dialog` có thể bỏ đoạn đó, hoặc đặt `return-focus: false` để giữ cách cũ.

## 0.10 lên 0.11

### Phải sửa

- **`GlassSurface.fill` nay là `color`**, không còn là `brush`. Màu đặc vẫn chạy. Gradient phải đổi thành một màu.
- **Global `Icons` đổi tên thành `Cino`** (icon kit tự vẽ là `Cino`, icon Fluent là `Fluent`). Tên từng icon giữ nguyên: `Icons.home` thành `Cino.home`, và `import { Icons }` thành `import { Cino }`. Không còn tên `Icons`. `tools/upgrade_check.py` báo ERROR ở từng chỗ.
- **Nền và viền của `GlassSurface`, `StatTile`, `Dialog`, `ListSheet`, `DialogFrame`, `ContextMenu`, `Toast`, `NoticeStrip`, `CountdownPill` do một `SmoothRect` bên trong vẽ.** App nào tự đặt `background` hay `border-*` trên các component này sẽ thấy lớp của mình chồng lên trên: bỏ các thuộc tính đó.

### Nên sửa

- **Cỡ chữ đổi theo Fluent 2:** `fs-display` 26 lên 28px, `fs-page` 22 xuống 20px, `fs-heading` 13 lên 14px, `fs-sub` 12.5 xuống 12px. Không phải sửa code, nhưng xem lại chỗ nào canh theo chiều cao chữ cố định.
- **`Theme.font` giờ là đầu vào.** App đã đặt `default-font-family: Theme.font;` không phải sửa gì.
- **Màu nhấn:** đừng tô `Theme.accent` trực tiếp. Dùng `Theme.accent-fill` cho nền và `Theme.accent-text` cho chữ; cả hai đạt WCAG AA với mọi màu nhấn. Chữ trên nền nhấn dùng `Theme.on-accent` (đen ở chế độ tối).
- **`Theme.label3` không dùng cho chữ** (chỉ 4.0:1 ở chế độ sáng): dùng `Theme.label2`.
- **Icon điều hướng và nút:** đổi `Cino.*` (ảnh màu, trước 0.11 tên là `Icons`) sang `Fluent.*` (một màu) và đặt bản `-filled` làm `selected-icon`. Ảnh màu vẫn dùng được cho ô danh mục.
- **Tên cho trình đọc màn hình:** `Switch` và `Slider` app tự đặt trong hàng của mình cần `accessible-label`. `ToggleRow` tự lấy tiêu đề. `PowerButton.label`, `RingProgress.label`, `Swatch.name`, `AccentPicker.names` có giá trị mặc định nhưng nên đặt theo nội dung app.
- **`ContextMenu.dismissed()`:** đóng menu trong callback này để phím Esc có tác dụng.

### Có thể bật

- **Gói font** (`@cino-ui-fonts`): import một gói rồi đặt `Theme.font`, hoặc liệt kê các font trong `AppearanceGroup.fonts` để người dùng chọn. Xem DESIGN.md mục 3.
- **`cino_ui::bootstrap!`** thay đoạn Rust tự nối `Theme`, `Lang` và việc lưu lựa chọn giao diện. Re-export `Theme`, `Lang`, `AppearanceEvents` từ `@cino-ui` rồi gọi `let _kit = cino_ui::bootstrap!(ui, "ten-app");`. App mẫu: `examples/starter`.
- **Tương phản cao và cỡ chữ Windows** (`Theme.high-contrast`, `Theme.contrast-colors`, `Theme.text-scale`): `bootstrap!` tự theo. Không dùng `bootstrap!` thì đọc `cino_ui::windows::contrast_palette()` và `text_scale_factor()`.
- **`Dialog.primary-index` và `cancel-index`:** mặc định giữ như cũ (nút cuối là nút chính, Esc chọn nút đầu). Đặt `primary-index: 0` để theo thứ tự Fluent.
- **`NavigationView`** thay `Sidebar` + `SidebarItem` tự ghép: thanh điều hướng tự thu thành thanh icon rồi nút menu khi cửa sổ hẹp. Xem [layouts.md](layouts.md). `Sidebar` cũ vẫn chạy.
- **Logo và icon khay theo theme:** `AccentLogo` tự đổi ô nền và đầu ombre theo theme (đặt `follow-theme: false` để giữ kiểu than cũ). Icon khay: thay `frame.render(&look)` bằng `frame.render_on(&look, Taskbar::from_light(cino_ui::windows::taskbar_prefers_light()))` và vẽ lại khi Windows đổi màu (WM_SETTINGCHANGE "ImmersiveColorSet").
- **`PageHeader`** đặt trên `Page` để tiêu đề và nút hành động đứng yên khi trang cuộn.
