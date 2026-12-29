# Component

**Tiếng Việt** · [English](components.en.md)

Mọi tên trong trang này import từ `@cino-ui`:

```slint
import { GroupBox, ToggleRow, PillButton } from "@cino-ui";
```

Trang này cho biết mỗi component dùng để làm gì. Danh sách đầy đủ thuộc tính nằm ngay đầu mỗi component trong thư mục [`ui/`](../ui). Muốn xem tận mắt thì chạy gallery: `cargo run -p cino-ui-gallery`.

**Chọn nhanh**

| Cần | Dùng |
|---|---|
| Khung chính của app | `NavigationView`, trên điện thoại là `MobileShell` |
| Trang cài đặt | `Page`, `GroupBox`, `ToggleRow`, `AppearanceGroup` |
| Bật hoặc tắt ngay | `Switch`, `ToggleRow` |
| Chọn rồi mới xác nhận | `Checkbox` |
| Chọn một trong 2 đến 4 mục ngắn | `Segmented` |
| Chọn một trong nhiều mục | `ComboBox`, hoặc `RadioRow` khi cần mô tả từng mục |
| Hỏi trước khi làm việc không quay lại được | `Dialog`; việc nhỏ thì `PillButton` với `confirm` |
| Cửa sổ nhỏ, cài một lần rồi quên | `ModeCard` hoặc `StateCard`, `MaterialRow`, `TrayPanel` |
| Cửa sổ bộ cài | `SetupLayout` |
| Báo xong việc, không cần trả lời | `Toast`, trên điện thoại là `Snackbar` |
| Báo lỗi ngay chỗ xảy ra | `NoticeStrip` |
| Danh sách chưa có gì | `EmptyState` |
| Đang tải | `Skeleton`, `ProgressBar`, `RingProgress` |

## Điều hướng và trang

`ui/navigation.slint`. Gallery: **Bố cục**.

| Tên | Công dụng |
|---|---|
| `Sidebar` | Thanh bên đầy chiều cao, màu theo chất liệu đang dùng (`Material.pane`); tự giãn hết chiều cao cửa sổ, các mục xếp từ trên xuống |
| `SidebarBrand` | Tên và dấu ứng dụng trên đầu thanh bên |
| `SidebarSection` | Nhãn nhóm nhỏ chia các mục thanh bên |
| `SidebarItem` | Một mục điều hướng trên thanh bên; `dot` hiện chấm trạng thái; `indicator` thêm vạch nhấn ngắn ở mục đang chọn (dùng cho thanh trang Cài đặt); `compact` chỉ hiện icon (thanh icon 48px), `selected-icon` là bản Filled khi chọn; `badge` hiện số đếm ở cuối dòng; `has-focus` báo dòng đang giữ focus |
| `Page` | Trang nội dung tự cuộn; `title` đặt tiêu đề trang khi cửa sổ không có hàng tiêu đề hợp nhất, `description` đặt câu mô tả đầu trang, cột rộng tối đa `content-max` và canh giữa; `fade-edges` cho nội dung mờ dần ở mép còn cuộn được; `reveal(y, height)` cuộn tới một phần, kể cả khi phần đó đang mở ra |
| `NavigationView` | Khung điều hướng tự đổi theo bề rộng cửa sổ: thanh 220px có nhãn từ 1008px, thanh icon 48px từ 641px, nút menu khi hẹp hơn; mục cuối (`footer-items`) ghim dưới cùng; `pane-width` để tô dải tiêu đề. Xem [layouts.md](layouts.md) |
| `NavItem` | Struct một mục: `text`, `icon`, `selected-icon` (bản Filled khi chọn), `dot`, `section` |
| `NavPaneMode` | Enum: `auto`, `expanded`, `compact`, `minimal` |
| `Breakpoints` | Global điểm ngắt Fluent (641px, 1008px), `size-class(w)`, `columns(...)` và `cell-width(...)` cho lưới thẻ |
| `Splitter` | Thanh kéo đổi cỡ khung, giữ trong `minimum`/`maximum`; mũi tên, Home/End |
| `Pane` | Một khung (danh sách, chi tiết) có hàng tiêu đề và mũi tên quay lại khi cửa sổ hẹp |
| `PageHeader` | Đầu trang cố định: tiêu đề, breadcrumb (`parent`), mô tả, nút hành động canh phải; `inset: false` bỏ lề khi nằm trong cột đã có lề |

