<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="web/brand/cino-logo-dark.svg">
  <img src="web/brand/cino-logo-light.svg" width="72" alt="Cino">
</picture>

# cino-ui

Bộ giao diện Slint cho app Rust: Windows, Android và web, tiếng Việt và tiếng Anh.

**Tiếng Việt** · [English](README.en.md)

[![Phiên bản](https://img.shields.io/crates/v/cino-ui)](https://crates.io/crates/cino-ui)
[![Slint](https://img.shields.io/badge/Slint-1.19.1-0a7aff)](https://slint.dev)
[![Giấy phép: PolyForm Shield 1.0.0](https://img.shields.io/badge/license-PolyForm%20Shield%201.0.0-lightgrey)](LICENSE)

[Bắt đầu](docs/getting-started.md) · [Component](docs/components.md) · [Có gì mới](CHANGELOG.md) · [Báo lỗi](https://github.com/iamcino/Cino-UI/issues)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/overview-dark-vi.webp">
  <img src="docs/images/overview-light-vi.webp" alt="Một app ghép từ component của cino-ui">
</picture>

</div>

---

## Có gì trong bộ này

- **Hai chủ đề, chung một bố cục.** Cinder có bề mặt đặc kiểu Windows 11, Liquid Glass có bề mặt kính trong. Cả hai có chế độ sáng, tối và màu nhấn tùy chọn.
- **Component đủ cho một app.** Nút, ô nhập, danh sách, bảng, hộp thoại, điều hướng, khung cửa sổ, và bộ riêng cho điện thoại.
- **Bố cục dựng sẵn.** Mười một bố cục, phần lớn tự đổi theo bề rộng cửa sổ.
- **Nối với app bằng một lệnh.** `bootstrap!` nạp và lưu lựa chọn giao diện, theo chế độ màu, ngôn ngữ, màu nhấn và cài đặt trợ năng của Windows.
- **Trợ năng có sẵn.** Bàn phím, trình đọc màn hình, tương phản cao và cỡ chữ lớn. CI kiểm độ tương phản và tên đọc.
- **Hai ngôn ngữ.** Mọi chữ có sẵn đều có cặp tiếng Việt và tiếng Anh.
- **Không theo dõi, không quảng cáo.**

Bộ này là nền móng, không phải khuôn. App tự dựng màn hình của mình từ các khối có sẵn.

<table>
<tr>
<td><img src="docs/images/glass-dark-vi.webp" alt="Cùng app đó ở Liquid Glass, chế độ tối"></td>
<td><img src="docs/images/notes-light-vi.webp" alt="App ghi chú, chế độ sáng"></td>
</tr>
<tr>
<td><img src="docs/images/settings-dark-vi.webp" alt="Trang cài đặt với màu nhấn tím"></td>
<td><img src="docs/images/phones-light-vi.webp" alt="Ba màn hình điện thoại"></td>
</tr>
</table>

Ảnh vẽ thẳng từ kit, với dữ liệu mẫu. Hai app thật đang dùng cino-ui là [Yeager](docs/screenshots/yeager-dark.png) và [UDM](docs/screenshots/udm-light.png).

## Bắt đầu nhanh

Cách nhanh nhất là chép thư mục [`examples/starter`](examples/starter). Nếu thêm vào app đang có, cần bốn chỗ:

**`Cargo.toml`** (phiên bản hiện hành 0.15.4)

```toml
[dependencies]
slint = { version = "1.19.1", default-features = false, features = ["std", "backend-default", "renderer-femtovg", "accessibility", "compat-1-2"] }
cino-ui = { version = "0.15.4", features = ["windows", "renderer-femtovg"] }

[build-dependencies]
slint-build = "1.19.1"
cino-ui = { version = "0.15.4", default-features = false }
```

**`build.rs`**

```rust
fn main() {
    let config = slint_build::CompilerConfiguration::new()
        .with_library_paths(cino_ui::library_paths());
    slint_build::compile_with_config("ui/app.slint", config).expect("Slint UI failed to compile");
}
```

**`ui/app.slint`**

```slint
import { Theme, Lang, Page, GroupBox, ToggleRow, AppearanceGroup } from "@cino-ui";
export { Theme, Lang, AppearanceEvents } from "@cino-ui";

export component AppWindow inherits Window {
    preferred-width: 720px;
    preferred-height: 560px;
    background: Theme.window-bg;
    default-font-family: Theme.font;

    Page {
        title: Lang.t("Cài đặt", "Settings");
        GroupBox {
            title: Lang.t("Thông báo", "Notifications");
            ToggleRow { title: Lang.t("Bật thông báo", "Turn on notifications"); }
        }
        AppearanceGroup { }
    }
}
```

**`src/main.rs`**

```rust
slint::include_modules!();

fn main() -> Result<(), slint::PlatformError> {
    let ui = AppWindow::new()?;
    // Giữ `_kit` trong lúc cửa sổ còn chạy.
    let _kit = cino_ui::bootstrap!(ui, "ten-app");
    ui.run()
}
```

Chạy `cargo run` là có một trang cài đặt đổi được chủ đề, màu và ngôn ngữ, và nhớ lựa chọn cho lần sau. Giải thích từng bước ở [Bắt đầu](docs/getting-started.md).

## Tài liệu

| Bạn muốn | Đọc |
|---|---|
| Dựng app đầu tiên, chọn renderer, giảm dung lượng | [Bắt đầu](docs/getting-started.md) |
| Tìm một component và xem nó làm gì | [Component](docs/components.md) |
| Đổi màu, phông chữ, biểu tượng, mật độ | [Giao diện](docs/theming.md) |
| Chọn bố cục cho màn hình | [Bố cục](docs/layouts.md) |
| Cửa sổ không viền, Mica, kính, icon khay | [Cửa sổ Windows](docs/windows.md) |
| Dùng chủ đề kính | [Liquid Glass](docs/liquid-glass.md) |
| Làm app Android | [App mẫu Android](examples/mobile/README.md) |
| Làm trang web hoặc web app cùng giao diện | [Web](web/README.md) |
| Viết email cùng giao diện | [Mẫu email](web/email/README.md) |
| Nâng lên phiên bản mới | [Nâng phiên bản](docs/UPGRADING.md) |
| Hiểu vì sao thiết kế như vậy | [Thiết kế](docs/DESIGN.md) |
| Build, kiểm tra và đóng góp | [Build](docs/BUILD.md), [Đóng góp](CONTRIBUTING.md) |

## Xem thử

```bash
cargo run -p cino-ui-gallery
```

Gallery có tám trang, bày gần hết component ở chế độ sáng, tối, tiếng Việt và tiếng Anh. Ảnh chụp nằm ở [docs/screenshots](docs/screenshots/).

## Nền tảng

| Nền tảng | Tình trạng |
|---|---|
| Windows 11 | Nền tảng chính. Có khung cửa sổ, Mica, kính và icon khay riêng |
| Android 8 trở lên | Có component và app mẫu, CI build APK. Chưa thử trên điện thoại thật |
| Web | CSS và JavaScript thuần trong `web/`, dùng cùng màu và cỡ chữ |
| Linux | CI build và test ở mỗi thay đổi. Không có phần khung cửa sổ và khay |

Cần Rust 1.95 trở lên và Slint 1.19.1.

## Giấy phép

Copyright (c) 2026 Cino. Mã nguồn công khai theo [PolyForm Shield 1.0.0](LICENSE): được dùng tự do, kể cả trong ứng dụng bạn bán, miễn là không làm ra thứ cạnh tranh với Cino UI hoặc với ứng dụng của Cino. [COMMERCIAL.md](COMMERCIAL.md) nêu rõ việc nào được làm và việc nào cần hỏi trước. Các bản đến 0.15.4 vẫn theo PolyForm Noncommercial, xem [NOTICE.md](NOTICE.md).

- Phông Inter và các gói phông tùy chọn: [SIL Open Font License 1.1](ui/fonts/OFL.txt).
- Fluent UI System Icons của Microsoft: [giấy phép MIT](ui/glyphs/fluent/LICENSE).
- Dựng trên [Slint](https://slint.dev).

Mã nguồn có ở [GitHub](https://github.com/iamcino/Cino-UI) và bản sao trên [GitLab](https://gitlab.com/cino-group/cino-ui).
