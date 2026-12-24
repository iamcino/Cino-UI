# Thiết kế

**Tiếng Việt** · [English](DESIGN.en.md)

> `Cargo.toml`: `cino-ui` `0.18.0` (`v0.18.0`). Slint `1.19.1` (`compat-1-2`).

Trang này giải thích vì sao kit được làm như hiện nay, cho người sửa kit hoặc tự viết component trên nền kit. Cách dùng nằm ở [Giao diện](theming.md), [Component](components.md) và [Cửa sổ Windows](windows.md).

## Nguyên tắc

1. **Kit lo phần nền, app lo màn hình.** Kit có màu, control, hộp thoại, bố cục và khung cửa sổ. Màn hình nghiệp vụ, chữ và logic là của app.
2. **Ít đầu vào.** App chỉ đặt vài giá trị trong `Theme`, mọi màu và cỡ khác được tính ra. Nhờ vậy đổi chủ đề không bao giờ làm lệch một chỗ nào.
3. **Dùng được với mọi người.** Bàn phím, trình đọc màn hình, tương phản cao và cỡ chữ lớn là phần có sẵn của từng component, không phải tùy chọn.
4. **Hai ngôn ngữ ngang nhau.** Chuỗi mặc định đi qua `Lang.t(vi, en)`, và app ghi đè được.
5. **Tốt lên từ app thật.** Component làm trong một app mà app khác dùng được thì đưa về kit.
6. **Không thu thập dữ liệu, không quảng cáo.**

## Màu

- **Thêm màu mới** thì thêm một `out property` trong `ui/theme.slint`, tính từ đầu vào đã có. Không viết mã màu trong component. Đầu vào mới cần chủ repo đồng ý.
- **Chữ đạt 4,5:1**, kể cả chữ phụ. Icon có nghĩa, biên control và vòng focus đạt 3:1. `tools/contrast.py` kiểm tra các cặp chính trên theme thật.
- **Màu nhấn do người dùng chọn**, nên không thể tin rằng chữ trắng luôn đọc được. `accent-fill` và `accent-text` chỉnh độ sáng của màu nhấn, `on-accent` chọn màu chữ hợp với nền đó.
- **Token có alpha** (`label2`, `label3`, `separator`, `sidebar-sel`, `sidebar-hover`, `scrim`, `shadow`, và mọi bề mặt kính) phải được đo sau khi ghép lên nền thật.
- **Trạng thái không đổi kích thước.** Rê chuột, nhấn, chọn hay tắt chỉ đổi màu, nên bố cục không nhảy.

### Vòng focus

Vòng focus trắng ở chế độ tối và đen ở chế độ sáng, để đạt 3:1 trên cả nền nhấn lẫn nền thường. Nó chỉ hiện khi người dùng đi bằng bàn phím, và ẩn khi dùng chuột. Đừng để phần tử cha cắt mất vòng này.

### Hai chủ đề, một bố cục

Cinder là bề mặt đặc kiểu Windows 11. Liquid Glass là bề mặt trong mờ. Hai chủ đề dùng chung vị trí, khoảng cách và bo góc, để người dùng đổi chủ đề mà không phải tìm lại chỗ. Riêng nút, `Segmented` và `Badge` có dạng viên thuốc ở Liquid Glass. Xem [Liquid Glass](liquid-glass.md).

## Vùng bấm và mật độ

- **Vùng bấm nhỏ nhất là 28px**, tính theo vùng nhận chuột chứ không theo hình icon. Mật độ gọn dừng đúng ở mức này.
- **Mật độ chạm là 44px**, theo khuyến nghị của Apple; mục danh sách 48px theo Material.
- **Khoảng cách theo lưới 4px.** Khoảng giữa các nhóm lớn hơn khoảng trong nhóm.
- **Một cửa sổ, một mật độ.**

## Chữ

| Token | Cỡ | Bậc Fluent 2 |
|---|---|---|
| `fs-title-large` | 40px | Title Large |
| `fs-display` | 28px | Title |
| `fs-page`, `fs-subtitle` | 20px | Subtitle |
| `fs-title` | 18px | Body Large |
| `fs-body` | 14px | Body |
| `fs-heading` | 14px, đậm 600 | Body Strong |
| `fs-sub`, `fs-caption` | 12px | Caption |

- **Inter là phông mặc định** vì chữ số rộng đều nhau, nét rõ ở cỡ nhỏ trên Windows, và dấu tiếng Việt chồng tầng vẫn nằm gọn trong dòng. Bốn độ đậm 400, 500, 600, 700 được cắt còn chữ Latin và tiếng Việt, khoảng 89 KB mỗi tệp.
- **Không chữ nào nhỏ hơn 12px.**
- **Giãn dòng** là 1.25 cho tiêu đề, 1.3 cho nội dung và 1.36 cho chữ phụ, vì hộp dòng của Inter đã cao 1.21em. Be Vietnam Pro cộng thêm 0.08.
- **Phông khác được bù cỡ** để 14px trông to bằng 14px của Inter: IBM Plex Sans 1.05, Lexend 1.04, Be Vietnam Pro và Geist 1.03, Noto Sans 1.02.
- **Độ đậm:** 400 cho nội dung, 500 cho giá trị, 600 cho tiêu đề, tên nhóm và nút. Bản thân kit không còn dùng 700.
- **Số thay đổi liên tục** như tốc độ, dung lượng, thời gian cần cột rộng cố định và canh phải, để chữ không rung.
- **Chữ dài** phải xuống dòng hoặc có cách xem đủ, không bị cắt im lặng.

