# Build và kiểm tra

**Tiếng Việt** · [English](BUILD.en.md)

Dành cho người sửa kit. Nếu bạn chỉ dùng kit trong app, xem [Bắt đầu](getting-started.md).

## Cần gì

- **Rust 1.101** trở lên.
- **Python 3.** Các công cụ kiểm tra chỉ dùng thư viện chuẩn.
- **Linux:** `libfontconfig1-dev`.
- **Tùy chọn:** `Pillow` cho `docs_images.py`; `Pillow`, `numpy` và `rsvg-convert` cho `make_icons.py`; toolchain C++ khi build Skia.

## Build và chạy test

```bash
cargo build --workspace
cargo test --workspace
cargo check --all-features
```

App điện thoại mẫu nằm ngoài workspace, nên chạy riêng trong `examples/mobile`. Cách build APK có trong [README của nó](../examples/mobile/README.md).

Máy ít RAM thì thêm `-j1` khi build gallery.

## Gallery

```bash
cargo run -p cino-ui-gallery
```

Các biến môi trường sau đặt trạng thái lúc mở:

| Biến | Giá trị | Tác dụng |
|---|---|---|
| `GALLERY_PAGE` | `0` đến `7` | Trang mở đầu: Điều khiển, Danh sách, Hộp thoại, Biểu tượng, Giao diện, Bố cục, Nhập liệu, Di động |
| `GALLERY_LIGHT` | có là bật | Chế độ sáng |
| `GALLERY_EN` | có là bật | Tiếng Anh |
| `GALLERY_ACCENT` | `#rrggbb` | Màu nhấn |
| `GALLERY_FONT` | tên phông | Phông chữ |
| `GALLERY_COMPACT` | `1` | Mật độ gọn |
| `GALLERY_TOUCH` | `1` | Mật độ chạm |
| `GALLERY_FROSTED` | có là bật | Nền mờ |
| `GALLERY_HC` | `dark`, `light` | Tương phản cao |
| `GALLERY_TEXT_SCALE` | `1.0` đến `2.25` | Cỡ chữ |
| `GALLERY_DIALOG`, `GALLERY_SHEET` | có là bật | Mở sẵn hộp thoại hoặc bảng danh sách |
| `GALLERY_SNAPSHOT` | tệp `.png` | Chụp cửa sổ rồi thoát; `GALLERY_SIZE=1100x760` đặt cỡ |

Phần mờ bên trong app cần Skia: đặt thêm `SLINT_BACKEND=winit-skia`.

### Render ra ảnh

Không cần màn hình, chạy được trên Linux:

```bash
cargo run -p cino-ui-gallery -- --render shots --pages controls,inputs --size 1100x760 --scale 2
```

Mỗi trang ra bốn ảnh: sáng, tối, tiếng Việt, tiếng Anh. Thêm `--compact` hoặc `--touch` để đổi mật độ, `--text 2.25` cho cỡ chữ, `--material 0` tới `6` để mọi trang mặc chất liệu đó. App cũng làm được như vậy với feature `render`.

Ảnh trong README và tài liệu vẽ bằng một lệnh, chạy lại khi giao diện kit đổi:

```bash
python tools/docs_images.py
```

### Chụp trên Windows

```bash
cargo run -p cino-ui-gallery -- --page chrome --theme dark --lang en --freeze --out shot.png
```

`--page` nhận `chrome`, `contrast`, `vi-stress`, `focus`, `components` hoặc `icons`. Thêm `--gallery` để chụp gallery thay cho trang thử. Quy tắc lưu ảnh ở [Nguồn gốc ảnh](screenshot-provenance.md).

Tự kiểm tra hộp thoại và thứ tự Tab:

```bash
cargo run -p cino-ui-gallery -- --selftest dlg
cargo run -p cino-ui-gallery -- --selftest focus
```

## Các bước kiểm tra

CI chạy tất cả ở mỗi pull request. Mã thoát 0 là đạt.

| Lệnh | Kiểm tra gì |
|---|---|
| `python tools/contrast.py --theme ui/theme.slint` | Độ tương phản của theme thật |
| `python tools/a11y_check.py` | Mỗi component bấm được có vai trò và tên cho trình đọc màn hình, thứ kéo được có cách làm khác, chỗ bấm nhỏ trên web đủ khoảng cách |
| `python tools/docs_check.py` | Link, tên component và đầu vào `Theme` trong tài liệu khớp mã nguồn; hai ngôn ngữ cùng cấu trúc; plugin có đủ skill |
| `python tools/web_tokens.py --check` | `web/tokens.css` khớp theme |
| `python tools/dtcg.py --check` | Token trong `web/dtcg/` khớp các chất liệu |
| `python tools/web_icons.py --check` | Icon web khớp icon của kit |
| `python tools/line_svg.py --check` | Icon nét khớp các phần của icon kính |
| `python tools/web_email.py --check` | Mẫu email khớp theme và đặc tả |
| `python tools/deck.py --selftest` | Bài thuyết trình: màu khớp chất liệu, chữ đọc được trên tranh, PPTX và web đủ nội dung |
| `python tools/feature_check.py` | Không kéo theo feature bị cấm |
| `python tools/lock_check.py` | `Cargo.toml` và mọi `Cargo.lock` cùng phiên bản |
| `python tools/junk-guard.py` | Không có tệp sinh ra hoặc tệp nháp |
| `python tools/leak-guard.py` | Không có bí mật, địa chỉ riêng hay đường dẫn máy cá nhân |

Phần lớn công cụ có `--selftest` để tự kiểm tra chính nó.

Để chặn rò rỉ trước khi push, cài hook một lần cho mỗi bản clone:

```bash
python tools/install-pre-push-hook.py
```

## Phát hành

1. Đổi phiên bản trong `Cargo.toml`, build lại để `Cargo.lock` theo, chạy `cargo update -p cino-ui` trong `examples/mobile`, rồi chạy `python tools/sync_version_strings.py` để sửa số trong tài liệu.
2. Chuyển mục Unreleased trong `CHANGELOG.md` thành phiên bản mới. Nếu app phải sửa gì, ghi vào [Nâng phiên bản](UPGRADING.md).
3. Mở pull request. Chủ repo merge và gắn tag `vX.Y.Z`.
4. Tag chạy `publish.yml`: đưa crate lên crates.io và tạo bản phát hành trên GitHub.

## Bản sao vendor (cách cũ)

App nên lấy kit từ crates.io. Các công cụ sau chỉ còn cho app vẫn giữ một bản sao của kit trong repo.

| Lệnh | Việc |
|---|---|
| `sync_vendor.py --to vendor` | Chép kit xuống app; từ chối nếu app đã sửa bản sao |
| `sync_vendor.py --promote` | Đưa phần app đã sửa về kit |
| `sync_vendor.py --write-manifest` | Ghi bảng băm của kit |
| `drift_check.py --mode udm` | So bản sao với kit theo bảng băm |
| `drift_check.py --mode yeager` | Kiểm tra app không khai báo đè tên của kit |
| `gate_check.py` | Năm cổng G1 đến G5: băm, tên bị khai báo đè, tệp `KIT-VERSION`, dấu cây thư mục, `build.rs` |
| `kit_version.py` | Kiểm tra tệp ghim `KIT-VERSION` năm dòng |

Các lệnh đồng bộ và so sánh cần `--canonical <kit> --downstream <bản sao> --manifest <upstream-files.sha256>`.
