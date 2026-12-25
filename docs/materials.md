# Chất liệu và âm thanh

**Tiếng Việt** · [English](materials.en.md)

Bốn theme cho cửa sổ nhỏ, mỗi cái dựng theo một vật thật: **Sứ**, **Kính**, **Giấy** và **Mực**. Surface được tính ngay trên máy theo đúng kích thước, screen scale và màu đang dùng, nên không kèm file ảnh nào và sắc nét ở mọi mức scale. Mười chín tiếng động cũng được tính ra.

Chúng đứng cạnh Cinder và Liquid Glass, không thay đổi hai theme đó. App không bật feature `materials` thì không mang theo phần vẽ này.

## Bật lên

```toml
cino-ui = { version = "0.18.0", features = ["windows", "renderer-femtovg", "materials"] }
```

Export global từ file `.slint` chính của app:

```slint
export { Theme, Lang, Material } from "@cino-ui";
```

Nối ngay sau khi tạo cửa sổ, rồi chọn material (0 Sứ, 1 Kính, 2 Giấy, 3 Mực, 4 Noel, 5 Tết, 6 Than):

```rust
let ui = MainWindow::new()?;
cino_ui::bind_materials!(ui.global::<Material>());
ui.global::<Material>().set_kind(0);
```

Khi chưa gọi dòng này, hoặc khi Windows ở chế độ tương phản cao, các thành phần vẽ hình phẳng theo `Theme`.

Nếu bản release dùng `opt-level = "z"`, cho phần vẽ chạy nhanh bằng đoạn này ở gốc workspace:

```toml
[profile.release.package.cino-ui]
opt-level = 3
```

## Một cửa sổ nhỏ

```slint
import { MaterialGround, MaterialSurface, ModeCard, MaterialRow, MaterialOption, Fluent } from "@cino-ui";

MaterialGround {
    VerticalLayout {
        padding: 16px;
        spacing: 14px;
        ModeCard {
            label: "Chế độ gõ";
            choices: [{ key: "V", name: "Tiếng Việt" }, { key: "E", name: "Tiếng Anh" }];
        }
        MaterialSurface {
            height: rows.preferred-height;
            rows := VerticalLayout {
                height: self.preferred-height;
                MaterialRow {
                    text: "Kiểu gõ";
                    value: "Telex";
                    icon: Fluent.edit;
                    expandable: true;
                    MaterialOption { text: "Telex"; checked: true; }
                    MaterialOption { text: "VNI"; }
                }
                MaterialRow { text: "Gõ tắt"; value: "24 mục"; icon: Fluent.flash; rule: false; }
            }
        }
    }
}
```

