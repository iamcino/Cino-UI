# Bố cục app

**Tiếng Việt** · [English](layouts.en.md)

Kit có một khung điều hướng tự đổi theo bề rộng cửa sổ (`NavigationView`) và vài khối dựng sẵn (`Splitter`, `Pane`, `PageHeader`, `Breakpoints`, `SelectorBar`, `CommandBar`, `SidePane`, `WizardSteps`, `ActionBar`, `CompactShell`). Các bố cục dưới đây ghép từ chúng. Không bố cục nào bắt buộc: app chọn theo mục tiêu và tầm nhìn thiết kế của mình, hoặc tự thiết kế cái mới rồi [bổ sung vào kit](../CONTRIBUTING.md). Gallery có bản chạy được ở trang **Bố cục**, app mẫu `examples/starter` dùng bố cục 1.

## Điểm ngắt

| Bề rộng cửa sổ | Lớp | Thanh điều hướng (`pane-mode: auto`) |
|---|---|---|
| Dưới 641px | nhỏ (`Breakpoints.size-class(w) == 0`) | Hàng trên cùng có nút menu và tên trang; bấm nút để mở thanh điều hướng đè lên nội dung |
| 641px đến 1007px | vừa (`1`) | Thanh icon 48px; nút menu mở thanh đầy đủ đè lên nội dung |
| Từ 1008px | lớn (`2`) | Thanh 220px có nhãn; nút menu thu về thanh icon (`collapsed`) |

Esc, bấm ra ngoài hoặc chọn một mục sẽ đóng thanh đang đè. Trong thanh icon, tên mục vẫn là tên đọc cho trình đọc màn hình.

## Mười hai bố cục

### 1. Thanh bên và trang cài đặt

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="images/settings-dark-vi.webp">
  <img src="images/settings-light-vi.webp" alt="Trang cài đặt với thanh bên">
</picture>

Dùng cho cài đặt và tiện ích nhỏ. Mục Cài đặt nằm dưới cùng (`footer-items`).

```slint
nav := NavigationView {
    brand: "Tên app";
    title: root.page-title;           // hiện cạnh nút menu khi cửa sổ hẹp
    selected <=> root.page;
    items: [{ text: "Tổng quan", icon: Fluent.home, section: "Ứng dụng" }];
    footer-items: [{ text: "Cài đặt", icon: Fluent.settings }];
    if root.page == 0: Page { ... }
    if root.page == 1: Page { title: "Cài đặt"; AppearanceGroup { } }
}
```

`selected` đếm `items` trước rồi tới `footer-items`, nên mục Cài đặt ở trên là số 1. Trong cửa sổ không viền, đặt `AppLayout.sidebar-width: nav.pane-width` để màu thanh điều hướng chạy lên tới mép trên.

### 2. Dashboard

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="images/overview-dark-vi.webp">
  <img src="images/overview-light-vi.webp" alt="Trang tổng quan">
</picture>

Đầu trang cố định, lưới thẻ tự chọn số cột, cột nội dung rộng tối đa `Theme.content-wide` (1200px).

```slint
VerticalLayout {
    PageHeader { title: "Tổng quan"; column-max: Theme.content-wide; PillButton { text: "Xuất"; } }
    grid := Rectangle {
        property <int> cols: Breakpoints.columns(self.width, 220px, Theme.sp-3, 4);
        property <length> cell: Breakpoints.cell-width(self.width, self.cols, Theme.sp-3);
        for t[i] in tiles: StatTile {
            x: mod(i, grid.cols) * (grid.cell + Theme.sp-3);
            y: floor(i / grid.cols) * (96px + Theme.sp-3);
            width: grid.cell;
            height: 96px;
            value: t.value;
            label: t.label;
        }
    }
}
```

### 3. Ba khung: danh sách và chi tiết

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="images/notes-dark-vi.webp">
  <img src="images/notes-light-vi.webp" alt="Danh sách ghi chú và nội dung đang chọn">
</picture>

Thư, trình tải xuống, ghi chú. `Splitter` giữ cỡ danh sách trong giới hạn; lưu `position` vào cài đặt của app để nhớ cỡ người dùng chọn.

