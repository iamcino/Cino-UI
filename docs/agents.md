# Thiết kế bằng Cino UI: hướng dẫn cho Agent

**Tiếng Việt** · [English](agents.en.md)

Dành cho AI Agent, hoặc người, làm giao diện bằng kit này. Nửa đầu là cách nghĩ. Nửa sau nói từng trường hợp thì làm gì. Muốn sửa chính bộ kit thì đọc [AGENTS.md](../AGENTS.md).

Mục tiêu của mọi màn hình: dễ hiểu, tường minh, gây ấn tượng, và nhẹ.

## Phần 1. Cách nghĩ

### Bắt đầu từ người dùng, không phải từ component

Trước khi mở danh sách component, trả lời bốn câu sau, mỗi câu một dòng. Viết ra, vì chúng quyết định mọi việc về sau.

1. Ai mở màn hình này, và chuyện gì vừa xảy ra với họ?
2. Họ cần thấy gì đầu tiên?
3. Họ làm gì ở đây, và bao lâu một lần: một lần, hằng ngày, hay trăm lần mỗi ngày?
4. Họ sợ điều gì? Mất file, trả tiền hai lần, lộ mật khẩu.

Chưa trả lời được thì đọc app: README, câu chữ, các báo lỗi. Chỉ hỏi người giao việc những điều app không nói được.

### Tìm vật đại diện

App nào cũng nói về một thứ có thật: con đường cho dữ liệu, phong cảnh của tốc độ, khu phố nơi mật khẩu ở. Tìm theo thứ tự này.

1. App di chuyển, canh giữ hay tạo ra thứ gì?
2. Vật nào ngoài đời làm đúng việc đó?
3. Trạng thái có hiện được trên vật đó không? Bật và tắt, đang chạy và xong, an toàn và gặp nguy.

Một vật, một ý. Hình không nói được trạng thái thì chỉ là trang trí: bỏ đi. Ý phải có chú thích mới hiểu thì tìm ý khác.

### Ý tưởng hay thói quen

Ý đến đầu tiên thường là thói quen: sidebar, bốn ô số, hình tròn sau tiêu đề, gradient. Hãy thử nó.

| Tự hỏi | Nếu câu trả lời là có |
|---|---|
| Đổi tên xong thì màn hình này dùng được cho app khác không? | Đó là template. Quay lại tìm vật đại diện |
| Chiêu này đã có ở màn hình khác trong cùng bộ chưa? | Cho màn hình này một ý riêng |
| Nó đến từ đúng một mẫu vừa xem không? | Lấy nguyên tắc, bỏ cách sắp xếp |
| Nó có mặt chỉ vì chỗ đó trống không? | Bỏ. Khoảng trống quanh thứ chính là đã làm xong việc |

### Chọn chất liệu theo cách nó phản ứng

Theme không phải là một bộ màu. Mỗi chất liệu có bề mặt, cạnh, bóng, cách nhận một cú chạm và âm thanh riêng. Đổi chất liệu là đổi hết những thứ đó, icon và logo cũng vẽ lại.

| Chất liệu | Bản chất | Khi chạm | Hợp với |
|---|---|---|---|
| Sứ | cứng, tráng men, màu cobalt dưới men | lún ngắn, không nảy | công cụ dùng hằng ngày, điềm tĩnh |
| Kính | trong, sáng ở cạnh | sáng lên từ ngón tay | cửa sổ nằm trên việc khác |
| Giấy | nhám, gấp nếp, in màu son | bóng khép lại, màu hiện ngay | đọc và viết |
| Mực | ướt, vẽ bằng bút lông | loang từ ngón tay | yên tĩnh, ít thành phần |
| Cinder | than ủ dưới tro | ấm đều theo tay rồi nguội dần | tốc độ, sức mạnh, việc chạy lâu |
| Noel, Tết | len; sơn mài | từ mũi len này sang mũi khác; mài lộ từng lớp | chỉ đúng mùa |

Người dùng app có quyền quyết định cuối cùng: đưa ra các chất liệu, đừng khoá vào một cái.

### Kể chuyện, nhưng đừng bắt ai chờ

Việc nào cần thời gian thì có mở đầu, diễn biến và kết thúc. Đi theo việc thật, đúng thứ tự thật, kết bằng một khoảnh khắc rõ ràng và nói bước tiếp theo. Một cái bảng mở mười lần mỗi ngày thì không cần cốt truyện; ở đó câu chuyện chỉ là nó có đáp lại.

