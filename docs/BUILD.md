# Hướng dẫn build và kiểm tra cino-ui

**Tiếng Việt** · [English](BUILD.en.md)

Tài liệu này hướng dẫn cách build thư viện, chạy gallery, chạy từng cổng kiểm tra (gate), và thực hiện quy trình đồng bộ vendor cho `cino-ui`. Kiến trúc bên trong nằm ở [tài liệu thiết kế](DESIGN.md).

## Yêu cầu môi trường

- **Rust**: phiên bản `>= 1.95` (khai báo trong `Cargo.toml`: `edition = "2021"`, `rust-version = "1.95"`).
- **Slint**: `1.19.1` với feature `compat-1-2`. Các feature: `runtime` (mặc định), `winit` (không kéo renderer nào), `renderer-femtovg`, `renderer-skia`, `renderer-software`, `windows` (kéo theo `winit` và `windows-sys` `0.101` trên target Windows), `glass-optics`.
- **Python 3**: chỉ cần thư viện chuẩn (stdlib) cho toàn bộ các script cổng kiểm tra (`gate_check.py`, `drift_check.py`, `sync_vendor.py`, `contrast.py`, `kit_version.py`).
- **Tạo icon (`tools/make_icons.py`, tuỳ chọn)**: cần `Pillow`, `numpy`, và `rsvg-convert` (`librsvg2-bin` trên Linux hoặc `mingw-w64-x86_64-librsvg` trên MSYS2).
- **Chụp cửa sổ OS (`tools/os_capture.py`, tuỳ chọn)**: Windows 11 với Python 3 (chỉ dùng thư viện chuẩn).

## Build thư viện và gallery

Chạy từ gốc repo:

```bash
cargo test --lib --no-default-features
cargo check --all-features
cargo build -p cino-ui-gallery
```

- `cargo test --lib --no-default-features`: chạy unit test của crate mà không bật `runtime` / Slint.
- `cargo check --all-features`: kiểm tra biên dịch với cả `winit`, `windows`, `renderer-skia` và `glass-optics` (Skia build lâu, cần toolchain C++).
- `cargo build -p cino-ui-gallery`: biên dịch gói gallery (tên package là `cino-ui-gallery`, không phải `--example`). `examples/gallery/build.rs` bật `.with_edition((1, 19))`.

Chạy gallery tương tác:

```bash
cargo run -p cino-ui-gallery
```

Chụp ảnh trang probe bằng CLI (mặc định `1280x800`, lưu PNG kèm tệp `.png.json`):

```bash
cargo run -p cino-ui-gallery -- --page chrome --theme dark --lang en --size 1280x800 --freeze --out shot.png
```

- `--page`: `chrome`, `contrast`, `vi-stress`, `focus`, `components`, hoặc `icons`.
- `--theme`: `dark` hoặc `light`.
- `--lang`: `vi` hoặc `en`.
- `--accent`: mã màu `#rrggbb` (mặc định `#0a7aff`).
- `--freeze`: bật `Motion.reduced = true` để đóng băng animation.
- `--capture-os`, `--close-hover`, `--pointer`, `--snapshot` (ảnh renderer, không dùng cho release), `--gallery`, `--selftest dlg/focus`.
- Tự kiểm tra hộp thoại và thứ tự Tab từ CLI:

```bash
cargo run -p cino-ui-gallery -- --selftest dlg
cargo run -p cino-ui-gallery -- --selftest focus
```

## Biến môi trường Gallery (`GALLERY_*`)

| Biến | Giá trị | Mô tả |
|---|---|---|
| `GALLERY_GLASS` | `0`, `1` | Bật/tắt Liquid Glass |
| `GALLERY_GLASS_STYLE` | `regular`, `clear`, `crystal` (hoặc `0`, `1`, `2`) | Kiểu kính preset |
| `GALLERY_GLASS_OPACITY` | `0.0` đến `1.0` | Độ đục kính thủ công |
| `GALLERY_LIGHT` | `0`, `1` | Chế độ sáng / tối |
| `GALLERY_EN` | `0`, `1` | Ngôn ngữ tiếng Anh |
| `GALLERY_PAGE` | `0` đến `4` | Trang gallery hiển thị |
| `GALLERY_DIALOG` | Dialog name | Mở hộp thoại probe cụ thể |
| `GALLERY_SHEET` | Sheet name | Mở sheet probe cụ thể |
| `SLINT_BACKEND` | `winit-femtovg`, `winit-skia` | Renderer backend (Skia cần cho backdrop-blur nội bộ) |

## Các cổng kiểm tra và mã thoát

Tất cả các script cổng nằm trong `tools/` và chỉ dùng stdlib Python. Không script nào được gọi từ `build.rs` hay runtime của ứng dụng.

