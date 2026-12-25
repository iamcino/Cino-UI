# Bộ cài

**Tiếng Việt** · [English](setup.en.md)

Lần gặp đầu tiên của người dùng với app. `SetupLayout` gói cả lần gặp đó trong một màn hình 760x500: một tên, một câu, một nút. Bấm nút thì cảnh bắt đầu lớn lên, logo lấy màu theo tiến trình, và miếng cuối rơi vào chỗ khi xong.

Không có "Tiếp, Tiếp, Xong".

## Nối vào

```toml
slint = { version = "1.19.1", default-features = false, features = ["std", "backend-winit", "renderer-femtovg-wgpu", "renderer-software", "accessibility", "compat-1-2"] }
cino-ui = { version = "0.20.0", features = ["windows", "gpu", "renderer-software"] }
```

`gpu` cho card đồ hoạ vẽ cảnh. Máy không có card phù hợp thì CPU vẽ đúng cảnh đó.

```slint
import { SetupLayout, SetupState, Material, Lang } from "@cino-ui";
export { Theme, Lang, Material, SetupStage, SetupState } from "@cino-ui";

export component SetupWindow inherits Window {
    in property <SetupState> state;
    in property <float> progress: -1;
    callback install <=> layout.install;
    callback close <=> layout.close;
    callback drag <=> layout.drag;
    width: 760px;
    height: 500px;
    no-frame: true;
    layout := SetupLayout {
        app: "Cino Notes";
        about: Lang.t("Ghi chú nhanh trên Windows.", "Quick notes on Windows.");
        done-title: Lang.t("Ghi thôi", "Start writing");
        state: root.state;
        progress: root.progress;
        material <=> Material.kind;
    }
}
```

```rust
let ui = SetupWindow::new()?;
cino_ui::bind_materials!(ui.global::<Material>());
// Giữ `_stage` trong lúc cửa sổ còn mở.
let _stage = cino_ui::bind_setup!(ui, SetupStage, cino_ui::scene::mark::Mark::default());
```

`bind_setup!` dùng rendering notifier của cửa sổ. Slint chỉ cho mỗi cửa sổ một cái, nên app đừng đặt thêm.

## Kể từng đoạn

App chỉ đổi `state`. Chữ, cảnh và tiếng đi theo.

| `SetupState` | Người dùng thấy |
|---|---|
| `start` | Tên app, `about`, một ô chọn, nút Cài đặt |
| `upgrade` | Phiên bản mới, và cài đặt được giữ nguyên |
| `working` | Cảnh lớn lên theo `progress`. Để `-1` khi không biết còn bao lâu |
| `done` | `done-title`, nút mở app |
| `failed` | `error`, nút Thử lại. Cảnh lùi về lúc đầu |
| `remove`, `removing`, `removed` | Hỏi lại, cảnh gỡ dần, rồi trống |

Chữ "xong" chờ cảnh tới nơi mới hiện, nên hai thứ không bao giờ nói lệch nhau. `SetupLayout.shown` cho biết đoạn đang hiện.

## Cinder

`cinder: true` thêm Cinder cạnh bốn chất liệu. Cảnh là một bếp than: than và ấm nước được xếp sẵn, than ấm dần từ giữa ra theo tiến độ, xong việc thì tro phủ lên giữ lửa. Bếp chỉ nóng đều lên, không có ngọn lửa hay tia lửa. App chỉ dùng Cinder thì đặt `material: 6`.

## Mùa lễ

`season: true` thêm mùa trong `Material.season` làm lựa chọn cuối.

- Giáng sinh (`material: 4`): bộ cài thành hộp quà, mở nơ, ông già Noel giao từng mảnh logo.
- Tết (`material: 5`): lớp sơn được mài dần theo tiến độ, hiện ra đêm giao thừa bên nồi bánh chưng, xong thì có pháo hoa.

