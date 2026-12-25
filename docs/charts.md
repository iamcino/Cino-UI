# Biểu đồ

**Tiếng Việt** · [English](charts.en.md)

Các biểu đồ chính là giao diện, không phải hình đặt bên cạnh: trỏ vào, bấm vào, tô lên được. Khi app dùng một [material](materials.md), biểu đồ được làm từ chính material đó và phản ứng với tay theo đúng cách của nó.

## Bật lên

```toml
cino-ui = { version = "0.19.0", features = ["windows", "gl", "renderer-software"] }
```

Export global và các struct từ file `.slint` chính của app:

```slint
export { Material, Charts, ChartFrame, Band, Tile } from "@cino-ui";
```

Nối một lần và giữ giá trị trả về cho tới khi cửa sổ đóng:

```rust
let ui = MainWindow::new()?;
cino_ui::bind_materials!(ui.global::<Material>());
let _charts = cino_ui::bind_charts!(ui, Charts);
```

`bind_charts!` dùng rendering notifier của cửa sổ. Slint chỉ cho mỗi cửa sổ một cái, nên app không được đặt cái khác, và `bind_setup!` phải nằm ở cửa sổ riêng.

## Phần card đồ hoạ làm

Có feature `gl` và FemtoVG thì card đồ hoạ vẽ biểu đồ. Màu đến ra sao là tùy material:

| Material | Khi chọn một ô, tô một giờ |
|---|---|
| Sứ | xanh cobalt loang ra dưới men |
| Kính | gợn sóng chạy tới mép, màu theo sau |
| Giấy | đóng dấu một lần, góc giấy gập lại |
| Mực | loang theo thớ giấy, càng lúc càng chậm |
| Noel | chạy qua từng mũi len |
| Tết | mài ra từng vòng, tới lớp vàng lá |

Màu bắt đầu ở chỗ ngón tay; dùng bàn phím thì từ giữa. Khi giảm chuyển động, trạng thái cuối hiện ngay. Không có gì thay đổi thì không vẽ gì.

Không có `gl`, dùng software renderer hoặc trong contrast theme của Windows, biểu đồ là hình phẳng, vẫn đủ chữ, phím và kết quả như nhau.

## Các dải và danh sách của chúng

```slint
import { BandChart, Charts, SmoothRect } from "@cino-ui";

chart := BandChart {
    label: "Tốc độ từng file";
    most: 100;
    series: [
        { label: "ubuntu.iso", text: "42 MB/s", values: [12, 30, 41, 42] },
        { label: "photos.zip", text: "13 MB/s", values: [0, 6, 12, 13] },
    ];
}
for f[i] in chart.series: HorizontalLayout {
    SmoothRect { width: 12px; height: 12px; fill: Charts.tone(i, chart.series.length); }
    Text { text: f.label + ", " + f.text; font-weight: chart.current == i ? 600 : 400; }
}
```

Cho `values` dài bằng nhau ở mọi dải. Khi một giá trị mới vào cuối và giá trị cũ nhất rời đi, biểu đồ trượt tới một bước.

## Vài con số cạnh nhau

`StatRows` dựng từ chính phím và rãnh của chất liệu, nên đẹp như nhau trên card đồ họa lẫn CPU và không cần `bind_charts!`. Cùng một bộ `rows`, đổi `kind` là đổi cách trình bày:

- `StatStyle.groove`: mỗi hàng một rãnh, phần nào dài theo số đó và số nằm ngay trên nó. Hợp để so các hàng với nhau.
- `StatStyle.abacus`: hạt trên thanh, mỗi hạt là một lượng tròn, cả thanh là `most`. Hợp với phần đã dùng trong một tổng. Kit tự chọn 1, 2 hoặc 5 kèm số 0 để hạt luôn đủ lớn, đọc lại qua `bead`.
- `StatStyle.sides`: hai số đối diện, như thu và chi, trước và sau.

```slint
import { StatRows, StatStyle } from "@cino-ui";

disks := StatRows {
    kind: StatStyle.abacus;
    total: "640 GB";
    title: "đã dùng trên ba ổ";
    names: ["Phim", "Game", "Ảnh"];
    note: "Mỗi hạt là " + disks.bead + " GB";
    most: 512;
    rows: [
        { label: "Ổ D", text: "340 GB", note: "trên 500", parts: [140, 120, 80], texts: ["140 GB", "120 GB", "80 GB"] },
    ];
}
```

`most` là số ứng với một hàng đầy. Mỗi hàng tối đa ba phần, nhiều hơn thì gộp phần còn lại. Khi số đổi, đổi đúng hàng đó trong model để các phần chạy tới chỗ mới. Hàng có `details` mới bấm được.

## Chọn biểu đồ nào

- `BandChart`: các phần cộng lại thành một tổng theo thời gian, như tốc độ của từng file.
- `StatRows`: so vài con số và xem mỗi số gồm những gì. Tới khoảng tám hàng.
- `TileMap`: chọn theo độ lớn, như thứ cần xóa. Hơn hai mươi ô thì thêm một danh sách cho các ô nhỏ.
- `WeekPainter`: lịch theo giờ. Hai tới bốn brush, brush cuối để trống giờ đó.

Biểu đồ nào cũng cần con số bằng chữ ở bên cạnh. `label` là tên cho trình đọc màn hình, và từng phần tự đọc nhãn và chữ của nó.
