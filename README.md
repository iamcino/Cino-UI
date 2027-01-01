<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="web/brand/cino-logo-dark.svg">
  <img src="web/brand/cino-logo-light.svg" width="72" alt="Cino">
</picture>

# cino-ui

**Mỗi app một câu chuyện.** Bộ này lo phần còn lại: component, chuyển động, âm thanh.<br>
Viết bằng Slint cho app Rust trên Windows và Android, kèm CSS cùng màu cho web.

**Tiếng Việt** · [English](README.en.md)

[![Phiên bản](https://img.shields.io/crates/v/cino-ui)](https://crates.io/crates/cino-ui)
[![Slint](https://img.shields.io/badge/Slint-1.19.1-0a7aff)](https://slint.dev)
[![Giấy phép: PolyForm Shield 1.0.0](https://img.shields.io/badge/license-PolyForm%20Shield%201.0.0-lightgrey)](LICENSE)

[Bắt đầu](docs/getting-started.md) · [Component](docs/components.md) · [Có gì mới](CHANGELOG.md) · [Báo lỗi](https://github.com/iamcino/Cino-UI/issues)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/setup-dark-vi.webp">
  <img src="docs/images/setup-light-vi.webp" alt="Bộ cài mùa Giáng sinh: logo vừa ghép xong, ông già Noel dừng xe bên dưới">
</picture>

Đây là một bộ cài. Logo lấy màu theo tiến trình, miếng cuối rơi vào chỗ khi xong.

</div>

---

## Bốn chất liệu, hai mùa lễ

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/materials-dark-vi.webp">
  <img src="docs/images/materials-light-vi.webp" alt="Bộ cài ở bốn chất liệu: Sứ, Kính, Giấy, Mực">
</picture>

**Sứ** vẽ thiên nga, tre và sóng theo bình Chu Đậu. **Kính** uốn một dải pha lê. **Giấy** gấp núi, thả hạc. **Mực** loang thành sơn thuỷ. **Noel** đan len, **Tết** mài sơn: đúng mùa thì thành lựa chọn thứ năm, hết mùa thì cất đi.

Mọi hình và tiếng đều tính ra trên máy. Không kèm file ảnh, không kèm file âm thanh. [Chất liệu và âm thanh](docs/materials.md) · [Bộ cài](docs/setup.md)

## App nhỏ, nằm cạnh khay

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/small-dark-vi.webp">
  <img src="docs/images/small-light-vi.webp" alt="Một app nhỏ và bảng cạnh khay, theme Giáng sinh">
</picture>

## App lớn, đủ mọi thứ

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/overview-dark-vi.webp">
  <img src="docs/images/overview-light-vi.webp" alt="Một app sao lưu ghép từ component của kit">
</picture>

<table>
<tr>
<td><img src="docs/images/glass-dark-vi.webp" alt="Cùng app đó bằng kính, nhìn xuyên ra desktop, chế độ tối"></td>
<td><img src="docs/images/notes-light-vi.webp" alt="App ghi chú, chế độ sáng"></td>
</tr>
<tr>
<td><img src="docs/images/settings-dark-vi.webp" alt="Trang cài đặt với màu nhấn tím"></td>
<td><img src="docs/images/phones-light-vi.webp" alt="Ba màn hình điện thoại"></td>
</tr>
</table>

Ảnh vẽ thẳng từ kit, với dữ liệu mẫu. App thật đang chạy: [Yeager](docs/screenshots/yeager-dark.png) và [UDM](docs/screenshots/udm-light.png).

## Lo sẵn cho bạn

| | |
|---|---|
| **Một lệnh là nối xong** | `bootstrap!` lưu lựa chọn, theo màu, ngôn ngữ và trợ năng của Windows |
| **Ai cũng dùng được** | Bàn phím, trình đọc màn hình, tương phản cao, chữ lớn. CI kiểm mỗi lần sửa |
| **Hai thứ tiếng** | Mọi chữ có sẵn đều có tiếng Việt và tiếng Anh |
| **Nhẹ** | Vẽ bằng GPU, máy không có thì CPU vẽ thay |
| **Riêng tư** | Không theo dõi, không quảng cáo |

Không có bố cục nào bắt buộc. App tự chọn, tự thêm, tự kể chuyện của mình.

## Bắt đầu nhanh

Chép thư mục [`examples/starter`](examples/starter) rồi sửa. Hoặc thêm vào app đang có, ở bốn chỗ:

**`Cargo.toml`** (phiên bản hiện hành 0.20.8)

```toml
[dependencies]
slint = { version = "1.19.1", default-features = false, features = ["std", "backend-default", "renderer-femtovg-wgpu", "renderer-software", "accessibility", "compat-1-2"] }
cino-ui = { version = "0.20.8", features = ["windows", "renderer-femtovg-wgpu"] }

[build-dependencies]
slint-build = "1.19.1"
cino-ui = { version = "0.20.8", default-features = false }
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

Chạy `cargo run`: một trang cài đặt đổi được theme, màu, ngôn ngữ, và nhớ cho lần sau. Từng bước ở [Bắt đầu](docs/getting-started.md).

Xem mọi component:

```bash
cargo run -p cino-ui-gallery
```

## Tài liệu

| Bạn muốn | Đọc |
|---|---|
| Dựng app đầu tiên | [Bắt đầu](docs/getting-started.md) |
| Tìm component | [Component](docs/components.md) |
| Chọn bố cục | [Bố cục](docs/layouts.md) |
| Dùng Sứ, Kính, Giấy, Mực, âm thanh | [Chất liệu](docs/materials.md) |
| Dùng biểu đồ bấm được, tô được | [Biểu đồ](docs/charts.md) |
| Để Agent thiết kế bằng kit | [Hướng dẫn cho Agent](docs/agents.md) |
| Làm bộ cài | [Bộ cài](docs/setup.md) |
| Đổi màu, phông chữ, mật độ | [Giao diện](docs/theming.md) |
| Dùng khung cửa sổ, Mica, icon khay | [Cửa sổ Windows](docs/windows.md) |
| Dùng kính nhìn xuyên ra desktop | [Kính](docs/glass.md) |
| Làm app Android | [App mẫu](examples/mobile/README.md) |
| Làm bài thuyết trình, PowerPoint và web | [Thuyết trình](docs/slides.md) |
| Làm web, landing, email | [Web](web/README.md), [Chất liệu trên web](docs/web-materials.md), [Email](web/email/README.md) |
| Lên bản mới | [Nâng phiên bản](docs/UPGRADING.md) |
| Hiểu vì sao kit làm vậy | [Thiết kế](docs/DESIGN.md), [Skill thiết kế](tools/skills/README.md) |
| Build, sửa, đóng góp | [Build](docs/BUILD.md), [Đóng góp](CONTRIBUTING.md) |

## Nền tảng

| | |
|---|---|
| **Windows 11** | Nền tảng chính: khung cửa sổ, Mica, kính, icon khay |
| **Android 8+** | Component và app mẫu, CI build APK. Chưa thử trên máy thật |
| **Web** | CSS và JavaScript thuần trong `web/` |
| **Linux** | CI build và test mỗi lần sửa. Không có khung cửa sổ và khay |

Cần Rust 1.101 trở lên và Slint 1.19.1.

## Giấy phép

Copyright (c) 2026 Cino. Mã nguồn công khai theo [PolyForm Shield 1.0.0](LICENSE): được dùng tự do, kể cả trong ứng dụng bạn bán, miễn là không làm ra thứ cạnh tranh với Cino UI hoặc với ứng dụng của Cino. [COMMERCIAL.md](COMMERCIAL.md) nêu rõ việc nào được làm và việc nào cần hỏi trước. Các bản đến 0.15.4 vẫn theo PolyForm Noncommercial, xem [NOTICE.md](NOTICE.md).

- Phông Inter và các gói phông tùy chọn: [SIL Open Font License 1.1](ui/fonts/OFL.txt).
- Fluent UI System Icons của Microsoft: [giấy phép MIT](ui/glyphs/fluent/LICENSE).
- Dựng trên [Slint](https://slint.dev).

Mã nguồn có ở [GitHub](https://github.com/iamcino/Cino-UI) và bản sao trên [GitLab](https://gitlab.com/cino-group/cino-ui).