Với bản cập nhật mang theo mùa, mở ở `state: upgrade` và `material: 4` hoặc `5`. Cảnh mùa lo phần cập nhật, xong thì người dùng chọn theme họ thích. Hết mùa thì bỏ `season`.

## Logo của bạn

`Mark` là hình của logo trong ô vuông 256: các thanh, và đường màu chạy qua chúng. Thanh cuối là thanh rơi vào chỗ. Kit tự vẽ các thanh bằng sứ, kính, giấy, mực, than, và len hoặc sơn mài khi vào mùa.

```rust
use cino_ui::scene::mark::{Bar, Mark};

let bar = |from, to| Bar { from, to, radius: 26.0, above: -999.0, below: 999.0, tint: [[0.02, 0.20, 0.86], [0.09, 0.30, 1.0]] };
let mark = Mark {
    bars: vec![bar([66.0, 60.0], [66.0, 196.0]), bar([190.0, 60.0], [190.0, 196.0])],
    flow: vec![[66.0, 34.0], [66.0, 196.0], [190.0, 34.0]],
    hat: None,
    ..Mark::default()
};
```

Đã có hình vẽ riêng thì trả chúng qua `paint`: mỗi chất liệu ba hình, `Mold` (chưa có màu), `Body` và `Tip` (miếng cuối). `hat` và `snow` đặt chỗ cho mũ và tuyết của Giáng sinh; `None` là không có. Giấy gói quà tự in logo này.

Muốn logo đứng chỗ khác trong từng cảnh thì dùng `adapt`: nó nhận `Look` và đổi thanh, đường màu, mũ, tuyết cho riêng cảnh đó. Hình vẽ riêng thì `paint` đã nhận `Look`, chỉ cần `adapt` đổi `flow`, `hat` và `snow` theo.

```rust
use cino_ui::scene::{mark::Mark, Look};
use std::sync::Arc;

let mark = Mark {
    adapt: Some(Arc::new(|look, mark| {
        if look == Look::Tet {
            // Cao hơn mái nhà.
            mark.bars.iter_mut().for_each(|b| (b.from[1], b.to[1]) = (b.from[1] - 36.0, b.to[1] - 36.0));
            mark.flow.iter_mut().for_each(|p| p[1] -= 36.0);
        }
    })),
    ..Mark::default()
};
```

Logo nằm trong vùng dưới đây thì không che vật nào của cảnh khi đã làm xong. Số là x, y trong ô vuông 256.

| `material` | Cảnh | Từ | Tới | Vật ở ngoài vùng này |
|---|---|---|---|---|
| 0 | Sứ | 20, 52 | 196, 220 | mây, thiên nga, tre |
| 1 | Kính | 8, 8 | 248, 248 | không có |
| 2 | Giấy | 48, 28 | 248, 248 | hạc giấy |
| 3 | Mực | 20, 68 | 248, 228 | đàn chim, con thuyền |
| 4 | Noel | 8, 8 | 248, 200 | xe trượt tuyết, nhà |
| 5 | Tết | 8, 8 | 174, 176 | mái nhà, cây nêu, hoa đào |
| 6 | Cinder | 8, 8 | 248, 176 | ấm nước |

Icon khay cũng làm được từ `Mark` này, xem [Windows](windows.md#icon-khay).

## Sẵn có

- Tiếng Việt và tiếng Anh, có nút đổi ngay trên cửa sổ (`languages`).
- Sáng và tối, theo `Theme.dark`.
- Bàn phím, trình đọc màn hình. Tương phản cao thì cảnh nhường chỗ cho màu của Windows.
- `Motion.reduced`: không chạy cảnh, tới thẳng kết quả.
- Âm thanh riêng cho từng chất liệu, tắt bằng `sounds: false`.
- Cảnh đứng yên thì không vẽ gì thêm.

Cần ảnh tĩnh cho tài liệu hoặc test thì gọi `_stage.still()`.
