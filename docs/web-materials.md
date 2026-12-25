# Chất liệu trên web

[English](web-materials.en.md)

Bảy chất liệu của kit cho web app: `porcelain`, `glass`, `paper`, `ink`, `christmas`, `tet`, `cinder`. Trang giữ nguyên các class của `app.css` và `components.css`, chỉ thêm một thuộc tính.

```html
<html lang="vi" data-cino-material="porcelain">
<head>
  <link rel="stylesheet" href="cino-ui/tokens.css">
  <link rel="stylesheet" href="cino-ui/base.css">
  <link rel="stylesheet" href="cino-ui/app.css">
  <link rel="stylesheet" href="cino-ui/materials/material.css">
  <link rel="stylesheet" href="cino-ui/materials/porcelain.css">
  <script src="cino-ui/materials/material.js" defer></script>
</head>
<body class="cino-app">
  <div class="cino-painting"></div>
```

Xem ngay: [`web/examples/budget.html`](../web/examples/budget.html) là một app hoàn chỉnh, [`web/examples/materials.html`](../web/examples/materials.html) là các control thường dùng.

## Có gì

| File | Việc |
|---|---|
| `material.css` | Ghép các mảnh vào nút, thẻ, ô nhập, công tắc |
| `<tên>.css` | Màu, bo góc và phản ứng của một chất liệu. Nạp những chất liệu cho người dùng chọn |
| `material.js` | Phản ứng khi chạm, giọt kính, hơi ấm của than, nhớ lựa chọn. Thiếu nó trang vẫn dùng được |
| `holders.js` | `<cino-holder>`, số lượng dưới dạng đồ vật trong bình, hũ, túi. Không bắt buộc |

Trình duyệt chỉ tải hình của chất liệu đang dùng: 12 đến 88 KB cho nút và thẻ, thêm 17 đến 111 KB nếu trang có cảnh nền.

## Phần tự làm

| Class | Dùng cho |
|---|---|
| `cino-piece-card` | Tấm có chữ nằm trên |
| `cino-piece-off` | Nút thường |
| `cino-piece-key` | Nút chính, hoặc chỗ đang chọn |
| `cino-piece-well` | Rãnh bọc một `<input>` |
| `cino-floating` | Mảnh nổi trên chữ khác: kính sẽ đặc lại |
| `cino-painting` | Cảnh nền, là `<div>` rỗng đứng đầu `<body>`. Đổi `--cino-look` từ -5 tới 5 để mắt nhìn dời theo |
| `cino-on-painting` | Chữ nằm thẳng trên trời của cảnh, phía trên cao |

Chữ thấp hơn phần trời thì đặt lên thẻ. Bóng của mỗi mảnh ra ngoài mép 23 px, nên khối bao quanh đừng cắt sát.

## Chọn chất liệu

```html
<button class="cino-tile" type="button" data-cino-set-material="glass"><span>Kính</span></button>
```

`material.js` đổi chất liệu, đặt `aria-pressed` và nhớ cho lần sau. Từ script: `CinoMaterial.set("ink")`, `CinoMaterial.get()`, `CinoMaterial.onChange(fn)`. Sáng tối vẫn do `theme.js` lo. Để tất cả sau một nút, như trong `budget.html`.

Màu nhấn đi theo chất liệu. Riêng Cinder có năm màu lửa qua `data-accent`: cam khi để trống, `red`, `green`, `blue`, `violet`.

## Phản ứng

Mỗi chất liệu trả lời một kiểu, theo `themes/<tên>/theory.md`: men tràn, sáng lan, góc giấy gấp, mực loang, mũi len đổi màu, sơn được mài, than ấm lên rồi nguội.

- **Giọt kính** tự chạy theo tab và `cino-segmented`. Tab lớn thì đặt `data-cino-glide-to` ở phần chữ. Không muốn thì `data-cino-glide="off"`. Bàn phím số đặt `data-cino-drop` để giọt nổi lên trên phím đang giữ.
- Giọt bẻ cong hình thật ở Chrome và Edge. Trình duyệt khác thấy viền của giọt.
- Không có gì chạy khi trang đứng yên, và không gì chuyển động khi máy bật giảm chuyển động.

## Đồ đựng

```html
<button type="button">
  <cino-holder value="0.4"></cino-holder>
  <b>Ăn uống</b> 1.835.000 đ
</button>
<script src="cino-ui/materials/holders.js" defer></script>
```

`value` từ 0 tới 1. Đổi giá trị thì đồ rơi vào hoặc nhảy ra. `selected` cho cái đang xem, than sẽ hồng lên. `--cino-holder-scale` chỉnh cỡ, 1 là 120 x 188 px.

Mỗi chất liệu có đồ của nó: bình gạo, hũ kẹo, túi cà phê, lọ mực, hộp bánh, bao lì xì, bếp than. Hình không thay được con số, luôn viết số bên cạnh. Hợp với ngân sách, dung lượng, tiến độ gom góp; không hợp với số cần so chính xác, lúc đó dùng biểu đồ hoặc bảng.

## Trên điện thoại

`mobile.css` cần thêm `web/materials/mobile.css` sau file của chất liệu: thanh dưới, thanh bên, nút nổi, bảng kéo và nút trên thanh thành miếng của chất liệu đang dùng. Mẫu: [`web/examples/mobile.html`](../web/examples/mobile.html).

## Trong email

`python tools/web_email.py --material porcelain --out <thư mục>` làm cả 19 mẫu theo một chất liệu, sáng và tối. Xem [`web/email/README.md`](../web/email/README.md).

## Trên landing

`landing.css` dùng cùng thuộc tính đó: nền trang lấy màu của chất liệu. Trang dùng chất liệu nào thì để nút tải cũng bằng chất liệu đó: `cino-piece-key` cạnh `cino-lp-cta` là đủ. `season.js` phủ Giáng sinh và Tết lên chất liệu bất kỳ trong mùa. Xem [`web/examples/landing-cinder.html`](../web/examples/landing-cinder.html) và [hướng dẫn web](../web/README.md).

## Đã thử tới đâu

Bản này xem trong Chromium, cỡ máy tính và 390 px. Chưa thử trên Safari, Firefox và điện thoại thật.

## Thêm hoặc sửa một chất liệu

Số nằm ở `themes/<tên>/theme.json`, phản ứng trên web ở `themes/<tên>/web.css`. `python tools/web_materials.py` viết ra CSS, thêm `draw` để kit vẽ lại hình. CI báo lỗi khi file cũ hoặc thiếu hình.