```slint
property <bool> wide: Breakpoints.size-class(self.width) == 2;
HorizontalLayout {
    if root.wide || !root.show-detail: Pane {
        width: root.wide ? split.position : parent.width;
        raised: true;
        title: "Hộp thư";
        // danh sách
    }
    if root.wide: split := Splitter { position: 320px; minimum: 280px; maximum: 360px; }
    if root.wide || root.show-detail: Pane {
        show-back: !root.wide;
        back => { root.show-detail = false; }
        // chi tiết
    }
}
```

Khi cửa sổ hẹp chỉ một khung hiện; khung chi tiết có mũi tên quay lại (`show-back`).

### 4. Tab trên cùng

Cài đặt có vài nhóm ngang hàng, trình xem nhiều chế độ. Rộng tối thiểu 480px; hẹp hơn hàng tab cuộn ngang.

Web: `cino-selector-bar` hoặc `cino-segmented` trong `web/app.css`.

```slint
VerticalLayout {
    SelectorBar {
        label: "Mục cài đặt";
        items: ["Chung", "Mạng", "Nâng cao"];
        current <=> root.tab;
    }
    if root.tab == 0: Page { ... }
    if root.tab == 1: Page { ... }
}
```

### 5. Nội dung và bảng thuộc tính

Trình sửa, trình quản lý tệp. Thanh lệnh trên, nội dung giữa, bảng thuộc tính 280-320px bên phải. Từ 1008px bảng nằm cạnh nội dung; hẹp hơn bảng nổi lên trên, Esc hoặc nút đóng tắt nó.

Web: `cino-split` + `cino-side-pane` trong `web/app.css`, cùng điểm ngắt 1008px; ví dụ `web/examples/split.html`.

```slint
area := Rectangle {
    VerticalLayout {
        x: 0px;
        width: parent.width - pane.docked-width;
        CommandBar {
            CommandButton { icon: Fluent.add; text: "Thêm"; }
            CommandButton { icon: Fluent.edit; text: "Thuộc tính"; checked: root.pane-open; clicked => { root.pane-open = !root.pane-open; } }
        }
        // nội dung
    }
    pane := SidePane {
        area-width: parent.width;
        x: parent.width - self.width;
        height: parent.height;
        title: "Thuộc tính";
        open <=> root.pane-open;
        // các ô thuộc tính
    }
}
```

### 6. Trình hướng dẫn

Cài đặt lần đầu, nhập dữ liệu. Thanh bước dưới tiêu đề, một thẻ giữa trang, thanh nút dưới cùng. Rộng tối thiểu 480px.

```slint
VerticalLayout {
    WizardSteps { steps: ["Chọn thư mục", "Chọn tệp", "Xác nhận"]; current: root.step; }
    // thẻ nội dung của bước, canh giữa, rộng tối đa content-max
    ActionBar {
        PillButton { text: "Quay lại"; enabled: root.step > 0; }
        PillButton { text: "Huỷ"; }
        PillButton { text: "Tiếp"; primary: true; }
    }
}
```

### 7. Tiện ích gọn

Cửa sổ nhỏ cỡ cố định hoặc bảng mở từ icon khay, một cột, khoảng 320x480.

Web: `cino-compact` trong `web/app.css`, ví dụ `web/examples/compact.html` (376x454, `cino-dense`).

```slint
CompactShell {
    title: "Tên app";
    status: "Đã cập nhật lúc 16:58";
    settings => { ... }
    SearchBox { }
    ToggleRow { title: "Tăng tốc mạng"; }
}
```

Trạng thái rỗng dùng `EmptyState`, đang tải dùng `Skeleton` (quy tắc 10).

### 8. Danh sách việc

Thanh điều hướng, breadcrumb và nút ở đầu trang, ô tìm, danh sách.

```slint
VerticalLayout {
    PageHeader {
        parent: "Dự án";               // "Dự án › Cino UI", bấm "Dự án" gọi parent-clicked
        title: "Cino UI";
        parent-clicked => { root.page = 0; }
        TextField { width: 180px; placeholder: "Tìm"; }
        PillButton { text: "Thêm việc"; primary: true; }
    }
    Page { top-inset: Theme.sp-2; column-max: Theme.content-wide; ... }
}
```

