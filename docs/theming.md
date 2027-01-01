# Giao diện

**Tiếng Việt** · [English](theming.en.md)

Mọi màu, cỡ chữ và khoảng cách nằm trong global `Theme`. App chỉ đặt vài đầu vào, phần còn lại `Theme` tự tính. Người dùng đổi các đầu vào này qua `AppearanceGroup`, và `bootstrap!` lưu lại giúp bạn.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="images/settings-dark-vi.webp">
  <img src="images/settings-light-vi.webp" alt="Các lựa chọn giao diện trong trang cài đặt">
</picture>

## Đầu vào

| Đầu vào | Kiểu | Mặc định | Tác dụng |
|---|---|---|---|
| `dark` | bật/tắt | `true` | Chế độ tối |
| `accent` | màu | `#0a7aff` | Màu nhấn |
| `font` | chuỗi | `"Inter"` | Phông chữ |
| `classic` | bật/tắt | `false` | Giao diện Classic, không dùng chất liệu. Xem [Classic](#classic) |
| `compact` | bật/tắt | `false` | Mật độ gọn: nút 28px |
| `touch` | bật/tắt | `false` | Mật độ cho ngón tay: nút 44px. Mạnh hơn `compact` |
| `frosted` | bật/tắt | `false` | Nền mờ: Mica của Windows 11 |
| `high-contrast` | bật/tắt | `false` | Tương phản cao |
| `contrast-colors` | struct | bảng Aquatic | Tám màu hệ thống khi bật tương phản cao |
| `text-scale` | 1.0 đến 2.25 | `1.0` | Cỡ chữ theo Windows |
| `reduced-transparency` | bật/tắt | `false` | Bỏ kính và nền trong suốt |
| `mica-active` | bật/tắt | `false` | App đặt sau khi Mica đã áp xong |

Năm đầu vào cuối do hệ thống quyết định. `bootstrap!` đặt bốn cái đầu trong số đó; `mica-active` do app đặt, xem [Cửa sổ Windows](windows.md#nền-mờ-và-mica).

Đặt mật độ một lần lúc mở app. Một cửa sổ chỉ nên có một mật độ.

## Màu

Trong component của app, luôn lấy màu từ `Theme`, đừng viết mã màu. Như vậy app tự đúng ở sáng, tối và tương phản cao.

| Nhóm | Token | Tối | Sáng |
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
| Vòng focus | `focus-ring` | `#ffffff` | `#000000` |

Bảng trên là giá trị của Cinder với màu nhấn mặc định. App dùng chất liệu thì lấy màu từ `Material`, xem [Chất liệu](materials.md).

Ba điều dễ nhầm:

- **Đừng tô `Theme.accent` trực tiếp.** Dùng `accent-fill` cho nền, `accent-text` cho chữ, `on-accent` cho chữ trên nền nhấn. Kit chỉnh độ sáng để chữ đọc được với mọi màu nhấn.
- **`label3` không dùng cho chữ.** Nó chỉ đủ rõ cho mũi tên và icon phụ. Chữ phụ dùng `label2`.
- **Màu trạng thái có hai bản.** `success`, `warning`, `danger` cho nền; thêm `-text` khi dùng cho chữ.

Kit có sẵn sáu màu nhấn trong `Theme.accents`: `#0a7aff`, `#34c759`, `#ff9500`, `#ff375f`, `#af52de`, `#85ced1`. Bên Rust là `cino_ui::color::ACCENTS`.

## Classic

Classic là giao diện phẳng, sạch, không mang chất liệu: nền trắng hoặc than, nút nổi nhẹ có mép trên sáng, một màu nhấn đậm đi với chữ trắng hoặc một màu nhấn nhạt đi với chữ tối, nút cao 28px và chữ 13px. Bật bằng một dòng:

```rust
ui.global::<Theme>().set_classic(true);
```

Khi bật, mọi component tự đổi và chất liệu nghỉ: `Material.drawn` là `false`, cảnh và giọt kính không vẽ. Tắt đi thì app trở lại chất liệu cũ, nên có thể đặt Classic cạnh các chất liệu trong ô chọn giao diện. Mặc định là tắt.

- **Màu nhấn:** `Theme.accents` đổi sang năm sắc đậm `#1a66e0`, `#1a7741`, `#b54a08`, `#c62a62`, `#8044cf` và xanh nước `#85ced1`. Màu chính của Classic là xanh nước: lúc người dùng chưa chọn, app đặt `Theme.accent` bằng `Theme.accent-first`. App đặt màu khác thì kit tự hạ độ sáng cho chữ trắng đọc được.
- **Màu nhấn nhạt** như xanh nước hay vàng giữ nguyên sắc và mang chữ tối (`Theme.accent-bright` là `true`). Viền, công tắc và vạch trên nền trắng dùng sắc đậm hơn của nó, `Theme.accent-track`. Nền cần chữ trắng thì dùng `Theme.accent-deep`.
- **Vạch và chấm** không có chữ ở trên dùng `Theme.accent-mark`, sáng hơn `accent-fill` ở bản tối.
- **Mật độ:** luôn gọn như `compact`, trừ khi bật `touch`.
- **Component riêng của app:** vẽ nút bằng `ClassicKey`, ô màu cho danh mục hay dịch vụ bằng `IconTile`. Hỏi `Theme.crafted` để biết phần nổi có được vẽ không; nó tắt khi Windows bật tương phản cao.
- **Có bản cập nhật:** đặt `UpdateButton` ở chỗ cửa sổ chính luôn thấy. Bấm là tải và cài ngay, không mở trang web.

Bản web nằm ở `web/classic.css`, bật bằng `<html data-look="classic">`.

## Cỡ, khoảng cách và bo góc

| Nhóm | Token | Giá trị |
|---|---|---|
| Khoảng cách | `sp-1`, `sp-2`, `sp-3`, `sp-4`, `sp-6`, `sp-8` | 4, 8, 12, 16, 24, 32px |
| Chiều cao nút và ô nhập | `h-control` | 32px, gọn 28px, chạm 44px |
| Chiều cao mục danh sách | `h-item` | 36px, gọn 32px, chạm 48px |
| Chiều cao hàng tab và thanh lệnh | `h-bar` | 40px, gọn 36px, chạm 52px |
| Bề rộng cột chữ | `content-max` | 760px |
| Bề rộng danh sách và bảng | `content-wide` | 1200px |
| Bo góc | `r-control`, `r-group`, `r-popup`, `r-hero` | 8, 12, 12, 14px |
| Bo góc cửa sổ | `r-window`, `r-window-small` | 8, 4px |

Control tự viết nên cao `Theme.h-control + Theme.line-grow`. Phần `line-grow` chừa chỗ khi người dùng phóng to chữ.

## Chữ

| Token | Cỡ | Dùng cho |
|---|---|---|
| `fs-title-large` | 40px | Màn chào, số rất lớn |
| `fs-display` | 28px | Con số lớn, tiêu đề trạng thái |
| `fs-page`, `fs-subtitle` | 20px | Tiêu đề trang, tiêu đề mục lớn |
| `fs-title` | 18px | Tiêu đề cửa sổ và hộp thoại |
| `fs-body` | 14px | Nội dung |
| `fs-heading` | 14px | Tiêu đề nhóm, đậm 600 |
| `fs-sub`, `fs-caption` | 12px | Phụ đề, nhãn. Không chữ nào nhỏ hơn mức này |

Khi chữ xuống dòng, đặt `line-height-factor` bằng `lh-title`, `lh-body` hoặc `lh-sub` để dấu tiếng Việt không đè nhau.

### Đổi phông

Inter có sẵn trong kit. Phông khác phải import, và app chỉ nhúng phông nó import:

| Gói | Import | Dung lượng | Hợp với |
|---|---|---|---|
| Be Vietnam Pro | `import { BeVietnamPro } from "@cino-ui-fonts/be-vietnam-pro.slint";` | 300 KB | Tiêu đề và thương hiệu, do người Việt thiết kế |
| IBM Plex Sans | `import { IbmPlexSans } from "@cino-ui-fonts/ibm-plex-sans.slint";` | 364 KB | Công cụ kỹ thuật, phân biệt rõ I l 1 |
| Noto Sans | `import { NotoSans } from "@cino-ui-fonts/noto-sans.slint";` | 316 KB | Trung tính, dấu nằm gọn trong dòng |
| Lexend | `import { Lexend } from "@cino-ui-fonts/lexend.slint";` | 224 KB | Trợ năng: chữ rộng, dễ đọc |
| Geist | `import { Geist } from "@cino-ui-fonts/geist.slint";` | 236 KB | Kiểu hiện đại của công cụ lập trình |
| Segoe UI Variable | không cần import | 0 KB | Đặt `Theme.font = "Segoe UI Variable Text"` để giống app hệ thống Windows 11 |

```slint
import { BeVietnamPro } from "@cino-ui-fonts/be-vietnam-pro.slint";
```

Rồi đặt `Theme.font = BeVietnamPro.family`. Muốn người dùng tự chọn, liệt kê phông trong `AppearanceGroup.fonts`.

## Biểu tượng

| Bộ | Dùng cho |
|---|---|
| `Fluent` | Điều hướng, nút, control. Một màu, theo chủ đề và màu nhấn |
| `Cino` | Ô danh mục và loại tệp. Nhiều màu, giữ nguyên màu |

`Fluent` có 61 icon, mỗi icon có bản thường và bản đặc: `Fluent.home`, `Fluent.home-filled`. Mục đang chọn dùng bản đặc. Danh sách nằm trong [`icons.txt`](../ui/glyphs/fluent/icons.txt).

Thiếu icon thì tạo file riêng cho app từ gói `@fluentui/svg-icons`:

```bash
python tools/fluent_icons.py --package <thư mục gói> --list <danh sách của app> --out <file.slint>
```

`Cino.chrome` và `Cino.firefox` là thương hiệu của Google và Mozilla. Chỉ dùng chúng cạnh tên trình duyệt để nói app chạy được với trình duyệt đó. Đừng đổi màu, kéo giãn hay dùng làm icon app.

## Tương phản cao và cỡ chữ

Windows có chủ đề tương phản cho người khó nhìn. Khi bật, kit chỉ vẽ bằng tám màu của hệ thống, bỏ bóng, chuyển màu và trong suốt. Cỡ chữ của Windows nhân lên mọi cỡ trong kit, và control cao thêm để chữ không bị cắt.

`bootstrap!` lo cả hai. Nếu tự nối, đọc như sau, trong callback của `cino_ui::prefs::watch_os`:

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
ui.global::<Motion>().set_reduced(!cino_ui::windows::is_animation_enabled());
```

## Kit bảo đảm gì về độ tương phản

`tools/contrast.py` đọc thẳng `ui/theme.slint` và chạy trong CI. Nó chặn khi:

- chữ chính và chữ phụ của Cinder dưới 4,5:1;
- chữ trên nền nhấn dưới 4,5:1, với cả năm màu có sẵn và mọi sắc độ khác;
- biên của control dưới 3:1;
- các mức trên của Classic, tính cả chữ trắng ở đầu sáng của nút nhấn, với năm màu có sẵn và mọi sắc độ khác.

Với kính nhìn xuyên ra desktop, chữ trên thẻ đạt 4,5:1 trên mọi hình nền ở mọi mức `Material.clarity`, xem [Kính](glass.md).