### Câu chữ là một phần của thiết kế

- Nói nó giúp gì cho người dùng, không nói nó được làm ra thế nào. Thấy đã ngắn rồi thì cắt thêm một lần nữa.
- Nút nói điều sẽ xảy ra. Báo lỗi nói chuyện gì đã xảy ra, cái gì vẫn an toàn, và cần làm gì.
- Không giải thích điều ai cũng biết, không viết lại điều hình đã nói.
- Mọi câu đều có tiếng Việt và tiếng Anh, viết riêng từng bản chứ không dịch từng chữ: `Lang.t("Đã lưu", "Saved")`.

### Đọc lời góp ý để tìm nguyên nhân

Người ta nói điều họ cảm thấy, không nói chỗ sai. Tìm nguyên nhân trước khi sửa.

| Họ nói | Xem trước | Đừng vội |
|---|---|---|
| "Làm đẹp hơn" | ý tưởng, tỉ lệ, thứ còn thiếu | thêm bóng và gradient |
| "Nhìn generic" | vật riêng của app có trên màn hình chưa | đổi màu nhấn |
| "Rối mắt" | bao nhiêu thứ cùng đòi đứng đầu; thứ gì cứ chuyển động | thu nhỏ chữ |
| "Trống quá" | thứ chính có quá nhỏ không | lấp cho đầy |
| "Giống cái kia" | ý tưởng đứng sau cả hai | màu và bo góc |
| "Theme nhạt nhẽo" | thiếu đồ vật thật nào của theme đó | tăng độ đậm màu |
| "Dùng thấy không đã" | thời gian từ lúc chạm đến lúc đáp, và nơi phản ứng bắt đầu | animation dài hơn |

Sửa nguyên nhân ở mọi chỗ nó xuất hiện, không chỉ ở chỗ được chỉ ra. Giữ lại phần đã được duyệt. Hướng đã bị loại thì không quay lại dưới tên khác.

### Nhìn, và khó tính

Code biên dịch được chưa phải là thiết kế dùng được. Dựng hình, mở ra và nhìn: sáng và tối, từng chất liệu có trong app, cửa sổ nhỏ nhất, chữ 150%, cả hai ngôn ngữ, và các khung ở giữa chuyển động. Sau đó nói ra điều đầu tiên người khó tính nhất sẽ chê, rồi sửa điều đó. Nói rõ phần nào mới chỉ là hình dựng, phần nào đã chạy trên máy thật.

## Phần 2. Từng trường hợp thì làm gì

### Trước mọi trường hợp

1. Xem phiên bản `cino-ui` trong `Cargo.toml` của app. Đọc tài liệu của đúng bản đó, không phải của `main`.
2. Dùng phần có sẵn trong [Component](components.md) trước khi tự vẽ. Tên, property và callback đều ở đó; đừng đoán.
3. Màu lấy từ `Material` và `Theme`, thời lượng từ `Motion`, icon từ `Glyphs` hoặc `Fluent`. Màu ghi thẳng vào code sẽ hỏng ở bản sáng, bản tối hoặc chế độ tương phản.

### App mới

1. Làm Phần 1 và ghi câu trả lời vào ghi chú thiết kế của app.
2. Chép [`examples/starter`](../examples/starter), rồi theo trang [Bắt đầu](getting-started.md).
3. Chọn hình dạng cửa sổ chính theo việc cần làm. Đây là menu: không cái nào bắt buộc, và bạn có thể tự vẽ.

| Việc cần làm | Bắt đầu từ |
|---|---|
| Chỉnh một lần rồi quên | cửa sổ nhỏ: `ModeCard` hoặc `StateCard`, `MaterialRow`, `TrayPanel` |
| Một thứ giữa nhiều thứ, có nhiều nơi | `ThreeColumns` |
| Nhiều thứ, xử lý vài cái một lúc | `DataTable` với `selectable`, cùng `SelectionBar` |
| Theo dõi thứ đang chạy | `BandChart`, danh sách ở dưới |
| So sánh vài con số, xem mỗi số gồm những gì | `StatRows` |
| Đã biết lệnh cần gõ | `CommandPalette` |
| Cài đặt làm đổi giao diện | `PreviewStage` với `PreviewRow` |
| Ít nơi, không cần sidebar | `PageTabs` |