### 9. Điện thoại và máy tính bảng

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="images/phones-dark-vi.webp">
  <img src="images/phones-light-vi.webp" alt="Ba màn hình điện thoại">
</picture>

App Slint trên Android hoặc màn hình cảm ứng nhỏ, theo Material 3 Expressive và iOS 26. `MobileShell` đổi theo bề rộng: dưới 600px là thanh tab dưới đáy (`NavBar`), 600-839px là rail thu gọn (`NavRail`, 96px), từ 840px là rail mở (220px, nhãn bên cạnh icon). Bật `Theme.touch` cho control 44px, truyền vùng an toàn của cửa sổ (`safe-area-insets`).

- Thanh tab nổi (viên nang, bật bằng `floating: true`) thu nhỏ còn tab hiện tại khi trang cuộn xuống (`minimized` nối với `MobilePage.scrolled-down`); nút tìm kiếm tròn đứng riêng (`show-search`). Thanh dính đáy (mặc định) chiếm hết bề ngang.
- `MobilePage` có tiêu đề lớn 34px, cuộn lên thì gập vào `TopAppBar`.
- Thao tác theo ngữ cảnh (đã chọn một mục) dùng `FloatingToolbar` thay chỗ `Fab`; thêm mới dùng `Fab` hoặc `BottomSheet`.
- Vuốt trái/phải trên nội dung để chuyển tab (`swipe-tabs`).
- Bọc app trong `BackScope` để nút Back của Android đóng lớp trên cùng trước (bảng trượt, trang con, tìm kiếm), rồi mới về tab đầu và thoát.
- Mở một mục: `SubPage` trượt vào trên điện thoại; từ 600px dùng `ListDetail` để danh sách và chi tiết nằm cạnh nhau.
- Bàn phím ảo: nối `keyboard: root.virtual-keyboard-size.height` cho `MobileShell`, `BottomSheet`, `SearchView`, `AuthPage`.
- Xoá bằng `SwipeRow` thì kèm `Snackbar` có Hoàn tác, và cùng lệnh đó trong `ActionSheet` khi nhấn giữ, vì không phải ai cũng vuốt được. Tắt `swipe-tabs` ở trang có dòng vuốt.

Web: `web/mobile.css` + `web/mobile.js`, ví dụ `web/examples/mobile.html` (cài được như app, có manifest). App mẫu Android: `examples/mobile`.

```slint
shell := MobileShell {
    destinations: [{ text: "Trang chủ", icon: Fluent.home, selected-icon: Fluent.home-filled }, ...];
    current <=> root.tab;
    inset-top: root.safe-area-insets.top;
    inset-bottom: root.safe-area-insets.bottom;
    minimized: root.scrolled-down;
    if root.tab == 0: MobilePage {
        title: "Trang chủ";
        top-inset: shell.content-top;
        bottom-space: shell.content-bottom;
        changed scrolled-down => { root.scrolled-down = self.scrolled-down; }
        GroupBox { ... }
    }
}
```

### 10. Cửa sổ nhỏ và bảng cạnh khay