## Điều khiển và hàng cài đặt

`ui/widgets.slint`. Gallery: **Điều khiển**, **Danh sách**.

| Tên | Công dụng |
|---|---|
| `Switch` | Công tắc trượt bật/tắt |
| `Slider` | Thanh trượt chọn giá trị trong khoảng `minimum` đến `maximum`, bước `step`, callback `changed` |
| `GroupBox` | Thẻ nhóm cài đặt bo góc |
| `RowSeparator` | Vạch ngăn mảnh giữa các dòng |
| `ListRow` | Một dòng của danh sách phẳng (lượt tải, tệp, lịch sử): không thẻ riêng, vạch mảnh giữa các dòng, nền nhạt khi rê chuột hoặc chọn, vạch nhấn ngắn ở mép trái dòng đang chọn |
| `Row` | Dòng tiêu đề, phụ đề và nội dung đuôi. Control rộng xuống dưới nhãn khi chật, ví dụ lúc chữ Windows lớn |
| `ToggleRow` | Dòng có sẵn `Switch` |
| `Segmented` | Chọn một trong vài lựa chọn nằm ngang; `icons` thêm icon trước nhãn |
| `PillButton` | Nút viên; `primary` tô màu nhấn, hỗ trợ `loading`; `progress` tô dần ngay trong nút, `confirm` hỏi lại ngay trên nút rồi mới gọi `clicked` |
| `RadioRow` | Dòng lựa chọn dọc; `logo` thay tên bằng logo, `icon` đặt biểu tượng vuông trước tên |
| `Swatch` | Ô chọn màu nhấn |
| `TextField` | Ô nhập văn bản một dòng; `label` là tên cho trình đọc màn hình (mặc định là `placeholder`) |
| `ValueRow` | Dòng hiển thị giá trị bấm được |
| `LinkRow` | Dòng liên kết gồm icon, tiêu đề, phụ đề |
| `PowerButton` | Nút nguồn tròn cỡ lớn, sáng màu nhấn khi bật |
| `ScrollBar` | Thanh cuộn mảnh cho `Flickable` |
| `Badge` | Nhãn viên nhỏ; `tone` chọn màu theo token trạng thái; `icon` thêm icon 12px trước chữ |
| `BadgeTone` | Enum tông nhãn: `accent`, `success`, `warning`, `danger`, `neutral` |
| `StatTile` | Ô số liệu: một con số lớn và nhãn. `idle` làm mờ khi chưa có số; `icon`, `note`, `value-color`; `dense` cho ô nhỏ. Khi chật thì ẩn đường nhỏ trước, rồi thu nhỏ con số |
| `SummaryCard` | Thẻ tóm tắt bấm được: icon, tiêu đề, mô tả, nhãn trạng thái, mũi tên |
| `LinkText` | Chữ dạng liên kết theo màu nhấn |
| `ProgressBar` | Thanh tiến độ xác định hoặc không xác định; `bar-height` đổi độ dày; dưới 12px thì vẽ phẳng cho rõ |
| `ProgressState` | Enum trạng thái: `normal`, `paused`, `error`, `indeterminate`, `success` |
| `RingProgress` | Vòng tiến độ: `value` 0 đến 1, `center-text` ở giữa (mặc định phần trăm), `size`, `stroke-width`, `color` |
| `BarDatum` | Struct một cột: `label`, `value` (0 đến 1), `highlight` |
| `MiniBarChart` | Biểu đồ cột nhỏ từ `bars: [BarDatum]`; cột `highlight` tô màu nhấn. `title` là tên biểu đồ cho trình đọc màn hình (mặc định "Biểu đồ cột"), `value-texts` là chữ đọc cho từng cột (mặc định phần trăm) |

## Nhập liệu và hiển thị

`ui/controls.slint`. Gallery: **Nhập liệu**.