### 1. Cổng G1-G5 (`tools/gate_check.py`)

`tools/gate_check.py` định nghĩa 5 cổng kiểm tra cho merge và CI:

| Cổng | Hàm | Mục đích |
|---|---|---|
| `G1` | `gate_g1(vendor, manifest_path)` | Kiểm tra hash SHA-256 từng file trong `upstream-files.sha256` khớp bản vendor, không thiếu và không dư file ngoài danh sách bỏ qua |
| `G2` | `gate_g2(ui_root)` | Đảm bảo UI của ứng dụng không khai báo đè (`export global` / `export component`) các global (`Theme`, `Lang`, `Cino`, `Fluent`, `Motion`) hoặc 24 component chuẩn — đây là danh sách cố định, không bắt buộc app khai báo đè các component mới (`Slider`, `GlassSurface`, `ListRow`, `Toast`, `StatTile`...) |
| `G3` | `gate_g3(pin)` | Kiểm tra tệp `KIT-VERSION` đúng định dạng 5 dòng UTF-8 LF |
| `G4` | `gate_g4(root, stamp)` | Đối chiếu FNV-1a 64-bit trên cây thư mục (đã gập CRLF về LF) với dấu `stamp` |
| `G5` | `gate_g5(build_rs, ui_root)` | Đảm bảo `build.rs` gọi `library_paths`, không hạ edition về `1.17`/`1.16`, và app không import tương đối `theme.slint`, `lang.slint`, `widgets.slint` |

Chạy tự kiểm tra G1-G5:

```bash
python tools/gate_check.py --selftest
```

- Mã thoát `0`: tất cả ca kiểm tra đạt (`PASS gate selftest`).
- Mã thoát `1`: có ít nhất một cổng thất bại (`FAIL gate selftest`).

### 2. Kiểm tra độ lệch (`tools/drift_check.py`)

Cả hai chế độ đều chặn: mọi lệch thoát `1`. Không còn allowlist và không còn đường chỉ cảnh báo.

- Chế độ `udm` là cổng băm 3 chiều cho cây vendor. So sánh ba phía (`base` trong `upstream-files.sha256`, `canonical`, `downstream`) và phân loại thành `IN_SYNC`, `UPSTREAM_MOVED`, `DOWNSTREAM_EDITED`, `BOTH_CHANGED`, `BOTH_MISSING`, `UNTRACKED_BASELINE`, `UNTRACKED_VENDOR_NONSLINT`.

```bash
python tools/drift_check.py --mode udm --canonical <canon-root> --downstream <vendor-root> --manifest <vendor-root>/upstream-files.sha256
```

- Chế độ `yeager` thực thi hợp đồng tiêu thụ. Bản sao downstream của một file kit phải trùng byte với canonical (`IN_SYNC`) hoặc là re-export thuần `@cino-ui` (`ADAPTER`); file ứng dụng không sao chép là `CONSUMED`. Một `export global`/`export component` cục bộ của ký hiệu kit ở bất kỳ đâu trong cây downstream là lệch `SHADOW_DEFINITION`.

```bash
python tools/drift_check.py --mode yeager --canonical <canon-root> --downstream <app-root> --manifest <kit-manifest>
```

- Tự kiểm tra 12 ca (`GATE-01` đến `GATE-11`, `GATE-08B`):

```bash
python tools/drift_check.py --selftest
```

Mã thoát: `0` khi sạch (`clean`), `1` khi có lệch (`drift`), `2` khi lỗi cấu hình hoặc thiếu file/manifest.

### 3. Kiểm tra độ tương phản (`tools/contrast.py`)

⚠️ **Hiện hỏng** — `tools/contrast.py --theme ui/theme.slint` thoát mã 2 vì không đọc được các biểu thức `glass ? (...) : (...)` lồng nhau. CI chỉ chạy `--selftest`. Sửa parser để đọc nhánh Cinder và nhánh Glass trước khi dùng lệnh `--theme`.

Đọc `ui/theme.slint`, tính token của `Theme` đúng như Slint tính (nhánh `family`, `dark`, `glass-opacity`, `frosted`, `with-alpha`), rồi đo tỉ lệ tương phản WCAG cho cả hai theme. CI chạy lệnh này trên theme thật ở mỗi PR.

```bash
python tools/contrast.py --theme ui/theme.slint
python tools/contrast.py --selftest
```