Cho app cài một lần rồi quên. Một thẻ nói trạng thái bằng chữ lớn và chứa điều khiển để đổi nó; một thẻ nhiều hàng cho thấy mọi giá trị đang dùng. Không có thanh bên. Icon khay mở `TrayPanel` với cùng các lựa chọn. Mã mẫu: [Chất liệu và âm thanh](materials.md#một-cửa-sổ-nhỏ).

### 11. Bộ cài

Một màn hình 760x500, một nút. Cảnh lớn lên theo tiến trình và logo của app lấy màu dần. Có đủ cài, cập nhật, lỗi và gỡ. Hướng dẫn: [Bộ cài](setup.md).

```slint
SetupLayout {
    app: "Tên app";
    about: "App làm gì, trong một câu.";
    state: root.setup-state;
    progress: root.setup-progress;
    install => { ... }
}
```

### 12. Cửa sổ lớn theo việc cần làm

Bốn cửa sổ để làm việc, mỗi cái có một ý riêng. Gallery chạy chúng ở trang **Cửa sổ lớn**.

| Việc cần làm | Phần | Ý của nó |
|---|---|---|
| Một thứ giữa nhiều thứ, ở vài nơi | `ThreeColumns` | Dòng được chọn và trang đang mở là một miếng: dòng là tab của trang |
| Xử lý nhiều thứ một lúc | `DataTable` với `selectable`, `SelectionBar` | Kéo dọc các dòng để chọn; một thanh nổi lên và nói phần đã chọn cộng lại là bao nhiêu |
| Cài đặt làm đổi giao diện | `PreviewStage`, `PreviewRow` | Bản mẫu là đồ thật, và một viền chỉ ra phần mà dòng dưới con trỏ sẽ đổi |
| Đã biết lệnh cần gõ | `CommandPalette` | Dòng được chọn chính là phím Enter: nó lún xuống cùng phím của bạn |

Bản mẫu và các dòng dùng chung một số, `at`:

```slint
PreviewStage {
    at <=> root.at;
    height: 280px;
    spots: [{ x: 12px, y: 12px, width: 240px, height: 40px }];
    Text { x: 22px; y: 20px; text: "Preview"; font-size: root.size * 1px; }
}
PreviewRow {
    index: 0;
    title: "Text size";
    at <=> root.at;
    Slider { width: 240px; minimum: 12; maximum: 18; step: 1; value <=> root.size; }
}
```

Cửa sổ không có sidebar có thể đặt vài nơi của nó trong `PageTabs`.

## Mười quy tắc bố cục

1. **Lưới 4px.** Mọi khoảng cách lấy từ `sp-1` đến `sp-8`. Khoảng giữa các nhóm lớn hơn khoảng trong nhóm.
2. **Điểm ngắt theo Fluent.** Dưới 641px là nhỏ, từ 641px là vừa, từ 1008px là lớn. Khung tự đổi theo bề rộng cửa sổ; app đọc `Breakpoints` thay vì tự tính.
3. **Độ rộng khung có giới hạn.** Thanh bên 220px (thanh icon 48px), danh sách 280-360px, chi tiết từ 400px, bảng bên phải 280-320px. `Splitter` giữ trong giới hạn đó.
4. **Độ dài dòng chữ.** Form và văn bản tối đa `content-max` (760px). Danh sách và bảng tối đa `content-wide` (1200px). Chỉ ảnh và biểu đồ được tràn hết bề rộng.
5. **Đầu trang một mẫu.** Tiêu đề trang, dòng mô tả, nút hành động canh phải cùng hàng tiêu đề (`PageHeader`). Mỗi màn hình có tối đa một nút chính màu nhấn.
6. **Hành động đặt đúng chỗ.** Hành động cho cả trang ở đầu trang. Hành động cho một dòng ở cuối dòng hoặc trong menu chuột phải. Bước xác nhận ở thanh nút dưới cùng, Huỷ bên trái nút chính.
7. **Một đường canh trái.** Tiêu đề, nhóm và nội dung bắt đầu từ cùng một mép. Số và đơn vị canh phải trong bảng.
8. **Chỉ vùng nội dung cuộn.** Thanh tiêu đề, thanh điều hướng, đầu trang và thanh nút dưới cùng đứng yên; mỗi khung cuộn riêng. Vì vậy `PageHeader` đứng ngoài `Page`.
9. **Mật độ.** Chuẩn: nút 32px, mục danh sách 36px, thanh 40px. Gọn (`Theme.compact: true`): nút 28px, mục danh sách 32px, thanh 36px, không thấp hơn ngưỡng 28px của vùng bấm. Một cửa sổ chỉ một mật độ, đặt một lần lúc mở. Web dùng `cino-dense` cho cùng cỡ.
10. **Trạng thái rỗng, đang tải và lỗi.** Danh sách rỗng có biểu tượng, một câu và một nút. Đang tải quá nửa giây thì dùng khung xương thay vì vòng xoay. Lỗi dùng `NoticeStrip` ngay trên vùng bị ảnh hưởng.

## Thanh tiêu đề kiểu Windows 11

`AppLayout` và `TitleBar` nhận `title-alignment: left`, `icon` (icon app 16px trước tiêu đề) và `title-inset`. Mặc định tiêu đề ở giữa. Hàng tiêu đề chỉ có chữ để cả dải vẫn kéo được cửa sổ: nút quay lại, ô tìm và nút lệnh đặt ở `PageHeader` ngay dưới.