4. Đặt vật riêng của app ở trên cùng, vẽ cho đúng app này. Các phần bên dưới thì dùng chung.
5. Có sáng, tối và Tự động, có các chất liệu và hai ngôn ngữ ngay từ bản đầu tiên.

```slint
import { MaterialGround, ThreeColumns, ValueLine, Glyphs, Lang } from "@cino-ui";

MaterialGround {
    columns := ThreeColumns {
        x: 20px;
        y: 60px;
        width: parent.width - 40px;
        height: parent.height - 80px;
        places: [{ label: Lang.t("Cá nhân", "Personal"), count: "64", icon: Glyphs.person }];
        items: [{ title: "GitHub", detail: "cino" }];
        VerticalLayout {
            padding: 28px;
            alignment: start;
            ValueLine { label: Lang.t("Tên đăng nhập", "Username"); value: columns.items[columns.current].detail; }
        }
    }
}
```

### Thêm màn hình vào app đã có

1. Mở app, nhìn các màn hình bên cạnh. Dùng cùng mép, cùng chiều cao dòng, cùng cách gọi tên và cùng chỗ đặt nút chính.
2. Hỏi trước xem có cần hẳn một màn hình không. Một dòng mở ra tại chỗ, một side pane hay một câu chữ thường là đủ.
3. Tối đa một nút đặc. Việc không hoàn tác được thì hỏi lại ngay tại chỗ.
4. Vẽ cả lúc trống, lúc lỗi, lúc chậm và lúc tên rất dài. Đó mới là phần lớn công việc.

### Làm lại giao diện cũ

1. Liệt kê những việc người dùng đang làm ở đó và những gì đang tốt. Không được làm mất mục nào trong danh sách.
2. Nói lỗi gốc trong một câu. Nếu chỉ là chưa trau chuốt thì trau chuốt rồi dừng.
3. Đưa hai hoặc ba hướng khác nhau thật sự, kèm hướng bạn chọn. Hình trước, code sau khi được đồng ý.
4. Lên phiên bản kit ở một bước riêng: chạy `python tools/upgrade_check.py path/to/app` và đọc [Nâng phiên bản](UPGRADING.md).
5. So trước và sau ở cùng kích thước.

### Giao diện theo từng theme

1. Nối `bind_materials!`, xem [Chất liệu và âm thanh](materials.md). Các control sau đó tự theo chất liệu.
2. Phần bạn tự vẽ cũng phải theo. Dùng `MaterialSurface`, `KeyFace`, `MaterialIcon`; chỉ rẽ nhánh theo `Material.kind` khi chính hình dạng khác nhau.
3. Phản ứng bắt đầu từ điểm được chạm, chỉ thứ được chạm mới đáp, còn khi dùng bàn phím thì bắt đầu từ giữa.
4. Đặt mọi theme cạnh nhau và che chữ đi. Hai theme đổi chỗ được cho nhau nghĩa là thiếu một theme.

### Theme theo mùa

1. Mùa là thêm một lựa chọn bên cạnh các chất liệu, không bao giờ ép. Hết mùa thì lựa chọn của người dùng quay lại. Ngày lấy từ `cino_ui::season::on`.
2. Mùa cần đồ vật của nó, không chỉ màu: `FestiveProp`, `LightString`, `Snowfall` cho Noel. Cho mỗi món một ý nghĩa nếu được: mỗi file xong là một hộp quà, dây đèn là tiến độ.
3. Đồ vật tránh xa chữ và biết đứng yên. Tuyết chỉ rơi một lượt.

### Bộ cài hoặc cập nhật

Dùng `SetupLayout`, xem [Bộ cài](setup.md). Một màn hình, lựa chọn tốt đã đặt sẵn, cảnh làm từ chất liệu đang chọn và chạy theo tiến độ thật. Khi thất bại, nói cái gì đang giữ file và rằng chưa có gì bị thay đổi.

### Trang web hoặc web app

1. Đọc [hướng dẫn web](../web/README.md). Lấy `tokens.css`, `base.css` và lớp hợp việc: `components.css` cho trang, `app.css` cho màn hình app, `mobile.css` cho điện thoại.
2. Bắt đầu từ file gần nhất trong `web/examples/` rồi đổi chữ.
3. Web app chọn được đủ bảy chất liệu, xem [Chất liệu trên web](web-materials.md). Web không có âm thanh. Trang phải dùng được trước khi script tải xong.

