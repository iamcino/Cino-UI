# Hệ thống tạo theme

**Tiếng Việt** · [English](design-system.en.md)

Đưa vào một vật liệu thật, lấy ra một theme hoàn chỉnh. Hệ thống không kèm theme nào: Sứ, Kính, Giấy, Mực và các theme khác là thành phẩm của nó, nằm trong `themes/`.

Owner cho biết mình muốn gì và quyết định. Hệ thống gợi ý, tra cứu, dựng và kiểm tra.

## Ba lớp

| Lớp | Trả lời câu hỏi | Ở đâu |
|---|---|---|
| Hành | Vật này cư xử giống thứ gì: nặng, nóng, chảy, mọc hay sắc? | `system/elements.json`, `system/relations.json` |
| Vật liệu | Ngoài đời nó làm gì với ánh sáng, lực, nhiệt, âm thanh? | `themes/materials/` |
| Theme | Nó kể chuyện gì, bằng đồ vật nào, và điều gì bị cấm? | `themes/<tên>/` |

Khi các lớp mâu thuẫn, vật lý thắng hành. Tốc độ, độ nhẹ và sự dễ dùng thắng tất cả.

## Năm hành

| Hành | Tính chất | Chuyển động |
|---|---|---|
| Thổ | nặng, cứng, đứng yên | dừng ngắn, không nảy |
| Hỏa | nóng, tự phát sáng | nóng nhanh, nguội chậm |
| Thủy | chảy, trong | lan từ chỗ chạm, nhanh rồi chậm dần |
| Mộc | nhẹ, có thớ, uốn được | lún rồi trở lại |
| Kim | sáng, cạnh sắc, soi gương | đáp ngay rồi ngân |

Mỗi theme có một hành đứng đầu, ghi trước, và có thể mượn thêm nhiều hành khác. Mỗi hành phải góp một nét thấy được: một mốc thời gian, âm thanh, hoặc một dòng trong `lends`. Chọn theo cách vật liệu **cư xử** chứ không theo thứ làm ra nó. Kính giống Thủy và Kim. Than giống Thổ và Hỏa. Hành cho sẵn thời gian và đường cong chuyển động. Theme đi khác thì phải ghi lý do.

Hành chỉ là điểm bắt đầu. Mỗi theme còn phải có một phản ứng riêng mà không theme nào khác có.

## Khi hai thứ gặp nhau

Ngũ hành ở đây là ngôn ngữ hình ảnh để thiết kế, không phải khoa học và không dùng để xem tuổi. Luật nằm trong `system/relations.json`. Hỏi nhanh bằng lệnh:

```bash
python tools/theme.py meet water fire
```

Đi qua ba cấp, cấp sau được sửa kết quả của cấp trước:

1. **Hành.** Mỗi hành sinh hành kế tiếp và khắc hành sau đó nữa: Mộc, Hỏa, Thổ, Kim, Thủy. Bên sinh thì hao, bên khắc cũng tốn lực.
2. **Hình tượng.** Hai vật cụ thể này gặp nhau thì chuyện gì xảy ra? Thép mũi kiếm đẽo cây thành đồ dùng, vàng đáy biển chỉ làm cây tàn, dù cả hai đều là Kim. Tên gọi lấy từ nạp âm. Theme ghi hình tượng của mình vào `image`. Vật liệu đặc thù như Len không ép vào hình tượng nào: ghi `null` kèm lý do, và viết luật riêng của nó trong `themes/materials/`, như Len gặp nước, lửa và nước nóng.
3. **Lượng.** Nhiều quá thì vai đảo ngược: nước nuôi cây, nhưng nước lớn thì cây trôi. Hiệu ứng nào cũng có mức trần.

### Vòng ba chất

Đơn vị nhỏ nhất là ba, không phải hai. Nước nuôi mầm, đất giữ nước, rễ giữ đất. Một việc trên màn hình cũng có ba phần: thứ nuôi nó, kết quả, và cái phanh.

Khắc là phanh, không phải xóa. Nút Dừng giữ lại phần đã làm được.

### Năm trạng thái

Mỗi lúc chỉ một thứ đứng đầu. Bốn thứ còn lại tự có chỗ:

