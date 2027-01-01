# Đóng góp vào cino-ui

Thư viện lớn lên từ các app thật. Khi một app (UDM, Yeager, EasyKey, hoặc app sau này) làm ra một component dùng lại được, đưa nó về đây để app khác cùng dùng. Đó là vòng hai chiều: app ăn từ thư viện, và nuôi trở lại thư viện.

Kit là bộ mở. App tự chọn layout và component theo mục tiêu và tầm nhìn thiết kế của mình, không có cái nào bắt buộc. Khi kit chưa có thứ app cần, app tự thiết kế rồi bổ sung vào đây: layout, component, material, animation, âm thanh, icon hay một thể loại hoàn toàn mới.

## Cái gì nên vào thư viện

Nên: control, hộp thoại, bố cục, icon, hiệu ứng, phần Rust đi kèm giao diện (màu, cửa sổ, khay) mà app khác dùng lại được. Mới có một app dùng cũng được, miễn là viết tổng quát như phần dưới.

Không nên: màn hình nghiệp vụ của một app, chữ hoặc logic riêng của app, bất cứ gì thuộc engine, khoá API, hay bí mật.

## Tổng quát hoá

Trước khi chuyển một component từ app sang đây:

- Xem [CHANGELOG.md](CHANGELOG.md) và `ui/`. Đã có component cùng việc thì mở rộng nó, không thêm bản thứ hai.
- Màu: chỉ `Theme.*`. Thiếu màu thì thêm token `out` suy ra từ các đầu vào hiện có của `Theme` trong `ui/theme.slint`. Không thêm đầu vào mới nếu chưa được chủ repo đồng ý.
- Chữ: chữ mặc định dùng `Lang.t("tiếng Việt", "English")` và là `in property` để app ghi đè được.
- Số riêng của app (kích thước, nội dung) thành `in property` có mặc định hợp lý.
- Không phụ thuộc file của app. Ảnh cần thiết thì đưa vào `ui/` kèm giấy phép.
- Comment đầu component: dùng để làm gì, nối với Rust thế nào.
- Đặt đúng file: control nhỏ vào `ui/widgets.slint`; điều hướng vào `ui/navigation.slint`; khung cửa sổ vào `ui/chrome.slint`; popup vào `ui/dialogs.slint`; icon vào `ui/icons.slint`. Nhóm mới thì file mới. Rồi export trong `ui/index.slint`.
- Phần Rust (nếu có) vào `src/`, nhỏ, không panic khi dữ liệu xấu. Gì chỉ chạy trên Windows thì nằm sau `#[cfg(windows)]` và feature `windows`.

## Gallery và test

- Mọi component mới cần một ô trong [examples/gallery/ui/gallery.slint](examples/gallery/ui/gallery.slint), đủ trạng thái thường, tắt, và chọn khi component có các trạng thái đó. Xem ô đó ở Cinder và ở ít nhất hai chất liệu.
- Logic phía Rust cần một characterization test: test khoá hành vi hiện tại trước khi sửa, rồi giữ test đó khi hành vi là chủ đích.
- Ghi một dòng trong [docs/components.md](docs/components.md) và [docs/components.en.md](docs/components.en.md), và một mục trong [CHANGELOG.md](CHANGELOG.md).
- SemVer, như CHANGELOG: thêm component hoặc thuộc tính thì tăng số cuối; đổi tên, xoá, hoặc đổi ý nghĩa thì tăng số giữa khi còn 0.x, và viết cách chuyển.

## Giữ app khỏi phải chuyển đổi liên tục

Dòng 0.20.x chỉ thêm và sửa. App nâng số cuối mà không phải sửa mã.

- Cần đổi tên hay thay một thứ thì thêm cái mới, giữ cái cũ chạy như trước và đánh dấu là cũ. Rust dùng `#[deprecated(since = "...", note = "...")]`. Slint ghi `// Deprecated:` kèm tên cái thay thế ở ngay trên component hoặc thuộc tính.
- Mỗi thứ bị đánh dấu có một dòng trong CHANGELOG, mục `### Deprecated`, nói dùng gì thay.
- Không xoá trong 0.20.x. Mọi việc xoá và đổi nghĩa gom vào một bản 0.21.0 duy nhất, kèm một mục trong [docs/UPGRADING.md](docs/UPGRADING.md).
- Thêm một giá trị vào enum công khai của Rust như `Kind` hay `Look` cũng là phá tương thích, vì `match` của app hỏng. Việc đó cũng đợi 0.21.0.
- Ngoại lệ chỉ do chủ repo quyết, ví dụ một lỗi bảo mật không sửa được bằng cách khác.