## Biểu tượng

- **`Fluent`** là icon một màu cho điều hướng, nút và control. Nó đổi màu theo `Icon.color`. Mục đang chọn chuyển sang bản đặc thay vì tô lại màu.
- **`Cino`** là icon nhiều màu cho ô danh mục và loại tệp. Màu của nó cố định; mục đang chọn nhận ra nhờ nền dòng và chữ đậm.
- Không dùng hai bộ cho cùng một vai trò trên một màn hình.
- Icon tắt mờ đi còn 45%.

Nguồn và mã băm của icon Fluent nằm ở [`FLUENT-PROVENANCE.md`](../ui/glyphs/sources/FLUENT-PROVENANCE.md).

## Chuyển động

Mọi thời lượng đọc từ `Motion`, không viết số trong component. Nhờ vậy `Motion.reduced` tắt được toàn bộ chuyển động cùng lúc.

| Token | Thời lượng | Dùng cho |
|---|---|---|
| `Motion.fast` | 90ms | Rê chuột, nhấn |
| `Motion.base` | 160ms | Đổi trạng thái, chọn mục |
| `Motion.enter` | 200ms | Trang và popup hiện ra, trượt lên `Motion.rise` 8px |
| `Motion.slow` | 260ms | Núm công tắc và thanh trượt, trang con trượt vào |

Đường cong: `Curves.decelerate` khi hiện, `Curves.standard` khi di chuyển, `Curves.accelerate` khi ẩn. Đếm ngược và chấm đang tải là nội dung, nên không đi qua `Motion`.

Chỉ thứ thay đổi mới chuyển động, và nó đi từ chỗ cũ: vạch đánh dấu trượt sang mục mới, hàng mở ngay tại chỗ, chữ số lăn. Mỗi chất liệu đáp lại ngón tay theo cách riêng; các thời lượng đó nằm trong global `Material`. Quy tắc và lý do nằm ở [skill cino-ui-motion](../tools/skills/cino-ui-motion/SKILL.md).

## Khung cửa sổ

- **Kit tự vẽ khung nhưng trả lời Windows như khung thật.** Kit cho Windows biết điểm nào là tiêu đề, nút hay cạnh, nên kéo, đổi cỡ và Snap Layouts chạy tự nhiên.
- **Góc có hai cách bo.** Bo bằng Windows cho mép mịn và bóng, nhưng máy ảo và Windows 10 không có. Cắt bằng vùng cửa sổ thì tròn ở mọi nơi, nhưng mép hơi răng cưa và không có bóng. `CornerMode::Auto` chọn giúp.
- **Kit không trong suốt cho tới khi nền đã áp xong.** Mica chỉ hiện khi app đặt `mica-active`, để cửa sổ không bao giờ trống nền.
- **Hàng tiêu đề để kéo.** Mọi thứ bấm được nằm bên dưới. Nút đóng dùng màu đỏ chuẩn `#c42b1c` của Windows.
- **Không kéo theo renderer nào.** App chọn FemtoVG, Skia hoặc software, và chỉ trả giá cho thứ mình chọn. Chỉ Skia làm mờ được phần bên trong app.

## Tên gọi

- Khóa thư viện là `@cino-ui`. Global giữ tên ngắn: `Theme`, `Lang`, `Motion`, `Fluent`, `Cino`.
- Token viết kiểu `kebab-case`: `window-bg`, `label2`.
- Bản mới chỉ thêm thì tăng số cuối. Đổi tên, xóa hoặc đổi nghĩa thì tăng số giữa, và có mục trong [Nâng phiên bản](UPGRADING.md).

## Dung lượng bản phát hành

Cấu hình khuyến nghị, đặt ở `Cargo.toml` gốc của workspace:

```toml
[profile.release]
opt-level = "z"
lto = true
codegen-units = 1
strip = true
```

Đo trên gallery ngày 2026-12-09:

| Bản dựng | Dung lượng exe | Thời gian build |
|---|---|---|
| Mặc định | 20,17 MB | 227 s |
| Renderer software | 19,10 MB | 164 s |
| Cấu hình trên, FemtoVG | 9,80 MB | 190 s |
| Cấu hình trên, software | 9,28 MB | 202 s |

- App lớn sẽ build lâu hơn vì `lto` và `codegen-units = 1`.
- Giữ một bản chưa `strip` khi phát hành, để đọc được báo cáo lỗi.
- Kit không đặt `panic = "abort"`, vì nó đổi cách app xử lý lỗi. App tự quyết định.
- Chọn renderer software để không phụ thuộc driver đồ họa, không phải để giảm dung lượng: nó tốn CPU và pin hơn khi cuộn.
