# Thuyết trình

**Tiếng Việt** · [English](slides.en.md)

Một tệp JSON thành hai bản: tệp PowerPoint sửa được, và một trang web chiếu ngay trong trình duyệt. Cả bài là một bức tranh bằng chất liệu của kit, mỗi slide là một chỗ trong tranh, chuyển slide là camera đi tới chỗ kế tiếp.

## Làm một bài

```json
{
  "title": "Báo cáo tháng 12",
  "author": "Cino",
  "material": "paper",
  "slides": [
    { "kind": "cover", "title": "Tháng 12 nhẹ hơn", "sub": "Báo cáo cho cả đội" },
    { "kind": "chart", "title": "App mẫu nhẹ đi 7,5 MB",
      "text": "Slint không còn chép lại component ở mỗi chỗ dùng.",
      "chart": { "type": "columns", "unit": "MB", "labels": ["Trước", "Sau"], "values": [34.1, 26.6], "mark": 2 },
      "notes": "Đo trên cùng một máy." },
    { "kind": "end", "title": "Hỏi gì cũng được" }
  ]
}
```

```
pip install pillow python-pptx
python tools/deck.py talk.json --out out
python tools/deck.py talk.json --out out --material ink --dark --lang en
```

Công cụ nằm trong repo, không nằm trong app của bạn: tải repo ở một tag rồi chạy. Bài mẫu đủ các ý chính: [`web/slides/specs/sample.json`](../web/slides/specs/sample.json).

- `material`: `porcelain`, `glass`, `paper`, `ink`, `christmas`, `tet`, `cinder`. `"dark": true` là bản tối. `--material` và `--dark` trên dòng lệnh thay cho tệp.
- Chữ nào cũng viết được hai thứ tiếng: `{ "vi": "…", "en": "…" }`, chọn bằng `--lang`.
- `--only pptx` hoặc `--only web` khi chỉ cần một bản.

## Các kiểu slide

| `kind` | Cần có | Có thể thêm | Dùng khi |
|---|---|---|---|
| `cover` | `title` | `sub` | Mở bài |
| `section` | `title` | `sub` | Sang phần mới |
| `words` | `title` | `sub` | Một câu đáng nhớ |
| `cards` | `title`, `cards` (2 đến 4) | `sub` | Vài ý ngang hàng, hoặc các bước |
| `chart` | `title`, `chart` | `text` | Số liệu; có `text` thì chữ bên trái, biểu đồ bên phải |
| `number` | `value`, `title` | `text` | Một con số nói lên tất cả |
| `table` | `title`, `rows` (2 đến 8 hàng, 2 đến 5 cột) | `mark` | So sánh; hàng đầu là tên cột |
| `picture` | `title`, `src`, `alt` | `text` | Ảnh chụp app, ảnh thật |
| `end` | `title` | `sub` | Câu cuối và chỗ tìm bạn |

- Slide nào cũng nhận `notes`: lời của người nói.
- Một thẻ có `title`, và có thể có `text`, `key` (một hoặc hai chữ trên phím, mặc định là số thứ tự).
- Biểu đồ có `type` (`columns`, `bars`, `line`), `unit`, `labels`, `values`. `mark` tô chất liệu cho một hoặc vài cột, các cột khác lùi lại. `decimals` là số chữ số lẻ, để trống thì giữ đúng số bạn viết.
- Chữ dài quá chỗ của nó là lỗi, kèm số slide và số dòng vừa được. Công cụ không tự thu nhỏ chữ: hãy bớt chữ hoặc tách slide.

## Bản PowerPoint

- Chữ, bảng, biểu đồ, notes đều là đồ thật của PowerPoint: bấm vào là sửa, biểu đồ có bảng số bên trong.
- Màu nằm trong theme của tệp, mỗi kiểu slide là một layout. Thêm slide mới từ các layout đó thì vẫn đúng kiểu.
- Chuyển slide dùng Morph (PowerPoint 2019 trở lên và Microsoft 365). Bản cũ hơn thì mờ dần.
- Font Be Vietnam Pro được nhúng trong tệp. Chương trình không đọc font nhúng, như LibreOffice đời cũ, sẽ dùng font khác: hãy cài font trong `ui/fonts/be-vietnam-pro`.

## Bản web

Một tệp `.html` duy nhất, mở được khi không có mạng, không gửi gì đi đâu.

| Phím | Việc |
|---|---|
| `→`, dấu cách, vuốt trái | Slide sau |
| `←`, vuốt phải | Slide trước |
| `Home`, `End` | Slide đầu, slide cuối |
| `F` | Toàn màn hình |
| `S` | Màn hình người nói: slide đang chiếu, notes, đồng hồ, tên slide kế tiếp. Bấm ở cửa sổ nào thì cả hai cùng chuyển |

- Ra PDF: in trang (`Ctrl+P`), chọn "Lưu thành PDF". Mỗi slide một trang, đủ hình.
- Ai bật giảm chuyển động thì slide hiện thẳng, camera không chạy.

## Viết một bài hay

1. Mỗi slide một ý, tiêu đề nói luôn ý đó: "App mẫu nhẹ đi 7,5 MB", không phải "Dung lượng".
2. Đọc riêng các tiêu đề từ đầu tới cuối. Chúng phải thành một câu chuyện.
3. Điều cần nói thêm để vào `notes`, đừng để lên slide.
4. Con số nào cũng phải có nguồn; ghi nguồn trong `notes`.
5. Chọn một chất liệu cho cả bài, theo người nghe và chỗ chiếu. Phòng sáng thì bản sáng.

## Vẽ lại tranh

Tranh, thẻ, phím và cột do kit vẽ ([`src/draw/scene/deck.rs`](../src/draw/scene/deck.rs)) và nằm sẵn trong `web/slides/art`. Khi một cảnh hoặc chất liệu đổi, chạy `python tools/deck_art.py`, rồi `python tools/deck.py --selftest`: nó so màu với `ui/material.slint` và đo độ tương phản của chữ trên tranh.
