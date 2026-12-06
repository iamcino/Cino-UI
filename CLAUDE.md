# cino-ui: ghi chú cho agent

Đây là thư viện Slint UI dùng chung của Cino. Trước khi sửa, đọc CONTRIBUTING.md và làm đúng các quy tắc ở đó:
- Mọi màu lấy từ `Theme`; chữ hiển thị qua `Lang.t(vi, en)` và có thuộc tính để app ghi đè.
- Không đưa logic riêng của app (Yeager, EasyKey...) vào thư viện. Không có gì liên quan engine/levi ở đây.
- Thêm/sửa component thì cập nhật gallery, README (bảng component), CHANGELOG, và chạy các kiểm tra trong CONTRIBUTING.
- Đổi tên/xoá component hoặc thuộc tính là thay đổi phá vỡ: tăng version và ghi rõ cách chuyển trong CHANGELOG.