| Tên | Công dụng |
|---|---|
| `Checkbox` | Hộp chọn có nhãn; `indeterminate` hiện gạch ngang (chọn một phần), lần bấm sau thành dấu tích; Space bật tắt |
| `ComboBox` | Danh sách thả xuống từ `model: [string]`; khi đóng, Lên/Xuống đổi ngay; Alt+Xuống, F4, Enter, Space mở danh sách; `current-index: -1` hiện `placeholder`; `label` là tên đọc |
| `SearchBox` | Ô tìm có kính lúp và nút xoá; Esc xoá chữ; `edited` chạy mỗi phím để lọc ngay |
| `NumberBox` | Ô số có nút tăng giảm. Lên/Xuống theo `step`, Page Up/Down gấp 10. Chữ sai thì trả giá trị cũ, ngoài khoảng thì kẹp lại. `unit`, `decimals`. Nối hai chiều: `value <=> root.x` |
| `TooltipBubble` | Hình dạng gợi ý theo kit, đặt trong phần tử `Tooltip` có sẵn của Slint |
| `Expander` | Thẻ có tiêu đề mở hoặc gập phần nội dung con |
| `SelectorBar` | Hàng tab trên cùng trang (bố cục 4); Trái/Phải đổi tab ngay, Home/End; hẹp thì cuộn ngang và giữ tab đang chọn trong khung; indicator trượt sang tab mới |
| `Breadcrumb` | Đường dẫn "Dự án › Cino UI › Cài đặt"; bấm mục trước gọi `clicked(i)`, mục cuối là trang hiện tại |
| `CommandBar`, `CommandButton`, `CommandSeparator` | Hàng lệnh trên nội dung (bố cục 5); `show-label: false` chỉ hiện icon, tên thành gợi ý; `checked` cho nút bật tắt |
| `EmptyState` | Trạng thái rỗng (quy tắc 10): icon, một câu, một nút chính |
| `Skeleton` | Khối xám khi đang tải, nhấp nháy nhẹ trừ khi hệ thống giảm chuyển động |
| `Avatar` | Ảnh tròn, hoặc chữ viết tắt (`initials`) trên màu nhấn |

## Bảng dữ liệu

`ui/table.slint`. Gallery: **Danh sách**. App tự sắp xếp dữ liệu; bảng chỉ báo cột nào được bấm.

| Tên | Công dụng |
|---|---|
| `DataTable`, `TableColumn`, `SortOrder` | Bảng chữ có hàng tiêu đề; cột rộng cố định hoặc chia phần còn lại, `end` căn phải; bấm tiêu đề gọi `sort-requested` để app sắp xếp; Lên/Xuống, Page Up/Down, Home/End chọn dòng, Enter hoặc bấm đúp gọi `row-activated`; `empty-text` khi rỗng. `selectable` thêm ô chọn cho từng dòng: bấm hoặc kéo dọc các dòng, Space, Esc; app giữ `marks` và trả lời `mark-requested(đầu, cuối, bật)`. `weights` và `weight-column` đặt một vạch mảnh dưới con số |

## Cửa sổ lớn