- Cinder, nền đặc và nền Mica: `label` và `label2` trên 4 bề mặt (`window-bg`, `sidebar-bg`, `group`, `group-alt`) và `label` trên `glass-popup` đạt `4.5`; viền công tắc tắt (`switch-off-border`) trên `group` đạt `3.0`. Nền Mica được ước bằng màu nền Cinder.
- Liquid Glass, mỗi kiểu kính (Regular, Clear, Crystal) đặt trên 5 nền giả định (đen, tối, xám, sáng, trắng): `label` trên `group`, `sidebar-bg`, `glass-popup` đạt `4.5`; `label2` trên `group` đạt `4.5` (Crystal chỉ khi bật `frosted`); chữ tiêu đề trên `window-bg` đạt `3.0` khi bật `frosted`. Chế độ giảm trong suốt dùng lại các cặp của Cinder. Nền thật sau kính là hình nền đã làm mờ, nên đây là ước lượng.
- Dòng bắt đầu bằng `--` (đường kẻ, ô chọn ở thanh bên, cặp kính không chặn) chỉ để xem.

Mã thoát: `0` khi mọi ngưỡng đạt (`contrast pass`), `1` khi có cặp dưới ngưỡng (`contrast fail`), `2` khi thiếu tên token bắt buộc, không đọc được theme hoặc sai tham số.

### 4. Kiểm tra `KIT-VERSION` (`tools/kit_version.py`)

Kiểm tra tệp ghim 5 dòng (`kit-version`, `commit`, `manifest-sha256`, `slint`, `edition`):

```bash
python tools/kit_version.py --selftest
python tools/kit_version.py tools/testdata/KIT-VERSION.specimen
```

Mã thoát: `0` khi hợp lệ, `1` khi selftest lỗi, `2` khi sai cú pháp lệnh.

## Quy trình đồng bộ vendor (`sync_vendor.py`)

`tools/sync_vendor.py` luôn chạy một chiều tại một thời điểm và từ chối ghi nếu phát hiện phía kia đã sửa (mã thoát `1`, in `REFUSE ...`, giữ nguyên đĩa).

1. **Sinh bảng băm từ cây canonical**:

```bash
python tools/sync_vendor.py --write-manifest --canonical <canon-root> --manifest <vendor-root>/upstream-files.sha256
```

2. **Đồng bộ từ thư viện xuống app (`--to vendor`)**:

```bash
python tools/sync_vendor.py --to vendor --canonical <canon-root> --downstream <vendor-root> --manifest <vendor-root>/upstream-files.sha256
```

3. **Đưa sửa đổi từ app về thư viện (`--promote`)**: chỉ chép file ở trạng thái `DOWNSTREAM_EDITED`, từ chối `BOTH_CHANGED` và `UPSTREAM_MOVED`:

```bash
python tools/sync_vendor.py --promote --canonical <canon-root> --downstream <vendor-root> --manifest <vendor-root>/upstream-files.sha256
```

4. **Khôi phục đúng byte từ một git tag (`--tag`)**:

```bash
python tools/sync_vendor.py --tag v0.2.0 --repo <canon-root> --downstream <vendor-root> --manifest <vendor-root>/upstream-files.sha256
```

5. **Kiểm tra logic sync**:

```bash
python tools/sync_vendor.py --selftest
```

Mã thoát của `sync_vendor.py`: `0` khi thành công, `1` khi từ chối do xung đột/drift hoặc selftest lỗi, `2` khi thiếu tham số hoặc sai cấu hình.

## Danh sách kiểm tra trước khi phát hành

1. Chạy `cargo test --lib --no-default-features` và `cargo check --all-features` không lỗi.
2. Build và chạy `cargo run -p cino-ui-gallery`; kiểm tra các trang tương tác và probe (`chrome`, `contrast`, `vi-stress`, `focus`, `components`, `icons`).
3. Chạy đủ 5 selftest Python và kiểm tra tương phản:
   - `python tools/contrast.py --theme ui/theme.slint` (mã thoát `0`)
   - `python tools/contrast.py --selftest` (mã thoát `0`)
   - `python tools/gate_check.py --selftest` (mã thoát `0`)
   - `python tools/drift_check.py --selftest` (mã thoát `0`)
   - `python tools/sync_vendor.py --selftest` (mã thoát `0`)
   - `python tools/kit_version.py --selftest` (mã thoát `0`)
4. Cập nhật `KIT-VERSION` ở ứng dụng tiêu thụ (trùng `version` trong `Cargo.toml`, `slint`, `edition`, `commit` và `manifest-sha256` mới nhất) cùng `CHANGELOG.md` và `README.md` / `README.en.md`. Tệp `tools/testdata/KIT-VERSION.specimen` của thư viện chỉ là mẫu kiểm thử.
5. Push nhánh lên cả hai remote (`origin` và `gitlab`) để chủ repo xem xét merge và gắn tag.
