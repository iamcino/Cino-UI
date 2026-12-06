# Đóng góp vào cino-ui

Thư viện lớn lên từ các dự án thật: khi một app (Yeager, EasyKey, app mới...) làm ra một component đẹp và dùng lại được, chuyển nó về đây để mọi app cùng hưởng.

## Cái gì nên vào thư viện

Nên: control, hộp thoại, bố cục, icon, hiệu ứng, phần Rust đi kèm giao diện (màu, cửa sổ, khay) mà ít nhất 2 app dùng được, hoặc chắc chắn sẽ dùng lại.

Không nên: màn hình nghiệp vụ của một app, chữ/logic riêng (ví dụ danh sách game của Yeager), bất cứ gì liên quan engine/levi, khoá API hay bí mật.

## Quy trình (từ một dự án)

1. **Kiểm tra trước**: xem `CHANGELOG.md` và thư mục `ui/` có sẵn component tương tự chưa; nếu có thì mở rộng nó thay vì thêm bản thứ hai.
2. **Tổng quát hoá** component trong app:
   - Màu: chỉ `Theme.*`. Thiếu màu thì thêm token suy ra từ `dark`/`accent` trong `theme.slint`.
   - Chữ: mọi chữ mặc định dùng `Lang.t("vi", "en")` và là một `in property` để app ghi đè được (xem `ListSheet`).
   - Số "ma thuật" riêng app (kích thước, nội dung) thành `in property` có mặc định hợp lý.
   - Không phụ thuộc file của app (ảnh, font khác). Ảnh cần thiết thì đưa vào `ui/` kèm giấy phép.
   - Comment đầu component: dùng để làm gì, nối với Rust thế nào.
3. **Đặt vào đúng file**: control nhỏ -> `widgets.slint`; điều hướng -> `navigation.slint`; khung cửa sổ -> `chrome.slint`; popup -> `dialogs.slint`; icon -> `icons.slint`. File mới nếu là nhóm mới. Rồi export trong `ui/index.slint`.
4. **Phần Rust** (nếu có) vào `src/`, nhỏ, không panic với dữ liệu xấu, có test nếu thuần tính toán. Gì chỉ chạy trên Windows thì nằm sau `#[cfg(windows)]` + feature `windows`.
5. **Gallery**: thêm component vào `examples/gallery/ui/gallery.slint` (đủ trạng thái: thường, tắt, chọn).
6. **Ghi lại**: dòng mới trong bảng component ở `README.md`, mục trong `CHANGELOG.md`, tăng `version` trong `Cargo.toml`:
   - thêm component/thuộc tính: tăng số cuối (0.1.0 -> 0.1.1)
   - đổi tên/xoá/đổi ý nghĩa: tăng số giữa khi còn 0.x (0.1 -> 0.2) và viết "Cách chuyển" trong CHANGELOG.
7. **Kiểm tra** (bắt buộc trước khi xong):
   ```
   cargo test --lib --no-default-features
   cargo build -p cino-ui-gallery
   cargo check --target x86_64-pc-windows-gnu -p cino-ui-gallery   # hoặc build thật trên Windows
   cargo run -p cino-ui-gallery     # xem cả 2 theme, 5 màu nhấn, 2 ngôn ngữ
   ```
8. **Đưa app về dùng bản thư viện**: xoá bản sao trong app, import từ `@cino-ui`, build lại app.

## Nhiều dự án cùng sửa

- Dùng `path` thì mọi app thấy thay đổi ngay. Thay đổi phá vỡ phải sửa luôn các app đang dùng trong cùng đợt, hoặc chuyển app sang `git` + `tag` trước.
- Agent (Claude, Antigravity...) trước khi sửa: đọc file này và `CLAUDE.md`, xem git status/branch của `slint-ui` để không giẫm lên việc đang dở. Không commit thư mục làm việc tạm.
- Mỗi lần đóng góp là một commit rõ ràng: `feat(widgets): add Stepper (from Yeager)`.
