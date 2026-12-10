# Nguồn gốc ảnh gallery

Ảnh hiện hành nằm ở `docs/screenshots/*.png`. Mỗi ảnh có tệp
`<tên>.png.json` được ghi cùng lần chụp, chứa `commit`, `kit_version`,
`capture`, `radius_dip`, `backdrop_rgb`, `dpi`, `timestamp`, `png_sha256`
và kích thước ảnh/cửa sổ. `backdrop_rgb` là RGB của pixel nền desktop ở
góc trên trái phần lề 8 pixel; `dpi` lấy từ cửa sổ Win32. Bán kính là
8 DIP, khớp `Theme.r-window` và `CORNER_RADIUS_DIP`.

Trước khi chụp, commit mã nguồn rồi build gallery. Binary truyền SHA và
phiên bản kit tại thời điểm build cho công cụ chụp. Công cụ từ chối cây
nguồn bẩn hoặc khác binary; không bổ sung metadata giả cho ảnh cũ.

```powershell
cargo build -p cino-ui-gallery --locked
target/debug/cino-ui-gallery.exe --gallery --page controls --theme dark --lang vi --freeze --out docs/screenshots/controls-dark.png
python tools/shots_fresh.py --release-commit HEAD
```

`--gallery` chụp cửa sổ gallery tương tác, hỗ trợ `controls`, `lists`,
`dialog`, `sheet`, `icons`, `appearance`; kích thước mặc định 880x620 DIP.
Không có `--gallery`, `--out` tiếp tục chụp cửa sổ probe, mặc định 1280x800.
Trên Windows, `--out` mặc định chụp OS; `--capture-os` vẫn dùng được.
`--snapshot` yêu cầu ảnh renderer và ghi đúng `capture: snapshot` cùng nền
null, nên không được cổng ảnh release chấp nhận. Lỗi ghi metadata làm lần
chụp thất bại.

Cổng kiểm tra yêu cầu mọi PNG hiện hành có sidecar hợp lệ, SHA ảnh khớp,
không có khác biệt UI giữa commit chụp và `--release-commit`, và phiên bản
khớp pin. Phạm vi UI gồm `ui/`, `src/`, `examples/gallery/`, Cargo manifest,
lockfile và các công cụ chụp. Commit chỉ sửa tài liệu vẫn dùng được ảnh cũ.
SHA không có trong git, cấu hình lỗi hoặc thư mục ảnh rỗng đều trả mã 1.

Pin mặc định là phiên bản package gốc trong `Cargo.toml` tại commit release.
Repo không có `KIT-VERSION` hiện hành; specimen không phải pin. Ứng dụng
tiêu thụ dùng `--pin <đường-dẫn-KIT-VERSION>`. Cả hai host có job
`shots-fresh` riêng, tải đầy đủ lịch sử commit trước khi kiểm tra.

Các thư mục probe lịch sử dưới `docs/screenshots/` giữ bằng chứng của đợt
kiểm tra cũ, không thuộc bộ ảnh gallery hiện hành. Dùng `--recursive` khi
muốn kiểm tra cả ảnh lịch sử; ảnh thiếu provenance sẽ thất bại.

UX-NATIVE-01: sidecar ghi phương thức OS và DPI thật. Kích thước ảnh là
pixel; `physical_width`/`physical_height` là cửa sổ; `scale` đổi DIP sang
pixel. Ảnh không xác minh hành vi bàn phím, accessibility hoặc IME:
UX-FOCUS-01 và UX-IME-01 là UNVERIFIED nếu chưa có bằng chứng riêng.

Kiểm thử âm chỉ chạy cục bộ hoặc lane GitLab, không tạo GitHub red:

```powershell
python tools/test_shots_fresh.py
```