`ui/windows.slint`. Gallery: **Cửa sổ lớn**. Hợp với việc nào: [Bố cục](layouts.md#12-cửa-sổ-lớn-theo-việc-cần-làm).

| Tên | Làm gì |
|---|---|
| `ThreeColumns`, `ColumnPlace`, `ColumnItem` | Các nơi, các mục trong một nơi, và mục đang mở là một tấm mà dòng được chọn là tab của nó; trang là children. Lên/Xuống để di chuyển, Trái/Phải để đổi cột; hẹp hơn `fold-width` thì các nơi thành một hàng phía trên danh sách |
| `SelectionBar` | Nổi lên ở chân khung chứa khi `count` lớn hơn 0, đếm, và nói phần đã chọn cộng lại là bao nhiêu (`amount`, `amount-unit`); các nút là children |
| `PreviewStage`, `PreviewSpot`, `PreviewRow` | Bản mẫu thật là children, cài đặt nằm dưới; viền trượt tới đúng phần mà dòng dưới con trỏ sẽ đổi. Nối `at` của tất cả với nhau. Trong bản mẫu, `parent` là cả sân khấu: đo bằng `sample-width` |
| `CommandPalette`, `CommandItem` | Một dòng để gõ; dòng được chọn lún xuống cùng phím Enter. `typed` xin app `items` mới, `accepted(i)` chạy một mục, `dismissed` khi bấm Esc lúc dòng trống; chi tiết là children |
| `KeyCap` | Phím trên màn hình lún cùng phím thật (`down`) |

## Phần nhỏ

`ui/extras.slint`, `ui/glyphs.slint`. Gallery: **Phần nhỏ**. Các app đã vẽ những phần này trước.

| Tên | Làm gì |
|---|---|
| `MaterialIcon`, `Glyphs`, `Glyph` | 58 icon, vẽ theo cách chất liệu tạo ra chúng chứ không chỉ đổi màu; `heat` và `press` để control làm icon ấm lên và lún xuống |
| `IconKey` | Phím có icon: yên lặng, nổi lên dưới con trỏ, giữ nguyên khi `on`; `count` là con số ở góc, `danger` cho việc không hoàn tác được. `label` cũng là tooltip |
| `WordButton` | Một việc viết bằng một từ, cho dòng có nhiều việc; `primary`, `danger`, `flush` |
| `ValueLine` | Tên, giá trị và những việc làm được với nó viết bằng chữ: xem, copy, sửa tại chỗ. `secret` che giá trị; app tự copy khi có `copy` |
| `SecretField` | Field mật khẩu có con mắt; tự che lại sau `hides-after` |
| `TextArea` | Nhiều dòng chữ trong một rãnh; cuộn được, Ctrl+Enter gọi `accepted` |
| `HotkeyField`, `Hotkey` | Nhận tổ hợp phím bằng cách bấm chính nó; Backspace để xoá; `error` khi app thấy trùng phím; `modifiers-alone` cho hai phím bổ trợ không kèm phím khác |
| `Countdown` | Thời gian còn lại, vơi dần theo chất liệu: hạt men, vệt sáng, nếp gấp, nét bút, bóng đèn. Đặt con số bên cạnh |
| `PageTabs`, `PageTabItem` | Các nơi của một cửa sổ không có sidebar, mỗi nơi có icon và số đếm |

## Đồ trang trí Noel

`ui/festive.slint`. Gallery: **Phần nhỏ**. Cho theme len, xem [mùa](materials.md#theme-mùa-lễ).

| Tên | Làm gì |
|---|---|
| `LightString` | Bóng đèn trên dây, sáng hơn gần `pointer`; `share` thắp một phần, dùng làm tiến độ |
| `Snowfall` | Tuyết rơi một lượt rồi đứng yên; rơi thêm một lượt khi `falls` tăng |
| `FestiveProp`, `FestiveThing` | Cây thông, người tuyết, hộp quà bốn loại giấy, gậy kẹo, mũ, cắt từ nỉ; `scale` |

## Hộp thoại và thông báo

`ui/dialogs.slint`. Gallery: **Hộp thoại**. Tất cả nằm trong cửa sổ của app, không mở cửa sổ mới.

| Tên | Công dụng |
|---|---|
| `Dialog` | Hộp thoại modal trong cửa sổ; nút cuối là nút chính (đổi bằng `primary-index`), Esc chọn `cancel-index`, Tab không ra khỏi hộp thoại, đóng thì trả focus về nút đã mở (`return-focus`) |
| `ListSheet` | Bảng chỉnh sửa danh sách chuỗi |
| `Flyout` | Thông báo nổi trong cửa sổ. App tự lo việc mở và đóng từ Rust |
| `DialogFrame` | Khung ba vùng: đầu, thân, chân |
| `DialogHeader` | Tiêu đề và phụ đề hộp thoại |
| `DialogBody` | Thân hộp thoại tự cuộn, có trần chiều cao |
| `DialogFooter` | Chân hộp thoại: gợi ý giãn trái, nút nằm phải |
| `NoticeKind` | Enum mức thông báo: `info`, `success`, `warning`, `danger` |
| `NoticeStrip` | Dải thông báo theo token màu |
| `CountdownPill` | Nhãn đếm ngược; callback `expired` bắn một lần khi chạm 0 |
| `PathPicker` | Ô chọn đường dẫn kèm tooltip và danh sách gần đây |
| `ContextEntry` | Struct một dòng menu: `key`, `label`, `enabled` |
| `ContextMenu` | Menu ngữ cảnh trong cửa sổ; mũi tên lên xuống vòng quanh, Esc gọi `dismissed()`; highlight trượt tới hàng dưới con trỏ. Danh sách tuỳ chọn theo thứ tự của `entries`: `icons`, `notes` (dòng thứ hai), `danger` |
| `Toast` | Báo ngắn nổi, tự ẩn sau `duration` (mặc định 3 giây) |

## Khối bố cục

`ui/layouts.slint`. Gallery: **Bố cục**. Cách ghép ở [Bố cục](layouts.md).

| Tên | Công dụng |
|---|---|
| `SidePane` | Bảng thuộc tính bên phải (bố cục 5): nằm cạnh nội dung từ `dock-from` (1008px), hẹp hơn thì nổi lên trên có bóng; Esc hoặc nút đóng gọi `closed`; nội dung tự cuộn |
| `WizardSteps` | Tên bước, "Bước 2/4" và thanh chia đoạn dưới tiêu đề trình hướng dẫn (bố cục 6). Với việc đang chạy, `progress` là phần đã xong của bước hiện tại và `note` thay chữ "Bước 2/4" |
| `StepFlow`, `StepItem` | Các việc nối nhau, như cập nhật hay cài đặt. Mỗi bước mang một trạng thái: đã xong (dấu tick và kết quả), đang làm (ô đặc màu duy nhất), kế tiếp, đang khóa (kèm lý do), chưa tới. `current`, `progress` (0 đến 1), `note`, `fault`: lỗi đứng yên ở bước của nó, phần đã làm vẫn còn. Dưới 640px, như trên điện thoại, danh sách tự đứng dọc |
| `StepLine` | Đường nối của `StepFlow`, vẽ bằng chất liệu, để dùng riêng |
| `ActionBar` | Thanh nút dưới cùng đứng yên: ghi chú trái, nút phải (Quay lại, Huỷ, rồi nút chính) |
| `CompactShell` | Tiện ích gọn hoặc bảng khay khoảng 320x480 (bố cục 7): đầu có tên và nút cài đặt, thân cuộn, dòng trạng thái dưới |

## Chất liệu

`ui/material.slint`, `ui/material-parts.slint`. Gallery: **Chất liệu**. Cần feature `materials`, xem [Chất liệu và âm thanh](materials.md).

| Tên | Công dụng |
|---|---|
| `Material` | Global: đang dùng chất liệu nào (`kind`), màu chữ, bo góc, thời lượng và âm thanh của nó |
| `MaterialGround` | Nền cửa sổ; `see-through` cho kính thật, `foot` và `foot-stage` cho cảnh ở chân |
| `MaterialSurface`, `MaterialPart` | Một surface, app đặt kích thước: `card` (thẻ), `well` (lõm), `key` (phím), `scene` (cảnh của chất liệu; thấp hơn 100px thì chỉ còn một đường viền trang trí) hoặc `frame` (chỉ bóng quanh panel) |
| `MaterialRule` | Đường giữa hai hàng: rãnh men, cạnh sáng, nếp gấp, nét bút |
| `MaterialKey`, `KeyFace` | Phím giữ trạng thái bật, hoặc chỉ làm một việc khi `checkable: false`; chữ hoặc `icon`. `KeyFace` chỉ là phần vẽ, dùng cho phím tự làm; có `bare: true` thì lúc tắt không hiện gì |
| `SwitchFace` | Chỉ là phần vẽ của công tắc: màu chạy trong rãnh, núm trượt bên trên |
| `MaterialField` | Rãnh của field nhập chữ, sáng lên khi `active` |
| `MaterialSheet` | Tấm nổi trên cửa sổ: menu, hộp thoại, thanh nổi |
| `MaterialTick` | Chỉ phần vẽ của ô chọn; `mixed` là bật một phần |
| `MaterialBar` | Đã được bao nhiêu: màu nằm trong rãnh, `part` từ 0 đến 1. Dưới 12px thì phẳng, màu `Material.mark` trên `Material.groove` |
| `MaterialButton` | Nút, `primary` cho nút chính; `progress` tô dần ngay trong nút và hiện phần trăm |
| `MaterialSwitch` | Bật hoặc tắt ngay |
| `DropArea` | Vùng hình có [giọt kính](materials.md#giọt-kính) chạy theo con trỏ, gợn sóng khi bấm; `size` là đường kính |
| `DropLayer` | Chỗ hiện giọt kính, đặt cuối cùng trong cửa sổ không dùng `WindowShell` |
| `DropSpot`, `Drops`, `DropPlace` | Chỗ giọt kính nổi lên trong control tự làm; global nối bằng `bind_drops!` |
| `KeyPicker`, `KeyChoice` | Hai hoặc ba phím, một phím đang nhấn; phím mũi tên, Home/End; `legend-size` khoảng 14px khi trên phím là cả từ |
| `KeyCaps` | Phím tắt vẽ thành các phím, chỉ để xem |
| `ModeCard` | Đầu cửa sổ nhỏ: chế độ bằng chữ lớn và `KeyPicker`; `note` nói điều đang cản trở, `scene: false` bỏ đường viền trang trí |
| `MaterialRow`, `MaterialOption` | Hàng có icon, tên và giá trị; `glyph` nhận icon của `Glyphs`, ấm lên theo con trỏ; `expandable` mở các lựa chọn ngay tại chỗ, Esc đóng lại |
| `TrayPanel` | Bảng nhỏ cạnh icon khay: trạng thái, các chế độ và hàng đặt bên trong; Esc gọi `dismissed` |
| `UpdateButton` | Một nút cập nhật ngay: `version`, `state`, `progress`. Giữ nguyên bề rộng từ lúc bấm tới lúc xong; `update` tải và cài, `reopen` mở lại app. Chỉ hiện khi có bản mới |
| `UpdateBlock`, `UpdateState` | Có bản mới: bản nào, nặng bao nhiêu, có gì mới, tiến trình trong nút, mở lại, hoặc vì sao lỗi. `failed-title` và `can-retry: false` dùng khi lỗi không phải do tải về |
| `MaterialPicker`, `MaterialChoice` | Chọn chất liệu bằng cách nhìn logo của app trong từng loại. Nhiều lựa chọn thì đặt `columns` để xuống hàng |
| `SetupLayout`, `SetupState`, `SetupStage` | Bộ cài một màn hình (760x500): cài, cập nhật, lỗi, gỡ, với cảnh lớn lên theo tiến trình. Nối bằng `bind_setup!`, xem [Bộ cài](setup.md) |

## Số liệu và trạng thái

`ui/live.slint`. Gallery: **Chuyển động**.

| Tên | Công dụng |
|---|---|
| `StateCard` | Đầu cửa sổ nhỏ: trạng thái bằng chữ lớn, trượt khi đổi, một dòng chi tiết và một điều khiển đặt bên trong |
| `RollingNumber` | Số nguyên tới 7 chữ số; chỉ chữ số thay đổi mới lăn. `unit` nhạt hơn số |
| `SplitBar`, `SplitPart` | Một thanh chia thành các phần, mỗi phần có tên và giá trị; `total` là cả thanh |
| `TickMeter` | Gauge dạng tick, tick sáng cuối cao hơn, kèm con số |

## Biểu đồ

`ui/chart.slint`. Gallery: **Biểu đồ**. Nối bằng `bind_charts!`, xem [Biểu đồ](charts.md).

| Tên | Dùng để làm gì |
|---|---|
| `BandChart`, `Band` | Các dải chồng lên nhau theo thời gian; `current` là dải đang được trỏ vào, dùng chung với một danh sách, `clicked(i)` khi bấm |
| `StatRows`, `StatRow`, `StatDetail`, `StatStyle` | Vài con số cạnh nhau và mỗi số gồm những gì, bằng miếng chất liệu thật. `kind` chọn rãnh, bàn tính hoặc hai phía; hàng có `details` thì bấm để mở, `selected(i)`. Ở `ui/stats.slint`, không cần nối bên Rust |
| `TileMap`, `Tile` | Các ô to theo giá trị, để chọn thứ muốn lấy hoặc bỏ; `toggled(i)` |
| `WeekPainter` | Bảy ngày, mỗi ngày 24 giờ, kéo chuột để tô; `hours` giữ một brush cho mỗi ô, `now` đánh dấu giờ hiện tại |
| `Charts` | Global: ba sắc độ của material (`strong`, `middle`, `pale`) và `tone(i, n)` cho ô màu cạnh một hàng |
| `ChartFrame` | Thứ biểu đồ đưa cho phần vẽ; app chỉ cần export |

## Điện thoại và máy tính bảng

`ui/mobile.slint`, `ui/mobile-parts.slint`, `ui/mobile-pages.slint`. Gallery: **Di động**. App chạy được: [`examples/mobile`](../examples/mobile/README.md). Đặt `Theme.touch: true` để mọi nút đủ lớn cho ngón tay.

| Tên | Công dụng |
|---|---|
| `MobileShell`, `MobileBreakpoints` | Khung app điện thoại và máy tính bảng: thanh tab dưới 600px, rail từ 600px, rail mở từ 840px; nhận vùng an toàn, vuốt chuyển tab; `content-top`, `content-bottom` cho trang |
| `NavBar`, `NavDestination` | Thanh tab dưới đáy, 3-5 mục: dính đáy hoặc viên nang nổi (`floating`) thu nhỏ khi cuộn (`minimized`), nút tìm riêng (`show-search`), chấm hoặc số trên icon (`badge`), phím mũi tên |
| `NavRail` | Rail bên cạnh: thu gọn 96px hoặc mở 220px (nút menu), `Fab` tùy chọn |
| `TopAppBar` | Thanh tiêu đề 64px: nút quay lại, tiêu đề, nút thao tác; tiêu đề lớn gập lại theo `collapse` |
| `MobilePage` | Trang cuộn dưới `TopAppBar` có tiêu đề lớn; báo `scrolled-down` khi cuộn xuống; kéo xuống để làm mới (`refreshable`), nút trên thanh tiêu đề (`actions`) |
| `FloatingToolbar`, `ToolbarButton` | Thanh công cụ nổi dạng viên nang (thường hoặc `vibrant`), nút icon tròn 48px |
| `Fab` | Nút hành động nổi 56px; có `text` thì là nút mở rộng |
| `BottomSheet` | Tấm trượt từ dưới lên có thanh kéo: kéo xuống, chạm nền mờ hoặc Esc để đóng |
| `BackScope` | Nút Back của Android (và Esc): lớp đang mở đóng trước, rồi tới `back` của app, hết thì thoát app |
| `SubPage`, `ListDetail` | Trang con trượt vào từ phải (nút quay lại, vuốt phải, Back); danh sách + chi tiết: một trang trên điện thoại, hai khung từ 600px |
| `SearchView` | Tìm kiếm toàn màn hình: lịch sử, chip lọc, kết quả |
| `Onboarding`, `AuthPage`, `OtpField` | Giới thiệu lần đầu có chấm trang; trang đăng nhập; ô mã một lần 4-6 số, dán được cả mã |
| `NowBar` | Thanh nhỏ trên thanh tab cho việc đang chạy (tải, phát), có tiến độ và một nút |
| `CardGrid` | Lưới thẻ hoặc ảnh 2-4 cột theo bề rộng, nhấn giữ để chọn |
| `SwipeRow`, `Snackbar` | Dòng vuốt hai bên, nhấn giữ, chọn nhiều; thông báo ngắn có nút Hoàn tác |
| `FilterChips`, `ActionSheet` | Hàng chip lọc; bảng lệnh trượt từ dưới lên |
| `DatePicker`, `TimePicker`, `Calendar` | Lịch tháng (tuần từ thứ Hai, phím mũi tên, `minimum`/`maximum`); giờ phút 24 giờ |
| `Haptics` | Rung nhẹ khi vuốt, nhấn giữ; nối với `cino_ui::haptics::play` (feature `android`) |
| `PageAction`, `SwipeAction`, `FilterChip`, `SheetEntry`, `CalendarDate`, `OnboardingPage`, `GridCard` | Kiểu dữ liệu truyền vào `MobilePage`, `SwipeRow`, `FilterChips`, `ActionSheet`, các ô chọn ngày, `Onboarding` và `CardGrid` |

## Giao diện, logo và bề mặt

`ui/appearance.slint`, `ui/logo.slint`, `ui/glass.slint`, `ui/smooth.slint`. Gallery: **Giao diện**, **Biểu tượng**.

| Tên | Công dụng |
|---|---|
| `AccentPicker` | Hàng ô chọn màu nhấn; có ô "Tự động" khi biết màu nhấn của hệ thống |
| `AppearanceGroup` | Nhóm Giao diện: độ trong của kính (khi kính đang nhìn xuyên ra desktop), nền mờ (`show-frosted`), chế độ màu, màu nhấn, ngôn ngữ (mỗi mục có "Tự động" khi app cho kit biết giá trị của hệ thống, `bootstrap!` tự làm trên Windows) |
| `AccentLogo` | Logo theo màu nhấn, ô nền tự đổi theo chủ đề; `follow-theme: false` giữ ô than cố định |
| `IconTile` | Ô vuông màu với icon trắng hoặc một, hai chữ cái: `icon`, `letters`, `tone`, `size`. Chọn `tone` đậm để chữ trắng đọc được |
| `ClassicKey`, `ClassicKnob`, `ClassicSwitch`, `ClassicArrows` | Các mảnh của Classic, dùng khi app tự viết control. Xem [Classic](theming.md#classic) |
| `GlassSurface` | Nền thẻ dùng chung: làm bằng chất liệu đang dùng, hoặc thẻ đặc ở Cinder. `GroupBox`, `StatTile` và `SummaryCard` dựng trên nó |
| `SmoothRect` | Hình tròn, viên thuốc hoặc chữ nhật bo góc có mép mịn trên mọi renderer. Có `fill`, `stroke`, `radius`, bóng (`shadow-*`) và viền chuyển màu (`rim-stops`). Đừng đặt vào từng dòng của danh sách dài, vì mỗi cái tạo nhiều phần tử con |
| `AppearanceEvents` | Global nối `AppearanceGroup` với Rust: lựa chọn "Tự động", giá trị của hệ thống, và báo khi có thay đổi. `bootstrap!` dùng nó. Xem [Bắt đầu](getting-started.md) |

## Biểu tượng

`ui/icons.slint`, `ui/fluent.slint`. Gallery: **Biểu tượng**. Cách chọn bộ icon ở [Giao diện](theming.md#biểu-tượng).

| Tên | Công dụng |
|---|---|
| `Icon` | Vẽ một biểu tượng: `icon`, `color`, cỡ theo `width` và `height` |
| `Fluent` | Icon một màu cho điều hướng, nút và control, mỗi icon có bản thường và bản đặc (`-filled`) |
| `Cino` | Icon nhiều màu cho ô danh mục, loại tệp, và logo trình duyệt |
| `IconData`, `IconPart`, `IconPalette` | Dữ liệu và bảng màu để app tự vẽ icon của mình |

## Khung cửa sổ

`ui/chrome.slint`. Dùng cho cửa sổ không viền, xem [Cửa sổ Windows](windows.md).

| Tên | Công dụng |
|---|---|
| `WindowFrame` | Struct trạng thái native dùng chung cho một cửa sổ (`active`, `maximized`, `hover-hit`, `pressed-hit`, `smooth`, kích thước tiêu đề/nút) |
| `CaptionButton` | Nút thu nhỏ, phóng to hoặc đóng cửa sổ |
| `TitleBar` | Thanh tiêu đề kéo được qua `WindowMoveArea`; `title-parent` hiện tiêu đề trang con dạng "Chung › Giấy phép"; `icon` đặt icon app 16px trước tiêu đề canh trái (kiểu Windows 11) |
| `AppLayout` | Bố cục cửa sổ: dải caption full-width trên cùng, nội dung bên dưới; `sidebar-width` tô màu thanh bên lên tới mép trên (chỉ là màu, dải vẫn kéo được); `title-alignment`, `title-inset`, `icon` chuyển cho `TitleBar` |
| `WindowShell` | Thân cửa sổ bo cung 8px, có viền |
| `ResizeEdge` | Một cạnh đổi cỡ cửa sổ không viền |
| `ResizeFrame` | Đủ 8 cạnh đổi cỡ quanh cửa sổ |

## Nền tảng

`ui/theme.slint`, `ui/lang.slint`, `ui/motion.slint`, `ui/focus.slint`. Đây là các global mọi component dùng chung.

| Tên | Công dụng |
|---|---|
| `Theme` | Mọi màu, cỡ chữ, khoảng cách, và các đầu vào để đổi chúng. Xem [Giao diện](theming.md) |
| `Lang` | `Lang.t(vi, en)` trả chuỗi theo ngôn ngữ đang chọn; `Lang.english` đổi ngôn ngữ |
| `Motion` | Thời lượng chuyển động: `fast` 90ms, `base` 160ms, `enter` 200ms, `slow` 260ms, và độ trượt `rise` 8px. `reduced: true` đưa tất cả về 0; `bootstrap!` bật nó khi Windows tắt "Animation effects" |
| `InputModality` | Theo dõi thao tác bàn phím hay chuột; Tab bật vòng focus |
| `FocusRing` | Vòng focus chỉ hiện khi điều hướng bằng bàn phím; `returns-focus` + `note()` + `restore` cho control tự viết muốn nhận lại focus khi hộp thoại đóng (`FocusReturn`) |
| `Curves` | Đường cong chuyển động: `decelerate` khi hiện, `standard` khi di chuyển, `accelerate` khi ẩn. Chỉ `import`, đừng `export` lại |
| `ContrastColors` | Tám màu hệ thống mà `Theme.contrast-colors` dùng khi bật tương phản cao |
| `FocusReturn` | Trả focus về nơi vừa mở hộp thoại hoặc bảng khi nó đóng. Các lớp phủ của kit đã dùng sẵn; đặt `last` về 0 trước khi mở nếu không muốn trả focus |