Danh sách đủ các thành phần nằm ở [Component](components.md#chất-liệu).

## Than

`Material.kind: 6` là than còn hồng bên trong, vẽ lần đầu cho UDM. Nó không thuộc mùa nào; app đưa ra cạnh bốn chất liệu khi thấy hợp. Vết nứt rực lên ngay dưới con trỏ, chưa cần chạm, phím được nhấn thì bùng sáng, và thứ đang bật nguội đi từ từ. Tiếng là tiếng bếp lò: gió lùa, củi nứt, nước rơi vào than. `Material.ember-name` là tên để hiện. [Bộ cài](setup.md) không có cảnh bằng than nên hiện Sứ thay vào.

## Các control cũng theo

Khi đã gọi `bind_materials!`, các control thường cũng làm từ chất liệu: nút, field, `Slider`, `Checkbox`, `RadioRow`, `ComboBox`, menu, tooltip, hộp thoại, bảng. App không phải sửa gì. Khi tự vẽ, dùng `Material.sheet` (tấm nổi), `Material.hover` và `Material.chosen` (dòng dưới con trỏ, dòng được chọn), và `MaterialIcon` cho icon.

## Giọt kính

Ở chất liệu Kính, chỗ đang chọn nổi lên thành một giọt kính lỏng khi chạm vào: nó phồng khỏi khay, chạy tới chỗ mới, kéo dài ra theo tốc độ rồi lắng xuống thành phím. Hình bên dưới, cả chữ và icon, bị bẻ cong thật ở vai giọt theo định luật Snell, xanh lệch nhiều hơn đỏ; phần giữa giữ nguyên nên vẫn đọc được. `Segmented`, `SelectorBar`, `Switch`, `MaterialSwitch`, `Slider` và các nút dùng nó sẵn. Kéo giọt trên `Segmented` rồi thả ở đâu thì chọn ở đó.

Export thêm global, bật feature `gl` với FemtoVG, rồi nối một lần:

```slint
export { Material, Drops } from "@cino-ui";
```

```rust
let _drops = cino_ui::bind_drops!(ui, Drops);
```

Mỗi cửa sổ chỉ có một rendering notifier. Cửa sổ đã có [biểu đồ](charts.md) thì dùng chung:

```rust
let charts = cino_ui::bind_charts!(ui, Charts);
cino_ui::bind_drops!(ui, Drops, charts);
```

`DropArea` là một vùng hình có giọt kính chạy theo con trỏ và gợn sóng khi bấm, hợp với tranh hoặc cảnh minh hoạ. Đừng phủ lên chỗ người ta phải đọc số.

```slint
DropArea {
    height: 220px;
    clicked => { root.open(); }
    Image { width: 100%; height: 100%; source: @image-url("canh.webp"); }
}
```

Control tự làm thì đặt `DropSpot` đúng chỗ của phím, gọi `rise()` khi nhấn, `leave()` khi thả, và nhân `opacity` của phím với `rest` để phím nhường chỗ cho giọt.

Giọt kính vẽ sau cùng, bên trên mọi thứ của cửa sổ, và chỉ có mặt trong lúc chạm. Không dùng `DropSpot` trong `PopupWindow`: toạ độ ở đó tính từ popup. Không có card đồ hoạ, khi giảm chuyển động hoặc giảm trong suốt, control vẫn như cũ.

## Theme mùa lễ

Theme mùa đứng cạnh bốn chất liệu như lựa chọn thứ năm, không thay chúng. `Material.season` là mùa đang đưa ra (4 hoặc 5), `Material.season-name` là tên để hiện.

`Material.kind: 4` là Giáng sinh, một chất liệu riêng: len đan. Thẻ và phím là len đan từng mũi, phím đang chọn đổi màu lan theo từng mũi, đường ngăn là mũi khâu, chân cửa sổ có cây thông và tuần lộc như trên áo len Noel, tiếng là tiếng chuông.

`Material.kind: 5` là Tết: sơn mài. Nền tối là sơn then rắc bụi vàng, nền sáng là vỏ trứng mài phẳng. Chạm vào phím là mài: từng lớp sơn hiện thành vòng rồi tới lá vàng hoặc son. Mép cắt cho thấy các lớp sơn, tiếng là gõ hộp sơn, đàn tranh và trống hội.

`cino_ui::season::on` cho biết hôm nay là mùa nào, tính từ ngày trên máy, không cần mạng: Giáng sinh từ 1/12 tới 6/1, Tết từ hai tuần trước mùng một tới một tuần sau, có sẵn ngày tới năm 2040. Nhớ chất liệu người dùng chọn trước đó để trả lại khi hết mùa.

```rust
let season = cino_ui::season::on(2027, 2, 6);
if let Some(kind) = season {
    ui.global::<Material>().set_season(kind as i32);
}
```

Noel cần đồ vật của nó, không chỉ cần len: `LightString`, `Snowfall` và `FestiveProp` (cây thông, người tuyết, hộp quà, gậy kẹo, mũ). Cho chúng một ý nghĩa nếu được: mỗi file xong là một hộp quà, dây đèn là tiến độ.

## Cảnh ở chân cửa sổ

`foot` của `MaterialGround` đưa cảnh của bộ cài xuống chân cửa sổ: thiên nga trên sóng của Sứ, dải pha lê của Kính, núi gấp của Giấy, sơn thuỷ của Mực, hoạ tiết áo len của Giáng sinh, nếp nhà và nồi bánh chưng của Tết. Cảnh đứng yên và chỉ vẽ một lần. Chừa chiều cao đó, đừng đặt chữ lên.

```slint
MaterialGround {
    foot: 104px;
}
```

`ModeCard` và `TrayPanel` mang một đường viền cùng nghề: sóng vào từ một đầu, vạch quang phổ, giải giấy gấp, nét bút, hàng len, chỉ vàng. Cửa sổ đã có `foot` thì cho `ModeCard` `scene: false`, một cảnh là đủ.

## Bộ cài

Cảnh lớn của từng chất liệu nằm trong `SetupLayout`. Xem [Bộ cài](setup.md).

## Màu

Chữ trên material dùng `Material.ink`, `Material.ink2` (chữ phụ), `Material.words` (màu accent) và `Material.on-fill` (trên phím đang bật). Các màu này đạt 4,5:1 trên surface đã vẽ, cả sáng lẫn tối, và có bài thử trong gallery giữ mức đó.

Phím đang bật mang màu của chính material: xanh cobalt, kính xanh, dấu son, mực đen. `Material.theme-accent: true` thì dùng accent của app. Cặp màu đó chưa được đo với mọi accent.

## Kính thật

`MaterialGround` và `TrayPanel` có `see-through`. Chỉ bật khi cửa sổ thật sự trong suốt và có lớp mờ phía sau, như ở [Cửa sổ Windows](windows.md#nền-cửa-sổ) với `BackdropMode::ClearGlass`, và `cino_ui::windows::should_reduce_transparency()` trả về false. Các trường hợp khác, kính là một tấm nền trơn và chữ vẫn dễ đọc.

## Âm thanh

| Khi nào | Cách dùng | Lúc đầu |
|---|---|---|
| Thông báo, lỗi, việc dài đã xong | `Material.notify(cue)`, tắt bằng `notice-sounds: false` | bật |
| Chạm, đổi chế độ | thành phần tự phát, bật bằng `touch-sounds: true` | tắt |

Số của từng tiếng theo thứ tự trong `cino_ui::sound::Cue`. Từ Rust: `cino_ui::sound::play(Kind::Paper, Cue::Notify)`. Tiếng phát trên Windows khi có feature `windows`, dưới dạng âm thanh hệ thống; trên hệ khác `play` trả về `false`, còn `sound::wav` cho cùng tiếng đó dưới dạng file WAV để app tự phát.

## Tốn bao nhiêu

- Surface được cache sau lần vẽ đầu, tối đa 24 MB, cái cũ nhất bị bỏ trước. `cino_ui::material::forget()` xoá sạch khi cửa sổ đóng.
- Cửa sổ đứng yên thì không vẽ gì. Khi một phím đang đổi, chỉ phím đó được vẽ lại.
- Đưa logo (`art`, hình trong `MaterialPicker`) đúng kích thước pixel khi hiện. Software renderer không làm mịn ảnh bị thu nhỏ.
- Đừng cho chiều rộng hay chiều cao của surface chạy animation: mỗi bước là một hình mới.
