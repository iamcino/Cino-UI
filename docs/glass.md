# Kính

**Tiếng Việt** · [English](glass.en.md)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="images/glass-dark-vi.webp">
  <img src="images/glass-light-vi.webp" alt="Một app bằng kính, desktop hiện qua cửa sổ">
</picture>

Kính là một [chất liệu](materials.md) của kit: `Material.kind: 1`. Không cần bật gì thêm để có khúc xạ và tán sắc ở mép. Trang này nói cách cho desktop hiện qua cửa sổ, và cách để người dùng chỉnh độ trong.

## Kính cư xử thế nào

- **Mép bẻ cong ánh sáng.** Giữa tấm kính phẳng nên không bẻ gì, chữ luôn thẳng. Ở vai cong, đỏ lệch ít nhất, xanh lệch nhiều nhất, nên cạnh xa đèn có một vệt màu mỏng.
- **Bóng có ánh sáng.** Ánh sáng đi xuyên qua rồi rơi vào chính cái bóng.
- **Phím dày, thẻ mỏng.** Phím là khối pha lê, thẻ là tấm kính mỏng nên mép nhẹ hơn. Đừng đặt thẻ trong thẻ: với nội dung đã có thẻ riêng như `DataTable`, dùng `GroupBox { framed: false; }`.
- **Chạm vào thì sáng lên từ chỗ chạm.** Có feature `gpu` thì chỗ đang chọn còn nổi lên thành [giọt kính](materials.md#giọt-kính).

## Cho desktop hiện qua

Cần Windows 11, góc cửa sổ `CornerMode::Auto` hoặc `Smooth`, và feature `materials`. Đặt nền của cửa sổ:

```slint
export { Theme, Material } from "@cino-ui";

WindowShell {
    ground: true;
    // nội dung
}
```

Rồi báo cho kit biết khi cửa sổ đã thật sự trong suốt. Hàm `apply_backdrop` ở [Cửa sổ Windows](windows.md#nền-mờ-và-mica) làm việc đó. Phần dành cho kính:

```rust
let glass = material.get_glass() && !should_reduce_transparency();
let mode = if glass { BackdropMode::ClearGlass } else { BackdropMode::None };
let applied = set_window_backdrop(ui.window(), mode, theme.get_dark()).is_ok();
material.set_see_through(glass && applied);
```

Gọi lại khi người dùng đổi chất liệu và khi hệ thống đổi. Đừng đặt `see-through` khi Windows chưa nhận lệnh, vì chữ sẽ nằm trên nền trống.

## Độ trong

`Material.clarity` đi từ 0 đến 1. Mức 0 là kính đặc, 0,5 là mức kit chọn sẵn, 1 là trong nhất. `AppearanceGroup` tự hiện thanh "Độ trong của kính" khi desktop đang hiện qua, và `bootstrap!` lưu lựa chọn.

Nền càng trong thì thẻ càng đặc để bù lại, nên chữ trên thẻ giữ ít nhất 4,5:1 trên mọi hình nền, ở mọi mức. `tools/contrast.py` kiểm việc này với nền đen, tối, xám, sáng và trắng. Chữ đặt thẳng lên nền cửa sổ thì chỉ nên là tiêu đề.

| Token | Là gì |
|---|---|
| `Material.clear` | Kính đang nhìn xuyên ra desktop |
| `Material.ground-cover`, `Material.card-cover` | Nền và thẻ che bao nhiêu, 0 đến 1 |
| `Material.veil` | Màu của lớp che |
| `Material.pane`, `Material.pane-edge` | Nền thanh bên và vạch cạnh nó |

## Hạn chế

- `BackdropMode::ClearGlass` dùng một hàm Windows không công bố, có thể đổi sau một bản cập nhật. Hãy thử lại trên nền sáng và tối.
- Windows tắt hiệu ứng trong suốt, hoặc bật tương phản cao: kính thành nền đặc.
- App tự đặt `MaterialGround` trong `WindowShell` thì đừng bật `ground: true`, nếu không lớp phủ bị đặt hai lần. Cho `background` của `WindowShell` trong suốt khi `Material.clear` bật.
- `Page.fade-edges` với màu đặc hiện thành một dải trên kính trong. Tắt nó khi `Material.clear` bật.
- Danh sách mở ra kín cửa sổ và có nền riêng: ẩn trang bên dưới, nếu không trang đó hiện qua kính.
- Phần làm mờ desktop là của Windows. Kit không làm mờ nội dung bên trong app.