| Trạng thái | Nghĩa | Trên màn hình |
|---|---|---|
| Vượng | đang nắm việc | việc cần làm lúc này, nút đặc duy nhất |
| Tướng | sắp tới lượt | bước kế tiếp, sẵn sàng |
| Hưu | vừa xong, nghỉ | bước đã xong, có dấu tích |
| Tù | bị giữ lại | tạm khóa, có ổ khóa và lý do |
| Tử | lặng xuống | chưa dùng được, mờ đi |

### Cầu nối

Hai chất khắc nhau vẫn đứng cạnh nhau được nếu có chất thứ ba ở giữa: nước nuôi cây, cây nuôi lửa. Hai trạng thái trái nhau cũng cần một bước ở giữa, ví dụ Đang chạy, Đang dừng, Đã dừng.

### Âm dương

Bản sáng và bản tối là hai mặt của cùng một vật, ban ngày và ban đêm. Đổi nguồn sáng, không đảo màu. Không mặt nào mất hẳn: nền tối không đen tuyệt đối, nền sáng vẫn có bóng.

Nguồn: [Wuxing](https://iep.utm.edu/wuxing/) và [Yinyang](https://iep.utm.edu/yinyang/) trên Internet Encyclopedia of Philosophy. Các hình tượng theo sách dân gian, và các sách không luôn thống nhất. Phần áp dụng cho màn hình là của Cino UI.

## Tám bước

```bash
python tools/theme.py new cinder
python tools/theme.py next cinder
```

Lệnh `next` xem các file rồi nói bước đang dở. Bước 1 và 4 là của owner.

1. **Hỏi owner.** Vật liệu nào, vì sao thích nó, câu chuyện, ai dùng, điều gì không bao giờ muốn thấy. Mỗi câu hỏi kèm một gợi ý. Câu bỏ trống thì điền giúp và ghi tên nó vào `guessed`.
2. **Tìm sự thật.** Viết `themes/materials/<vật liệu>.md`: mỗi sự thật có nguồn và câu "On screen:" nói nó đổi điều gì trên màn hình. Ghi rõ chỗ nào cố ý làm khác thật.
3. **Viết theory.** `themes/<tên>/theory.md`: câu chuyện, đồ vật, phản ứng, màu, điều cấm.
4. **Làm mẫu và duyệt.** Vẽ bản sáng, bản tối và lúc chạm. Owner chưa đồng ý thì chưa đụng tới kit. Khi đồng ý, ghi lại vào `approved`.
5. **Điền số.** Màu, bo góc, thời gian vào `theme.json`. Đây là nguồn duy nhất, `theme.py sync` viết ra `ui/theme-data.slint`.
6. **Dựng đủ bộ.** Phần vẽ, âm thanh, biểu đồ, bộ cài, web. Phần web: viết phản ứng vào `themes/<tên>/web.css` rồi chạy `tools/web_materials.py draw`.
7. **Qua cổng, xem trên máy thật.** Rồi đổi `state` thành `done`.
8. **Giữ bài học.** Mỗi lời chê của owner thành một dòng trong "Lessons" hoặc "Never". Bài học đúng cho mọi theme thì đưa vào `tools/skills`.

## Cổng kiểm tra

`theme.py check` chạy trong CI và báo lỗi khi:

- chữ không đủ 4,5:1 ở bản sáng hoặc bản tối
- thời gian bắt người dùng phải chờ, hoặc đi khác hành mà không nói lý do
- hai theme có cùng một phản ứng riêng, hoặc theme không có phản ứng riêng nào
- một hành được nêu tên mà không góp gì, hoặc `image` không thuộc hành nào của theme
- luật trong `relations.json` tự mâu thuẫn
- thiếu một phần mà không ghi lý do trong `gaps`
- sự thật thiếu nguồn, theory thiếu mục

`theme.py speed` đo thời gian vẽ. Một phím phải xong trong 8,3 ms, tức nửa khung hình ở 60 Hz, vì nó được vẽ lại ở từng bước khi nhấn. Một thẻ lớn vẽ một lần rồi giữ lại, tối đa 100 ms. Lệnh này không chạy trong CI vì máy ở đó lúc nhanh lúc chậm.

Máy không chấm được một theme có đẹp hay không. Đó là lý do bước 4 thuộc về owner.

## Đổi một theme có sẵn

Đọc `theory.md` và file vật liệu của nó trước. Đổi số trong `theme.json`, chạy `theme.py sync` rồi `theme.py check`. Nếu muốn làm điều nằm trong mục "Never", hỏi owner.