### Landing page

1. Một app, một trang, một tông màu. Cửa sổ thật là hero; cho người xem thử với dữ liệu giả và nói rõ đó là dữ liệu giả.
2. Nói app làm được gì và không làm gì. Chỉ đưa con số đã đo.
3. Chỉ lấy những khối của `landing.css` có thứ để cho xem.

### Email

Theo [skill email](../tools/skills/cino-ui-email/SKILL.md): chọn template, điền field, để `tools/web_email.py` kiểm tra. Không viết HTML bằng tay, không bịa giá, ngày hay đánh giá.

### Bài thuyết trình

1. Viết các tiêu đề trước, mỗi tiêu đề là một câu có ý. Đọc liền nhau phải thành một câu chuyện; chưa thành thì chưa dựng.
2. Viết bài vào một tệp JSON, để [`tools/deck.py`](slides.md) dựng ra PowerPoint và web. Báo chữ dài quá thì bớt chữ, không đi tìm cách thu nhỏ.
3. Số liệu lấy từ nguồn thật, ghi nguồn trong `notes`. Không có số thì không vẽ biểu đồ.
4. Mở từng slide ra xem trước khi gửi, và nói rõ đã xem bằng chương trình nào.

### Điện thoại hoặc máy tính bảng

Không phải bản desktop thu nhỏ: mỗi màn hình một việc, nút chính trong tầm ngón cái, chi tiết là một sheet. Các phần: `MobileShell`, `NavBar`, `BottomSheet`, xem [bố cục 9](layouts.md#9-điện-thoại-và-máy-tính-bảng).

### Thứ kit chưa có

Vẽ trong app. Giữ nguyên tắc của chất liệu và chuyển động, có tên cho trình đọc màn hình và dùng được bằng bàn phím. Khi app thứ hai cũng dùng được thì đưa về kit: [CONTRIBUTING.md](../CONTRIBUTING.md).

## Trước khi giao

- [ ] Cái nhìn đầu tiên rơi vào thứ quan trọng nhất, và trạng thái được nói bằng chữ.
- [ ] Không có chữ, icon hay bóng nào bị cắt, lệch tâm hay chồng lên nhau.
- [ ] Sáng và tối, mọi chất liệu có trong app, hai ngôn ngữ, cửa sổ nhỏ nhất, chữ 150%.
- [ ] Phím Tab đi được đến mọi thứ, nhìn thấy focus, Esc đóng được, trình đọc màn hình đọc được tên từng control.
- [ ] Chữ đạt 4,5:1 trên hình đã dựng. Trạng thái không bao giờ chỉ dựa vào màu.
- [ ] Lúc nghỉ không có gì chuyển động. Khi giảm chuyển động thì hiện thẳng trạng thái cuối.
- [ ] Đã dựng và xem cả lúc trống, lúc lỗi, lúc chậm và nội dung rất dài.
- [ ] Không bịa: không có con số, đánh giá hay lời hứa tự nghĩ ra.
- [ ] Nói rõ phần nào mới dựng hình, phần nào đã chạy, phần nào chưa thử.

## Đọc tiếp

Dùng Claude Code thì cài cả bộ skill bên dưới vào dự án của mình bằng một lệnh:

```
/plugin install cino-ui --marketplace iamcino/Cino-UI
```

| Để | Đọc |
|---|---|
| Biết quy tắc nghề cho mọi màn hình | [cino-ui-design](../tools/skills/cino-ui-design/SKILL.md) |
| Chọn hình dạng theo việc | [cino-ui-layout](../tools/skills/cino-ui-layout/SKILL.md) |
| Hiểu từng chất liệu và cách phản ứng | [cino-ui-material](../tools/skills/cino-ui-material/SKILL.md) |
| Làm chuyển động và âm thanh | [cino-ui-motion](../tools/skills/cino-ui-motion/SKILL.md), [cino-ui-sound](../tools/skills/cino-ui-sound/SKILL.md) |
| Vẽ logo, icon app, icon khay | [cino-ui-logo](../tools/skills/cino-ui-logo/SKILL.md) |
