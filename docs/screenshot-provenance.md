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

Ảnh mặt tiền repo là ảnh ứng dụng thật (`yeager-dark.png`,
`yeager-light.png`, `udm-dark.png`, `udm-light.png`), chụp bằng PrintWindow
`PW_RENDERFULLCONTENT` theo kỷ luật settle-until-hash-stable, mỗi khung chờ
ổn định theo hash và ghi SHA-256 của khung cùng của tệp PNG trong sidecar. Sidecar của
ảnh ứng dụng giữ nguyên mọi kiểm tra của ảnh gallery (commit, kit_version,
capture `os-printwindow`, radius, dpi, backdrop, timestamp, SHA, kích thước)
và bắt buộc thêm khối `app` ghi `name`, `commit` (SHA đầy đủ của ứng dụng),
`exe_sha256` của binary đã chụp và `theme`; tên tệp `<app>-<theme>.png`
phải khớp khối `app`. Cổng kiểm tra khối `app` khi có mặt: sai tên,
sai theme, commit hoặc SHA sai định dạng đều trả mã 1, giống mọi sidecar
gallery hỏng. Sidecar gallery cũ không có khối `app` nên giữ nguyên verdict,
không bị đổi trạng thái bởi mở rộng này.

Pin mặc định là phiên bản package gốc trong `Cargo.toml` tại commit release.
Repo không có `KIT-VERSION` hiện hành; specimen không phải pin. Ứng dụng
tiêu thụ dùng `--pin <đường-dẫn-KIT-VERSION>`. GitHub có job
`shots-fresh` riêng, tải đầy đủ lịch sử commit trước khi kiểm tra.
Theo quyết định ngày 2026-12-10, GitHub chạy toàn bộ build và kiểm thử;
GitLab chỉ có job `mirror-integrity` so sánh SHA của nhánh `main` trên
hai host bằng `git ls-remote`, giới hạn pipeline dưới 2 phút. Repo GitHub
công khai, không cần token để đọc.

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

## Chụp trên GitHub Actions

Workflow `Gallery screenshots` (`.github/workflows/screenshots.yml`) build gallery bản release trên máy Windows của GitHub Actions, chụp đủ bộ ảnh bằng `tools/os_capture.py`, kiểm bằng `tools/shots_fresh.py` rồi commit ảnh vào chính nhánh đó. Chạy từ tab Actions (Run workflow) trên nhánh phát hành.

## Chụp bộ ảnh mới từ gallery

Dùng Windows 11 với màn hình đang mở khóa ở 96 DPI, độ tương phản thường
và hiệu ứng trong suốt đang bật. Cần Python, Pillow, pywin32, Tk và
Tesseract tiếng Anh trên PATH. Có thể dùng tesserocr với TESSDATA_PREFIX
trỏ tới thư mục chứa eng.traineddata. Commit mã nguồn trước khi build.

```powershell
cargo rustc --locked -p cino-ui-gallery --bin cino-ui-gallery -- -C link-arg=/STACK:33554432
python tools/kit_shots.py capture candidate
python tools/kit_shots.py check candidate
python tools/test_kit_shots.py
```

Lệnh trên dành cho MSVC. Mức dự trữ stack 32 MiB tránh lỗi tràn stack
khi mở gallery ở chế độ debug. Thư mục đích phải trống. Chạy gallery
tương tác, không dùng `--out` vì đường dẫn đó tạo cửa sổ chụp riêng.

| Trang | Giao diện | Ngôn ngữ | Độ đục |
|---|---|---|---|
| 0 | Cinder tối | VI | Không dùng kính |
| 4 | Regular sáng | EN | 45% |
| 4 | Clear sáng | EN | 20% |
| 4 | Crystal sáng | EN | 5% |

UX-NATIVE-01 và UX-COLOR-01 yêu cầu đối chiếu cửa sổ thật với kết quả
PrintWindow trên nền ba màu. Chỉ lưu pixel của cửa sổ và lề cố định
8 px. Nếu mất màu nền hoặc không thấy vùng chuyển tiếp mờ, dừng xuất
bản ngay cả khi API trả về thành công. So sánh hai lần chụp độc lập và
kiểm tra thủ công độ rõ chữ theo UX-TEXT-01 và UX-CONTRAST-01.

Mỗi ảnh được đọc OCR hai lần, theo trang và theo từng cụm chữ rời.
Kiểm tra địa chỉ IP trên cả nội dung ảnh và metadata. Không dùng văn
bản lưu sẵn để thay thế OCR. Chỉ thay bộ ảnh hiện hành sau khi cả bốn
ảnh và sidecar cùng đạt yêu cầu.