Kiểm tra trước khi xong:

```
cargo test --lib --no-default-features
cargo check --all-features
cargo build -p cino-ui-gallery
cargo run -p cino-ui-gallery
```

## Vendor-sync

App không sửa bản vendor trong im lặng. Hash gate phân loại lệch giữa bản vendor và cây canonical. Phần mở rộng đã ghi tài liệu thì đưa lên thư viện này (promote upstream), rồi app sync lại. Bản vendor không phải nơi sửa nguồn.

Ứng dụng tiêu thụ (UDM, Yeager) khai báo dependency Cargo tới crate đã phát hành trên crates.io (phiên bản hiện hành 0.20.8); vendor-sync là quy trình legacy cho bản sao được vendor hóa.

## Hai máy chủ

- Tạo nhánh từ `main`.
- Push lên cả `origin` (GitHub) và `gitlab` (GitLab). Mỗi commit đi cả hai remote.
- Quyết định merge là của chủ repo. Nhánh dừng lại để chủ repo merge. Không tự merge vào `main`.

```
git push origin HEAD
git push gitlab HEAD
```

## Kiểu chữ trong tài liệu và UI

- Dùng dấu gạch ngang thường (`-`). Không dùng gạch ngang dài (em dash) trong tài liệu và trong chữ UI.
- Chữ UI tiếng Việt đi qua `Lang.t`, luôn kèm cặp tiếng Anh.

## Agent

Đọc [AGENTS.md](AGENTS.md) trước khi sửa. Claude Code đọc AGENTS.md. Không commit thư mục `target/`. Mỗi đóng góp là một commit rõ việc.

## English

cino-ui grows from real apps. A reusable component comes back here; the app does not keep a silent fork.

Put shared controls, dialogs, layout, icons, and the Rust that serves the UI into this repo. Leave app-only screens, app copy, engine code, and secrets in the app.

Generalize before promoting: colors from `Theme` only (derived tokens; no new inputs without the owner's sign-off), strings through `Lang.t(vi, en)` as overridable properties, no dependency on app files, export from `ui/index.slint`.

Every new component needs a gallery cell. Rust-side logic needs a characterization test. Add a row to both component pages in `docs/` and an entry in the CHANGELOG. SemVer as in CHANGELOG.

No breaking change in 0.20.x: it only adds and fixes, so an app takes a new last number without touching its code. To rename or replace something, add the new one, keep the old one working and mark it: `#[deprecated(since = "...", note = "...")]` in Rust, a `// Deprecated:` comment naming the replacement above a Slint component or property, and a line under `### Deprecated` in the CHANGELOG. Removals and changes of meaning wait for one 0.21.0, with a section in [docs/UPGRADING.en.md](docs/UPGRADING.en.md). A new value in a public Rust enum such as `Kind` or `Look` breaks a `match` in an app, so it waits too. Only the owner grants an exception.

Vendor-sync: never edit a vendored copy silently. The drift gate classifies the difference. Promote documented extensions upstream, then sync. Consumer apps (UDM, Yeager) declare a Cargo dependency on the published crates.io crate (current version 0.20.8); vendor-sync is the legacy workflow for vendored copies.

Dual-host: branch from `main`, push to `origin` and `gitlab`, and leave the merge to the owner.

House style: plain hyphen, not an em dash, in docs and UI text. Vietnamese UI strings go through `Lang.t` with an English pair.

Agents: [AGENTS.md](AGENTS.md) is the only agent guide. Claude Code reads AGENTS.md.

## Leak guard · Chặn rò rỉ nội bộ

CI runs `tools/junk-guard.py` and `tools/leak-guard.py` on every push and
pull request: scratch/agent notes, agent-tool directories (`.agents/`,
`.claude/`), secrets, private addresses, real user-account paths and
internal machine names must not be tracked. New root files or top-level
directories need a deliberate allowlist entry in `tools/leak-guard.py` in
the same change. To catch leaks, and foreign commits on their way to main, before push, install the hook once per
clone (git never auto-installs hooks): `python3 tools/install-pre-push-hook.py`.
