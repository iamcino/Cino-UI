# Changelog

Tất cả các thay đổi đáng chú ý của dự án được ghi lại trong tệp này.

Định dạng theo [Keep a Changelog](https://keepachangelog.com/en/1.1.0/). Theo [SemVer](https://semver.org/lang/vi/): đổi tên/xóa component hoặc thuộc tính, đổi ý nghĩa token = tăng số giữa khi còn 0.x (0.1 -> 0.2), số đầu từ 1.0 trở đi. Thêm mới = tăng số cuối.

## [Unreleased]

## [0.20.8] - 2027-01-01

### Added

- Màu nhấn thứ sáu, xanh nước `#85ced1`, ở cuối `Theme.accents` và `cino_ui::color::ACCENTS`; trên web là `data-accent="aqua"`. App có giới hạn số thứ tự màu ở 0 đến 4 cần nới thêm một. / A sixth accent, aqua `#85ced1`, at the end of `Theme.accents` and `cino_ui::color::ACCENTS`; `data-accent="aqua"` on the web. An app that limits the index of its accent to 0 to 4 needs one more.
- `Theme.accent-first`: màu nên dùng khi người dùng chưa chọn, là xanh nước trong Classic và xanh dương ở nơi khác. Thêm `accent-bright`, `accent-track`, `accent-deep` cho phần app tự vẽ. / `Theme.accent-first`: the colour to start with until the user picks, aqua in Classic and blue elsewhere. Also `accent-bright`, `accent-track` and `accent-deep` for parts an app draws itself.

### Changed

- Classic: màu nhấn nhạt, như xanh nước hay vàng của Windows, giữ nguyên sắc và mang chữ tối, thay vì bị hạ thành màu đục. Các màu khác không đổi. / Classic: a light accent, such as aqua or the yellow of Windows, keeps its colour under dark words instead of being darkened until it turns muddy. Other accents look as before.
- Web: Classic mặc định dùng xanh nước; đặt `data-accent="blue"` để giữ xanh dương. / Web: Classic is aqua by default; `data-accent="blue"` keeps the blue.

## [0.20.7] - 2026-12-29

### Added

- `MaterialPicker` có `columns` để xếp nhiều lựa chọn thành vài hàng. Mặc định vẫn một hàng. / `MaterialPicker` has `columns`, which puts many choices in rows. It is one row by default.

### Changed

- Cần Rust 1.101 trở lên, trước là 1.95. / Rust 1.101 or later is needed, where 1.95 was enough before.

## [0.20.6] - 2026-12-29

### Added

- Giao diện Classic, sáng và tối: nền sạch không chất liệu, nút nổi nhẹ, một màu nhấn đậm với chữ trắng, nút 28px và chữ 13px. App bật bằng `Theme.classic`; mặc định tắt nên app cũ không đổi. Bản web là `web/classic.css`. Xem `docs/theming.md`. / Classic, a look for light and dark: clean sheets without a material, keys raised a little, one deep accent under white words, 28px buttons and 13px text. An app turns it on with `Theme.classic`; it is off by default, so nothing changes in an app that does not. The web version is `web/classic.css`. See `docs/theming.en.md`.
- `UpdateButton`: nút cập nhật ngay trong cửa sổ chính, tự tô dần khi tải và giữ nguyên bề rộng. Dùng được với mọi chất liệu. / `UpdateButton`: a button in the main window that updates at once, fills while it downloads and keeps its width. It works in every material.
- `IconTile`: ô màu với icon trắng hoặc chữ cái, cho danh mục, dịch vụ, trang web. / `IconTile`: a coloured square with a white icon or letters, for a category, a service or a site.

### Fixed

- Cửa sổ bị ép hẹp về bên trái, thừa dải trống bên phải, trên card Intel tích hợp có driver cũ hơn 31.0.101.3000 (bộ xử lý đời 10 trở về trước): nay CPU vẽ ở các máy đó. `windows::select_backend()` và `windows::graphics()` tự làm việc này; app dùng `graphics_when_shown()` thì hỏi `windows::safe_renderer()` trước. Suy ra từ ảnh chụp một máy. / A window squeezed to the left, with an empty strip at its right side, on built-in Intel graphics with a driver older than 31.0.101.3000 (processors up to the tenth generation): the CPU draws there now. `windows::select_backend()` and `windows::graphics()` do it by themselves; an app with `graphics_when_shown()` asks `windows::safe_renderer()` first. Worked out from a picture of one PC.
- Web: trên điện thoại, nút tải có nhãn dài của landing page (`.cino-lp-cta`) đưa tên file xuống hàng dưới, thay vì ép chữ sát hai mép. / Web: on a phone a landing page's download button with a long label (`.cino-lp-cta`) puts the name of the file on a second row, instead of pressing the words against its edges.

## [0.20.5] - 2026-12-28

### Added

- Bảy skill thiết kế của kit cài được vào Claude Code bằng một lệnh: `/plugin install cino-ui --marketplace iamcino/Cino-UI`. / The kit's seven design skills install into Claude Code with one line: `/plugin install cino-ui --marketplace iamcino/Cino-UI`.
- Bảy chất liệu có thêm bản design token theo chuẩn DTCG 2025.10 trong `web/dtcg/`, sáng và tối, để dùng với công cụ đọc được chuẩn này như Style Dictionary và Terrazzo. Xem `web/README.md`. / The seven materials also come as design tokens in the DTCG format 2025.10 in `web/dtcg/`, light and dark, for tools that read it, such as Style Dictionary and Terrazzo. See `web/README.md`.

### Fixed

- Web: nút tải bằng Kính trên landing page (`.cino-lp-cta.cino-piece-key`) không còn góc vuông xanh lộ ra dưới góc bo. / Web: a Glass download button on a landing page (`.cino-lp-cta.cino-piece-key`) no longer shows square blue corners under its rounded ones.
- Web: ở màn rộng 320px hoặc khi phóng to 400%, đoạn chữ và nút tải của `.cino-lp-stage` không còn bị cắt mất bên phải, và `.cino-carousel` không làm trang cuộn ngang. / Web: on a 320px screen or at 400% zoom the text and the download button of `.cino-lp-stage` are no longer cut off on the right, and `.cino-carousel` no longer makes the page scroll sideways.
- Web: `.cino-compact__header` xuống hàng khi thiếu chỗ, trước đây các nút cuối bị che và không bấm được. Khi người đọc tự giãn chữ, thanh `.cino-lp-bar` và các hàng của `.cino-lp-bench` cũng xuống dòng ở màn hẹp. / Web: `.cino-compact__header` takes a second row when it runs out of room; its last buttons used to be hidden and out of reach. With wider text spacing set by the reader, `.cino-lp-bar` and the rows of `.cino-lp-bench` wrap on narrow screens too.
- Web: các chấm màu trong `.cino-dense` cách nhau đủ 24px từ tâm đến tâm (WCAG 2.2, 2.5.8), trước thiếu 1px. / Web: the colour dots in `.cino-dense` are a full 24px apart from centre to centre (WCAG 2.2, 2.5.8), 1px more than before.

## [0.20.4] - 2026-12-27

### Fixed

- Web: ở bản tối, mục đang chọn của `.cino-segmented` nổi rõ trên rãnh. `textarea.cino-input` không co lại và không cắt chữ khi được focus. / Web: in dark mode the chosen button of `.cino-segmented` stands out from its track. A `textarea.cino-input` no longer shrinks and cuts its text on focus.

## [0.20.3] - 2026-12-27

### Fixed

- `StepFlow` trong Slint tự báo đúng chiều cao. Ở 0.20.2 nó báo bằng 0 khi nằm trong layout, nên phần bên dưới đè lên nó. Bản web không bị. / `StepFlow` in Slint has a height of its own. In 0.20.2 it was 0 inside a layout, and what came below lay on top of it. The web version was never affected.

## [0.20.2] - 2026-12-27

### Added

- Component các bước cho việc cập nhật, cài đặt, xử lý nối nhau: `StepFlow` trong Slint, `steps.css` và `steps.js` trên web. Mỗi bước mang một trong năm trạng thái của design system, chỉ một bước là ô đặc màu, bước bị khóa ghi rõ lý do. Dừng hay lỗi vẫn giữ phần đã làm. Đường nối vẽ bằng chất liệu đang dùng. Chỗ hẹp thì danh sách đứng dọc. Ví dụ: `web/examples/steps.html`, trang **Phần nhỏ** của gallery. / Steps for updates, installations and other work in a row: `StepFlow` in Slint, `steps.css` and `steps.js` on the web. Every step has one of the five standings of the design system, only one is a filled mark, a locked one says why. Stopping or failing keeps what was done. The line is made of the material. With little width the list stands upright. Examples: `web/examples/steps.html` and the parts page of the gallery.
- `WizardSteps` có thêm `progress` và `note` cho việc đang chạy. / `WizardSteps` has `progress` and `note` for work that runs.
- Design system có luật cho lúc hai chất gặp nhau: sinh, khắc, vòng ba chất, năm trạng thái, cầu nối, và hình tượng nạp âm. Dữ liệu ở `system/relations.json`, hỏi bằng `theme.py meet`, giải thích ở `docs/design-system.md`. Len là vật liệu đặc thù, có luật riêng khi gặp nước, lửa và nước nóng trong `themes/materials/wool.md`. Giao diện không đổi. / The design system has rules for what happens when two things meet: feeding, holding, loops of three, five standings, the bridge, and the nayin images. The data is in `system/relations.json`, `theme.py meet` answers questions, `docs/design-system.en.md` explains. Wool is a special material with its own rules for water, fire and hot water, in `themes/materials/wool.md`. Nothing looks different.

### Changed

- Thanh chia đoạn của `WizardSteps` vẽ bằng chất liệu đang dùng và dày 6px, trước là 4px. / The segments of `WizardSteps` are made of the material and 6px thick, 4px before.
- Một theme được mượn nhiều hơn hai hành, miễn mỗi hành góp một nét thấy được. / A theme may borrow from more than two elements, as long as each gives one trait that can be seen.

## [0.20.1] - 2026-12-27

### Added

- Phần vẽ của kit (chất liệu, cảnh, biểu đồ, giọt kính, âm thanh) dùng được mà không cần Slint: `cino_ui::draw` với feature `draw`, thêm `draw-gpu` để vẽ trên card đồ hoạ. App dùng Slint không phải sửa gì, hình giống hệt. Xem `docs/core.md`. / What the kit draws (materials, scenes, charts, the drop of glass, sounds) can be used without Slint: `cino_ui::draw` with the feature `draw`, and `draw-gpu` for the graphics card. An app with Slint changes nothing and looks exactly the same. See `docs/core.en.md`.
- `draw::window` vẽ cả cửa sổ thành một texture trên card đồ hoạ, để Kính thật sự bẻ cong cảnh và thẻ nằm sau nó. Dành cho lớp vỏ dùng toolkit khác Slint; component của kit chưa đổi. Xem `docs/core.md`. / `draw::window` draws a whole window into one texture on the graphics card, so Glass really bends the scene and the card behind it. It is for shells on a toolkit other than Slint; the components of the kit are unchanged. See `docs/core.en.md`.

### Changed

- Cinder trên web đẹp và ấm hơn. Nút chính, công tắc bật và mục đang chọn là hòn than hồng màu cam, chữ sẫm, sáng dần xuống chân, thay cho mảng đỏ gạch ban ngày và quầng sáng ban đêm. Nền landing là tro ấm thay cho xám, than cháy đều. Ấm nước vẽ lại thành ấm gang có núm nổi, vòi thon, quai quấn mây, đáy bắt lửa, đặt trên kiềng hở và bốc hơi khi bếp đỏ. Hơi ấm nằm gọn trong miếng đang chạm, không lem ra chữ xung quanh. Cửa sổ cài đặt trong app cũng có ấm mới; các phần Slint khác không đổi. / Cinder on the web is warmer. Main buttons, switches that are on and chosen segments are an orange ember with dark words, brighter towards its foot, in place of a flat brick by day and a halo at night. The ground of a landing page is warm ash and not grey, and the coals burn evenly. The kettle is drawn anew: cast iron with rows of small nails, a tapering spout and a handle wound with rattan, its foot in the light of the fire, on an open trivet, with steam once the coal is hot. Warmth stays inside the piece under the hand and off the words around it. The setup window in an app has the new kettle too; the other Slint parts are unchanged.

### Fixed

- `draw::window`: Giấy vẽ được cả khi cửa sổ không có nền của kit (`Ground::None`). Trước đây wgpu báo lỗi `create_bind_group` và app dừng. / `draw::window`: Paper can be drawn without the ground of the kit (`Ground::None`). Before, wgpu raised an error in `create_bind_group` and the app stopped.
- Lõi vẽ: ô nhập (`Part::Well`) của Mực là một nét bút ở chân ô. Trước đây nó không vẽ gì, nên lớp vỏ khác Slint có ô nhập vô hình. Component Slint và web của kit không đổi. / The drawing core: a field (`Part::Well`) in ink is one stroke of the brush at its foot. It used to draw nothing, so a shell other than Slint had fields nobody could see. The Slint components and the web kit look the same.
- Hướng dẫn cho app nằm ở khay nói thêm: với `windows::graphics_when_shown()`, chỉ tạo component khi cửa sổ được mở lần đầu. Component tạo lúc khởi động mở card ngay, dù cửa sổ đang ẩn, nên không có mức 13 MB. / The guide for an app that rests in the tray now says so: with `windows::graphics_when_shown()`, create the component when its window is first opened. One created at start opens the card at once, hidden or not, and the 13 MB are not reached.
- `PageHeader` không còn làm Slint báo binding loop; hình không đổi. / `PageHeader` no longer makes Slint report a binding loop; it looks the same.
- Web: nút chính, công tắc bật và mục đang chọn làm bằng chất liệu có một lớp màu bên dưới, nên đọc được chữ khi hình chưa tải xong, và ở màn hình 125% hay 150% gần như không còn thấy vệt ghép. / Web: main buttons, switches that are on and chosen segments made of a material have a colour under the picture, so words can be read before it arrives, and the seams on screens at 125 or 150 percent are hardly seen any more.
- Web: `material.js` không làm trang dài thêm một dòng khi Content-Security-Policy chặn inline style. / Web: `material.js` no longer makes the page a line longer where a Content-Security-Policy refuses inline styles.
- Web: ấm nước Cinder ở cuối landing không còn chạm vào nút khi tiêu đề xuống hai dòng. / Web: the Cinder kettle at the end of a landing page no longer runs into the button under a title of two lines.

## [0.20.0] - 2026-12-25

### Added

- Bảy chất liệu cho web: thêm `data-cino-material` vào `<html>` là nút, thẻ, ô nhập, công tắc của `app.css` và `components.css` làm bằng sứ, kính, giấy, mực, len Noel, sơn mài Tết hoặc than, sáng và tối. Mỗi chất liệu phản ứng khi chạm theo cách của nó, giọt kính bẻ cong hình thật bên dưới (Chrome, Edge), Cinder có năm màu lửa. Trình duyệt chỉ tải hình của chất liệu đang dùng. Xem `docs/web-materials.md`. / Seven materials for the web: `data-cino-material` on `<html>` makes the buttons, cards, fields and switches of `app.css` and `components.css` of porcelain, glass, paper, ink, Christmas wool, Tết lacquer or coal, light and dark. Each answers a touch in its own way, the drop of glass really bends what lies under it (Chrome, Edge), Cinder has five flames. A browser downloads the pictures of the material in use only. See `docs/web-materials.en.md`.
- `<cino-holder>` cho web: một số lượng là đồ vật trong bình gạo, hũ kẹo, túi cà phê, lọ mực, hộp bánh, bao lì xì hoặc bếp than, rơi vào và nhảy ra khi số đổi. App mẫu: `web/examples/budget.html`. / `<cino-holder>` for the web: an amount as things in a jar of rice, a jar of sweets, a bag of coffee, a bottle of ink, a box of biscuits, a lucky money envelope or a coal stove, falling in and jumping out as the number changes. Sample app: `web/examples/budget.html`.
- Landing có thêm hai cảnh. Tết: đầu và cuối trang là sơn mài, chữ vàng lá, cuối trang là nồi bánh chưng đêm giao thừa. Cinder: ấm nước trên kiềng, than ủ dưới tro nóng lên khi người đọc tới gần. `season.js` tự bật Tết từ hai tuần trước mùng Một tới hết một tuần sau; thêm `data-cino-materials` thì nút và thẻ cũng đổi theo mùa. Trang mẫu: `web/examples/landing-cinder.html`. / Two more scenes for landing pages. Tết: both ends of the page are lacquer with words in gold leaf, and the page ends by the pot of bánh chưng on New Year's Eve. Cinder: a kettle on a trivet over banked coal that warms as the reader comes near. `season.js` turns Tết on by itself from two weeks before its first day to a week after; with `data-cino-materials` buttons and cards change with the season too. Sample: `web/examples/landing-cinder.html`.
- Bộ cài có cảnh Cinder: than được xếp, ấm đều từ giữa ra theo tiến độ, xong thì tro phủ lên giữ lửa. `SetupLayout.cinder: true` thêm nó vào hàng chọn theme. Xem `docs/setup.md`. / The setup window has a scene of Cinder: coal is laid, warms evenly from the middle outwards with the progress, and is banked with ash in the end. `SetupLayout.cinder: true` offers it among the themes. See `docs/setup.en.md`.
- `MaterialGround.foot-stage`: cảnh ở chân cửa sổ có ba mức, chuyển dần khi đổi, để app nói một trạng thái bằng cảnh. / `MaterialGround.foot-stage`: the scene at the foot of a window has three stages and goes from one to the next, so an app can tell a state with it.
- `MaterialRow.glyph` nhận icon của `Glyphs`; thêm năm icon `keyboard`, `letters`, `convert`, `apps`, `words`. / `MaterialRow.glyph` takes an icon of `Glyphs`; five more icons: `keyboard`, `letters`, `convert`, `apps`, `words`.
- `scene::mark::icon` vẽ icon khay và icon cửa sổ từ logo của app theo chất liệu, có bản bật và bản nghỉ, đủ tương phản trên thanh tác vụ sáng và tối. / `scene::mark::icon` draws tray and window icons from the app's mark in the material, lit or resting, with enough contrast on a light and a dark taskbar.
- `Mark.adapt` cho logo đứng ở chỗ khác trong từng cảnh cài đặt, để không che ấm nước hay mái nhà; `docs/setup.md` có vùng trống của mỗi cảnh. / `Mark.adapt` lets the mark stand elsewhere in each setup scene, so that it does not hide the kettle or the roof; `docs/setup.en.md` lists the free area of each scene.
- `windows::graphics_when_shown()` cho app nằm ở khay: card đồ hoạ chỉ mở cùng cửa sổ rồi được trả lại, app chiếm 13 MB lúc mới vào khay thay vì hơn 100 MB. Xem `docs/windows.md`. / `windows::graphics_when_shown()` for an app that rests in the tray: the card starts with the window and is given back, so the app takes 13 MB when it starts in the tray instead of over 100. See `docs/windows.en.md`.
- Email theo chất liệu: `web_email.py --material <id>` làm cả 19 mẫu bằng một trong bảy chất liệu, sáng và tối, cảnh của chất liệu nằm ở cuối thẻ. / Email in a material: `web_email.py --material <id>` makes all 19 templates in one of the seven materials, light and dark, with its scene at the foot of the card.
- `web/materials/mobile.css`: thanh, nút nổi và bảng kéo của web điện thoại bằng chất liệu. / `web/materials/mobile.css`: bars, floating button and sheet of phone web apps in the material.
- `Page.reveal(y, height)` cuộn vừa đủ để một phần của trang nằm trong tầm nhìn, và đi theo khi phần đó đang mở ra. Dừng ngay khi người dùng tự cuộn. / `Page.reveal(y, height)` scrolls just enough to bring a part of the page into view, and follows it while it unfolds. It stops as soon as the person scrolls.

### Changed

- Phá tương thích: card đồ hoạ vẽ qua wgpu thay cho OpenGL: Direct3D 12 trên Windows, Metal trên macOS, Vulkan trên Linux. Bật `renderer-femtovg-wgpu` thay cho `renderer-femtovg`; feature `gl` đổi tên thành `gpu` (tên cũ vẫn chạy). File exe thêm khoảng 3,5 MB. Xem `docs/UPGRADING.md`. / Breaking: the graphics card draws through wgpu instead of OpenGL: Direct3D 12 on Windows, Metal on macOS, Vulkan on Linux. Turn on `renderer-femtovg-wgpu` instead of `renderer-femtovg`; the feature `gl` is now `gpu` (the old name still works). The exe grows by about 3.5 MB. See `docs/UPGRADING.en.md`.
- Phá tương thích: giọt kính nằm trong `DropLayer`. `WindowShell` có sẵn; cửa sổ không dùng nó thì đặt `DropLayer { }` cuối cùng. / Breaking: the drop of glass lies in `DropLayer`. `WindowShell` has one; a window without it puts `DropLayer { }` last.
- Vẽ bằng CPU nhẹ hơn: trang thiết lập đầu tiên ở Sứ và Kính vẽ xong thẻ trong nửa thời gian cũ, hình không đổi. / Lighter drawing on the CPU: the cards of a first settings page take half the time in porcelain and glass, with the same picture.
- Cảnh bộ cài chạy theo tần số màn hình, tới 165 Hz, và tự chậm lại khi CPU phải vẽ lâu. / The setup scene runs at the rate of the screen, up to 165 Hz, and slows down by itself where the CPU needs longer to draw.
- Hướng dẫn nêu các crate nên build với `opt-level = 3` để cửa sổ vẽ bằng CPU chạy mượt. / The guide names the crates to build with `opt-level = 3`, so that windows drawn on the CPU run smoothly.
- Phá tương thích: `scene::Look` có thêm `Look::Cinder` (số 6), app có `match` liệt kê đủ các `Look`, ví dụ trong `Mark.paint`, cần thêm một nhánh. `SetupLayout` với `material: 6` nay hiện bếp than thay cho Sứ. / Breaking: `scene::Look` gains `Look::Cinder` (number 6), an app with a `match` that lists every `Look`, as in `Mark.paint`, needs one more arm. `SetupLayout` with `material: 6` now shows the hearth instead of porcelain.
- Các phần cho điện thoại và tablet của Slint (`NavBar`, `NavRail`, `TopAppBar`, `Fab`, `BottomSheet`, `Snackbar`, `FilterChips` và các trang mẫu) làm bằng chất liệu đang dùng và phản ứng khi chạm như nó. / The phone and tablet parts for Slint (`NavBar`, `NavRail`, `TopAppBar`, `Fab`, `BottomSheet`, `Snackbar`, `FilterChips` and the sample pages) are made of the material in use and answer a touch as it does.

### Fixed

- Cửa sổ trống trên máy dùng Radeon 740M, 760M, 780M tích hợp (thấy trên Ryzen 7 7840HS): OpenGL không vẽ ra gì ở đó, nay vẽ qua Direct3D 12. `windows::select_backend` mở card trước khi có cửa sổ, không được thì CPU vẽ; `windows::graphics()` cho app tự gọi `BackendSelector`. App còn dùng OpenGL thì được chuyển sang CPU trên các máy đó (`windows::safe_renderer()`). `SLINT_BACKEND` vẫn được ưu tiên. / A window that stayed empty on built-in Radeon 740M, 760M and 780M graphics (seen on a Ryzen 7 7840HS): OpenGL draws nothing there, Direct3D 12 now does. `windows::select_backend` starts the card before there is a window and takes the CPU when it does not start; `windows::graphics()` is for an app with its own `BackendSelector`. An app still on OpenGL is moved to the CPU on those computers (`windows::safe_renderer()`). `SLINT_BACKEND` still wins.
- `windows::bind_frame` gắn lại khung khi app trả cửa sổ cho Windows lúc nằm ở khay rồi mở lại. / `windows::bind_frame` puts the frame on again when an app gives its window back to Windows while in the tray and opens it later.
- Công tắc lúc tắt ở bản sáng của Sứ, Giấy và Noel nay nhìn ra ngay. / A switch that is off can be told at a glance in light porcelain, paper and Christmas.
- `TrayPanel` ở Cinder có lại tấm nền. / `TrayPanel` has its sheet again in Cinder.
- Cảnh sơn thuỷ của Mực vẽ nhanh gấp ba. / The landscape of Ink is painted three times faster.

## [0.19.0] - 2026-12-25

### Added

- Giọt kính lỏng cho chất liệu Kính, bản đầu vẽ cho UDM: chỗ đang chọn của `Segmented`, `SelectorBar`, `Switch`, `MaterialSwitch`, `Slider` và các nút nổi lên thành giọt khi chạm, chạy, kéo dài và bẻ cong thật hình bên dưới, có tán sắc. `DropArea` cho một vùng hình có giọt theo con trỏ và gợn sóng khi bấm, `DropSpot` cho control tự làm. Nối bằng `bind_drops!`, cần feature `gl`. Xem `docs/materials.md`. / A drop of liquid glass for the Glass material, first drawn for UDM: the chosen place of `Segmented`, `SelectorBar`, `Switch`, `MaterialSwitch`, `Slider` and the buttons rises as a drop when touched, runs, grows longer and really bends what lies under it, colours apart. `DropArea` is a picture with a drop at the pointer and a ring on each click, `DropSpot` is for controls of your own. Connect it with `bind_drops!`; it needs the feature `gl`. See `docs/materials.en.md`.
- Độ trong của kính: khi desktop hiện qua cửa sổ, `Material.clarity` chỉnh từ kính đặc tới trong nhất, thẻ tự đặc hơn để chữ luôn đọc được. `AppearanceGroup` có thanh kéo, `bootstrap!` lưu lại. Nối bằng `Material.see-through`, xem `docs/glass.md`. / How clear glass is: while the desktop shows through the window, `Material.clarity` goes from solid to the clearest, and cards get denser by themselves so that text stays readable. `AppearanceGroup` has the slider, `bootstrap!` keeps it. Connect it with `Material.see-through`, see `docs/glass.en.md`.
- `WindowShell.ground` lót cả cửa sổ bằng chất liệu; `Material.pane` và `Material.pane-edge` cho thanh bên; `GroupBox.framed: false` cho nội dung đã có thẻ riêng. / `WindowShell.ground` lays the material under the whole window; `Material.pane` and `Material.pane-edge` for a sidebar; `GroupBox.framed: false` for content with a card of its own.
- Hệ thống tạo theme: từ một vật liệu thật tới theme hoàn chỉnh trong tám bước, có phiếu hỏi owner, năm hành với phản ứng dùng chung, file sự thật có nguồn, theory cho từng theme và cổng kiểm tra trong CI. `python tools/theme.py next` nói bước kế tiếp. Xem `docs/design-system.md`. / A system that makes themes: from a real material to a finished theme in eight steps, with a brief for the owner, five elements with shared reactions, facts with sources, a theory for each theme and a gate in CI. `python tools/theme.py next` names the next step. See `docs/design-system.en.md`.
- `StatRows`: vài con số cạnh nhau và mỗi số gồm những gì, bằng miếng chất liệu thật có số nằm ngay trên. Một component, ba kiểu: rãnh, bàn tính, hai phía; bấm hàng để xem chi tiết. Không cần nối bên Rust. Xem `docs/charts.md`. / `StatRows`: a few numbers side by side and what each is made of, in real pieces of the material with the numbers on them. One component, three styles: grooves, an abacus, two sides; click a row for its details. Nothing to connect in Rust. See `docs/charts.en.md`.
- `Material.mark` và `Material.groove` cho vạch hay vòng phẳng cần nhìn ra ngay, `Material.quiet` cho mảng nhỏ yên trên thẻ, `Theme.side-pane` là bề rộng thanh bên theo cỡ chữ. / `Material.mark` and `Material.groove` for a flat bar or ring that must be seen at a glance, `Material.quiet` for a small quiet plate on a card, `Theme.side-pane` for the width of a side pane at the current text size.
- `bootstrap!` theo mục "Animation effects" của Windows: tắt ở đó thì `Motion.reduced` bật, nên biểu đồ, giọt kính và cảnh cài đặt cũng đứng yên. `OsSettings.reduced_motion` và `windows::is_animation_enabled()` cho app tự nối. / `bootstrap!` follows "Animation effects" in Windows: off there turns `Motion.reduced` on, so charts, the drop of glass and setup scenes keep still too. `OsSettings.reduced_motion` and `windows::is_animation_enabled()` are there for an app that connects it itself.

### Changed

- Mực chia vùng được rồi: mỗi nhóm là một vệt mực loãng, mép đọng đậm hơn như mực khô thật. Trước đây `GroupBox` và các thẻ ở Mực không có gì phía sau. / Ink now shows its groups: each is a pale wash with a darker edge, as real ink dries. `GroupBox` and cards had nothing behind them in Ink before.
- Phá tương thích: Cinder thay Than ở `Material.kind: 6`, vẽ lại từ đầu. Than ủ dưới tro, ấm đều quanh con trỏ rồi nguội dần, không còn vết nứt và viền sáng. Màu nhấn là năm màu lửa thật qua `Material.flame`. `Material.ember` thành `Material.cinder`, `Material.ember-name` thành `Material.cinder-name`. / Breaking: Cinder replaces Ember at `Material.kind: 6`, drawn anew. Coal banked under ash that warms evenly around the pointer and cools slowly, with no cracks and no lit rims. The accent is one of five true flame colours, `Material.flame`. `Material.ember` becomes `Material.cinder`, `Material.ember-name` becomes `Material.cinder-name`.
- Vẽ nhanh hơn, hình như cũ: thẻ lớn ở 200% của Giấy từ 191 còn 86 ms, Noel từ 393 còn 89 ms, Tết từ 122 còn 68 ms; phím Noel từ 10,9 còn 7,2 ms (4 nhân, bản release). / Painted faster, with the same picture: a large card at 200% takes 86 ms instead of 191 in paper, 89 instead of 393 in Christmas, 68 instead of 122 in Tết; a Christmas key 7.2 ms instead of 10.9 (4 cores, release build).
- Màu, bo góc và thời gian của mọi chất liệu nay nằm ở một nguồn, `themes/*/theme.json`. Màu và thời gian giữ nguyên; đường cong khi màu lan ra đi theo hành của từng theme. / Colours, corners and times of every material now have one source, `themes/*/theme.json`. Colours and times are the same; the curve by which colour spreads follows the element of each theme.
- Kính là theme kính duy nhất, và có luôn quang học lúc đứng yên: mép khúc xạ theo định luật Snell, tách màu, ánh sáng tụ trong bóng. Phím là khối pha lê, thẻ là tấm mỏng có mép nhẹ. / Glass is the one glass theme and has its optics at rest too: edges that refract by Snell's law, colours that part, light gathered in the shadow. A key is a piece of crystal, a card a thin sheet with a quiet edge.
- Phím vẽ lại nhanh hơn khi nhấn: khoảng ba lần ở Sứ, Giấy, Mực, Noel và Tết, một chút ở Kính. Thẻ bằng Kính vẽ lâu hơn trước, vì có thêm quang học. / Keys are redrawn faster while pressed: about three times in porcelain, paper, ink, Christmas and Tết, a little in glass. Cards of glass take longer than before, for their added optics.
- Thanh bên đi theo chất liệu đang dùng. Các thanh trên điện thoại dính cạnh theo mặc định, đặt `floating: true` để có dạng viên nang. / The sidebar follows the material in use. The bars on phones are docked by default; set `floating: true` for the capsule.
- `Segmented` xin rộng theo cỡ chữ qua `preferred-width`, bề rộng nhỏ nhất không còn lớn theo chữ; `OsSettings` có thêm trường `reduced_motion`. / `Segmented` asks for room through `preferred-width` as the text grows, its smallest width no longer does; `OsSettings` has a new field `reduced_motion`.

### Fixed

- Kéo cạnh cửa sổ có chất liệu không còn khựng: hình lớn đang có được kéo giãn trong lúc kích cỡ còn đổi, dừng tay 0,14 giây thì vẽ lại cho nét. / Dragging the edge of a window with a material no longer stutters: large pictures are stretched while the size keeps changing and drawn sharp once it has rested for 0.14 seconds.
- `ProgressBar` nhìn rõ ở mọi chất liệu, nhất là Sứ: thanh dưới 12px vẽ phẳng, phần đã xong khác rãnh ít nhất 3:1, có test. / `ProgressBar` can be read in every material, porcelain above all: a bar under 12px is flat and its done part differs from the groove by at least 3:1, with a test.
- Chữ Windows 225%: `StatTile` ẩn đường nhỏ rồi thu nhỏ con số thay vì cắt, control rộng trong `Row` xuống dưới nhãn, thanh bên rộng theo chữ, tiêu đề `GroupBox` xuống dòng, `ListRow` cao theo chữ. / Windows text at 225%: `StatTile` drops its sparkline and then makes the number smaller instead of cutting it, a wide control in a `Row` moves below its label, side panes grow with the text, `GroupBox` titles wrap, `ListRow` grows.
- Viền `TextField` ở theme không chất liệu đạt 3:1; cung của `RingProgress` mịn ở màn hình trên 100%. / The edge of `TextField` reaches 3:1 in the theme without a material; the arc of `RingProgress` is smooth on screens above 100%.
- `Badge`, `CountdownPill`, `PathPicker`, `EmptyState`, `Skeleton`, `ActionBar`, `SidePane`, `WizardSteps`, `StateCard`, `MiniBarChart` và `PowerButton` không còn mảng xám khi app đang dùng chất liệu. / `Badge`, `CountdownPill`, `PathPicker`, `EmptyState`, `Skeleton`, `ActionBar`, `SidePane`, `WizardSteps`, `StateCard`, `MiniBarChart` and `PowerButton` no longer show grey patches while the app wears a material.

### Removed

- Phá tương thích: `FlowMap`, `FlowEnd`, `FlowStream` và `cino_ui::chart::flow`, thay bằng `StatRows`. / Breaking: `FlowMap`, `FlowEnd`, `FlowStream` and `cino_ui::chart::flow`, replaced by `StatRows`.
- Phá tương thích: theme Liquid Glass cũ cùng `Theme.family`, `Theme.glass-*`, `ThemeSwitch`, `glass-droplet`, `GlassSurface.blur`, feature `glass-optics` và module `cino_ui::glass`. Lựa chọn Liquid Glass đã lưu thành Kính. Cách sửa ở `docs/UPGRADING.md`. / Breaking: the old Liquid Glass theme with `Theme.family`, `Theme.glass-*`, `ThemeSwitch`, `glass-droplet`, `GlassSurface.blur`, the feature `glass-optics` and the module `cino_ui::glass`. A saved choice of Liquid Glass becomes Glass. What to change is in `docs/UPGRADING.en.md`.

## [0.18.0] - 2026-12-24

### Added

- Bốn cửa sổ lớn, mỗi cái cho một kiểu việc: `ThreeColumns` (dòng được chọn là tab của trang), `DataTable` với `selectable` cùng `SelectionBar` (kéo dọc để chọn nhiều dòng, thanh nổi cộng lại), `PreviewStage` cùng `PreviewRow` (cài đặt thấy ngay trên bản mẫu), `CommandPalette` (dòng được chọn lún cùng phím Enter). Xem `docs/layouts.md`. / Four large windows, each for one kind of task: `ThreeColumns` (the chosen row is the tab of the page), `DataTable` with `selectable` and `SelectionBar` (draw down the rows to choose, a bar adds them up), `PreviewStage` with `PreviewRow` (settings seen at once on a sample), `CommandPalette` (the chosen row goes down with the Enter key). See `docs/layouts.en.md`.
- Than, chất liệu thứ năm không theo mùa, từ UDM: `Material.kind: 6`. Vết nứt rực lên dưới con trỏ rồi nguội dần; có đủ surface, biểu đồ và tiếng riêng. Bộ cài chưa có cảnh bằng than nên hiện Sứ. / Ember, a fifth material that belongs to no season, from UDM: `Material.kind: 6`. The cracks glow under the pointer and cool slowly; surfaces, charts and sounds of its own. The setup window has no scene of charcoal yet and shows porcelain.
- Các phần nhỏ gom từ UDM, Home Vault và EasyKey: `MaterialIcon` với 58 icon trong `Glyphs` vẽ theo từng chất liệu, `IconKey`, `WordButton`, `ValueLine`, `SecretField`, `TextArea`, `HotkeyField`, `Countdown`, `PageTabs`, `KeyCap`. / Small parts gathered from UDM, Home Vault and EasyKey: `MaterialIcon` with 58 icons in `Glyphs` drawn for each material, `IconKey`, `WordButton`, `ValueLine`, `SecretField`, `TextArea`, `HotkeyField`, `Countdown`, `PageTabs`, `KeyCap`.
- Đồ trang trí Noel từ Yeager, Home Vault và UDM: `LightString`, `Snowfall`, `FestiveProp`. / Christmas things from Yeager, Home Vault and UDM: `LightString`, `Snowfall`, `FestiveProp`.
- Hướng dẫn cho Agent: cách nghĩ khi thiết kế, rồi từng trường hợp từ app mới tới landing và email. Xem `docs/agents.md`. / A guide for agents: how to think about a design, then each case from a new app to a landing page and an email. See `docs/agents.en.md`.
- Bài thuyết trình bằng chất liệu của kit: `tools/deck.py` biến một tệp JSON thành tệp PowerPoint (chữ, bảng, biểu đồ sửa được, font đi kèm, chuyển slide bằng Morph) và một trang web chiếu ngay trong trình duyệt, có màn hình người nói và in ra PDF. Chín kiểu slide, bảy chất liệu, sáng và tối, song ngữ. Xem `docs/slides.md`. / Presentations in the materials of the kit: `tools/deck.py` turns one JSON file into a PowerPoint file (words, tables and charts to edit, fonts inside, slides that change with Morph) and a web page that presents in the browser, with a speaker window and printing to PDF. Nine kinds of slides, seven materials, light and dark, two languages. See `docs/slides.en.md`.
- Phần vẽ để tự làm control: `MaterialField`, `MaterialSheet`, `MaterialTick`, `MaterialBar`, và màu `Material.sheet`, `Material.hover`, `Material.chosen`. / Drawing for controls of your own: `MaterialField`, `MaterialSheet`, `MaterialTick`, `MaterialBar`, and the colours `Material.sheet`, `Material.hover`, `Material.chosen`.

### Changed

- Mọi control thường đi theo chất liệu khi app đã gọi `bind_materials!`: nút, field, `Slider`, `Checkbox`, `RadioRow`, `ComboBox`, `NumberBox`, `SearchBox`, menu, tooltip, hộp thoại, `DataTable`, `GroupBox`. App không dùng chất liệu thì không đổi gì. / Every ordinary control follows the material once the app has called `bind_materials!`: buttons, fields, `Slider`, `Checkbox`, `RadioRow`, `ComboBox`, `NumberBox`, `SearchBox`, menus, tooltips, dialogs, `DataTable`, `GroupBox`. Apps without a material see no change.
- `Kind` và `Look` có thêm `Ember`: `match` không có nhánh `_` cần thêm một nhánh. / `Kind` and `Look` have a new variant `Ember`: a `match` without a `_` arm needs one more.

## [0.17.0] - 2026-12-24

### Added

- Tết, theme mùa thứ hai: `Material.kind: 5`, sơn mài. Chạm vào phím là mài qua các lớp sơn tới lá vàng hoặc son; bộ cài mài dần theo tiến độ tới khi hiện đêm giao thừa bên nồi bánh chưng; 19 tiếng riêng gồm gõ hộp sơn, đàn tranh, trống hội. Có đủ sáng và tối, không kèm file hình hay tiếng. / Tết, the second season: `Material.kind: 5`, polished lacquer. Touching a key grinds through the coats to gold leaf or cinnabar; the setup is polished open as the work goes on, until New Year's Eve by the pot of rice cakes is there; 19 sounds of its own from a lacquered box, a zither and the drum of the festival. Light and dark, with no picture or sound file.
- `cino_ui::season::on(năm, tháng, ngày)`: cho biết hôm nay là mùa nào, có sẵn ngày Tết tới 2040. `Material.season` chọn mùa đưa ra làm lựa chọn thứ năm. / `cino_ui::season::on(year, month, day)` says which season a day belongs to, with the dates of Tết up to 2040. `Material.season` picks the season offered as the fifth choice.
- Bốn biểu đồ cho cửa sổ lớn, bấm và tô lên được: `BandChart`, `FlowMap`, `TileMap`, `WeekPainter`, nối bằng `bind_charts!`. Có feature `gl` thì chúng làm từ material của cửa sổ và phản ứng theo nó: Sứ loang cobalt dưới men, Kính gợn sóng, Giấy đóng dấu và gập góc, Mực loang theo thớ, len chạy từng mũi, sơn mài mài ra vàng lá. Không có card đồ hoạ thì là hình phẳng, đủ chữ và phím như nhau. Xem `docs/charts.md`. / Four charts for large windows, to click and paint on: `BandChart`, `FlowMap`, `TileMap`, `WeekPainter`, connected by `bind_charts!`. With the `gl` feature they are made of the window's material and answer the way it does: cobalt floods under the glaze, glass ripples, paper is stamped and folds a corner, ink spreads along the fibres, wool goes stitch by stitch, lacquer is polished down to gold leaf. Without a graphics card they are flat, with the same words and keys. See `docs/charts.en.md`.
- `KeyFace.bare` và `SwitchFace`: phần vẽ để app tự làm nhóm lựa chọn và công tắc theo material. / `KeyFace.bare` and `SwitchFace`: the drawing for choices and switches of your own in the material.
- `FrameConfig.clickable`: khai báo từng nút nằm trong hàng tiêu đề để bấm được, tính từ mép trái hoặc mép phải cửa sổ. / `FrameConfig.clickable`: list each control in the title row so that it takes clicks, measured from the left or the right edge of the window.

### Changed

- `Segmented`, `Switch` và `StatTile` đi theo material khi app đã gọi `bind_materials!`: màu chạy từ chỗ chạm, công tắc có rãnh và núm của chất liệu đó, thẻ số là một miếng của nó. `MaterialSwitch` cũng vậy. App không dùng material thì không đổi gì. / `Segmented`, `Switch` and `StatTile` follow the material once the app has called `bind_materials!`: the colour runs from the touch, a switch has the groove and knob of that material, a tile is a piece of it. So does `MaterialSwitch`. Apps without a material see no change.
- Tên theme Giáng sinh trong `Material.season-name` nay là "Noel" ở tiếng Việt. / In Vietnamese, `Material.season-name` of Christmas now reads "Noel".
- `Kind` và `Look` có thêm `Tet`: `match` không có nhánh `_` cần thêm một nhánh. / `Kind` and `Look` have a new variant `Tet`: a `match` without a `_` arm needs one more.
- App dùng kit nhẹ hơn: `Icon`, `ProgressBar`, `StatTile`, `ToolbarButton`, `MaterialButton`, `MaterialKey`, `MaterialSwitch`, `MaterialOption`, `KeyPicker`, `NoticeStrip`, `CountdownPill` không còn bị Slint chép lại ở mỗi chỗ dùng. App mẫu điện thoại giảm từ 34,1 xuống 26,6 MB, hình vẽ ra không đổi. Nếu app tự đặt `opacity` trên một component đang tắt trong số này, độ mờ đó nay nhân thêm với độ mờ của kit. / Apps built on the kit are lighter: Slint no longer copies these components into every place that uses them. The phone sample went from 34.1 to 26.6 MB and draws the same pictures. If an app sets `opacity` on one of them while it is disabled, it now multiplies with the kit's dimming.

### Fixed

- Cửa sổ có thể trống hoặc trong suốt trên một số card đồ hoạ: Slint vẽ khung hình đầu lúc cửa sổ còn ẩn, Windows có thể bỏ khung đó và không có khung nào vẽ thay. `bind_frame` nay vẽ lại khi cửa sổ vừa hiện ra, cả khi mở lại từ khay hệ thống. / A window could stay empty or see-through on some graphics cards: Slint draws the first frame while the window is still hidden, Windows may throw it away, and nothing drew another. `bind_frame` now draws again when the window comes into sight, also when it returns from the tray.
- Gallery chạy thật chưa gọi `bind_materials!`, nên trang Chất liệu chỉ hiện hình phẳng và không phát tiếng. Nay đúng chất liệu, có cả Noel và Tết. / The gallery run by hand never called `bind_materials!`, so its Materials page was flat and silent. It now shows and plays the materials, Christmas and Tết included.
- `CountdownPill`: thanh đếm nằm giữa, không còn dính lên mép trên. / `CountdownPill`: the bar sits in the middle instead of against the top edge.
- Tài liệu bảo khai báo vùng bấm được trong `FrameConfig.exclusions`, nhưng kit không đọc trường này nên bấm vào nút là kéo cửa sổ. Tài liệu nay chỉ tới `clickable`; `exclusions` vẫn còn để app cũ biên dịch được. / The docs told apps to list clickable areas in `FrameConfig.exclusions`, which the kit does not read, so a click there dragged the window. They now point to `clickable`; `exclusions` stays so that older apps compile.
- Chân cửa sổ của Sứ (`MaterialGround` có `foot`): cửa sổ rộng không còn cắt ngang thiên nga đang bay và ngọn tre; mọi hình đều nằm trọn, hai thiên nga cùng bơi, tre thấp hơn. / The porcelain foot of a window (`MaterialGround` with `foot`): a wide window no longer slices through the flying swan and the bamboo tops; every figure fits whole, both swans swim, the bamboo is younger.

## [0.16.1] - 2026-12-24

### Added

- Web: landing kết bằng cảnh của một material (`cino-lp-scene`), icon và tên app ở trên nút tải (`cino-lp-close__app`), cảnh lớn dần khi cuộn tới; `data-cino-material` cho cả trang lấy màu của material đó. Ảnh trong `web/scenes/`, do kit tự vẽ bằng `tools/web_scenes.py`. / Web: a landing page can end in the scene of a material (`cino-lp-scene`), with the icon and name of the app over the button (`cino-lp-close__app`) and the scene growing as the reader arrives; `data-cino-material` gives the page the colour of that material. Pictures in `web/scenes/`, drawn by the kit with `tools/web_scenes.py`.
- Web: `season.js` bật Giáng sinh cho landing từ 1/12 tới 6/1 rồi tự trở về, không lưu và không gửi gì. / Web: `season.js` turns on Christmas for a landing page from 1 December to 6 January and goes back by itself; it stores and sends nothing.
- Web: `cino-lp-bar` có dấu trượt tới mục đang đọc khi trang dùng `landing.js`, và tự nhường chỗ khi cuộn xuống. / Web: with `landing.js`, a mark on `cino-lp-bar` glides to the section being read, and the bar steps aside while the reader goes down.

### Changed

- Hoa văn của Sứ: thiên nga, tre, sóng bạc đầu theo bình gốm Chu Đậu thế kỷ 15, thay dây sen; có ở bộ cài, chân cửa sổ nhỏ và web. Đường viền của `ModeCard` và `TrayPanel` là sóng vào từ một đầu, không chạy kín ngang. / The pattern of porcelain: swans, bamboo and rollers with foam after a 15th century jar of Chu Dau, in place of the lotus scroll; in the setup, at the foot of small windows and on the web. The trim of `ModeCard` and `TrayPanel` is waves that come in from one end, not a band from edge to edge.
- Nét của Mực rõ hơn: viền phím, đường kẻ và logo lúc chưa tô đậm hơn, có thớ bút. / Clearer strokes for ink: key outlines, rules and the unpainted mark are darker, with the hairs of the brush.
- Cảnh Kính dịu mắt hơn: mặt kính chỉ còn hai màu gần nhau, cầu vồng chỉ hiện ở mép cắt, bốn mảnh pha lê thay cho 37 và không mảnh nào che logo. / A calmer glass scene: the face of the sheet keeps to two neighbouring colours, the rainbow shows only at a cut edge, and four crystals take the place of 37, none of them in front of the mark.

### Fixed

- Bộ cài bằng Kính: mảnh cuối của logo chờ sẵn bằng kính trong, không còn khuyết tới lúc xong. / The setup in glass: the last piece of the mark waits as clear glass instead of being missing until the end.

## [0.16.0] - 2026-12-24

### Added

- `IconData.glyph-more`: nét thứ hai của một icon một màu, cho icon có mảng đặc nằm cạnh nét mảnh. `tools/fluent_icons.py` tự dùng khi app tạo file icon riêng. / `IconData.glyph-more`: a second path for a one-colour icon that has a solid area next to a thin line. `tools/fluent_icons.py` uses it by itself when an app generates its own icon file.
- Web: `web/landing.css` và `web/landing.js`, bộ khối `cino-lp-*` cho trang giới thiệu app: sân khấu một tông có cửa sổ thật, thanh nổi, tiêu đề hai tông, mảng app chạy thử với dữ liệu mẫu, ô tính năng so le, hình do chữ chọn, bảng làm gì và không làm gì, từ khó tự giải nghĩa, hàng hỏi đáp, cảnh kết; 23 khối, kê trong `web/README.md`. Mỗi trang chỉ đặt `--cino-tone-h` và `--cino-tone-c`. Ví dụ: `web/examples/landing.html`. / Web: `web/landing.css` and `web/landing.js`, the `cino-lp-*` blocks for a page that presents an app: a one-tone stage with the real window, a floating bar, two-tone headings, a working bench with made-up data, an uneven grid of features, a picture chosen by words, a ledger of what the app does and does not do, words that explain themselves, question rows, a closing field; 23 blocks, listed in `web/README.md`. A page only sets `--cino-tone-h` and `--cino-tone-c`. Example: `web/examples/landing.html`.
- Bốn material Sứ, Kính, Giấy, Mực cho cửa sổ nhỏ (feature `materials`): surface tính theo từng pixel ngay trên máy, không kèm ảnh. Thêm global `Material`, macro `bind_materials!` và các thành phần `MaterialGround`, `MaterialSurface`, `MaterialRule`, `MaterialKey`, `KeyFace`, `MaterialButton`, `MaterialSwitch`, `KeyPicker`, `KeyCaps`, `ModeCard`, `MaterialRow`, `MaterialOption`, `TrayPanel`, `UpdateBlock`, `MaterialPicker`. Hướng dẫn: `docs/materials.md`. / Four materials for small windows, porcelain, glass, paper and ink (feature `materials`): surfaces computed pixel by pixel on the computer, no pictures shipped. Adds the `Material` global, the `bind_materials!` macro and the components listed before the slash. Guide: `docs/materials.en.md`.
- `SetupLayout`: bộ cài một màn hình 760x500 cho cài, cập nhật, lỗi và gỡ, tiếng Việt và tiếng Anh. Mỗi material có một cảnh lớn lên theo tiến trình, còn logo của app lấy màu dần. Nối bằng `bind_setup!`. Feature `gl` cho card đồ họa vẽ, không có thì CPU vẽ cùng cảnh đó. Hướng dẫn: `docs/setup.md`. / `SetupLayout`: a setup on one screen of 760x500 for install, update, failure and removal, in Vietnamese and English. Each material has a scene that grows with the progress while the app's mark takes its colour. Connected by `bind_setup!`. The feature `gl` lets the graphics card draw; without one the CPU draws the same scene. Guide: `docs/setup.en.md`.
- `MaterialGround.foot`: cảnh của bộ cài đứng yên ở chân cửa sổ nhỏ, cho cả bốn material và Giáng sinh; thẻ và bảng khay có đường viền trang trí cùng nghề. Nền và thẻ bản tối mang màu của từng material. / `MaterialGround.foot`: the scene of the setup stands still at the foot of a small window, for the four materials and Christmas; cards and the tray panel have a line of trim from the same craft. Dark grounds and cards have the colours of their material.
- Theme Giáng sinh, `Material.kind` 4: lựa chọn thứ năm cạnh bốn material, bằng len đan, có họa tiết, cảnh và tiếng chuông riêng. / The Christmas theme, `Material.kind` 4: a fifth choice beside the four materials, in knitted wool, with a pattern, a scene and bells of its own.
- Bộ 19 âm thanh cho mỗi material, tính bằng Rust, phát trên Windows (`cino_ui::sound`). Tiếng thông báo bật sẵn, tiếng chạm tắt sẵn. / A set of 19 sounds for each material, computed in Rust, played on Windows (`cino_ui::sound`). Notice sounds are on at first, touch sounds off.
- `StateCard`, `RollingNumber`, `SplitBar`, `TickMeter` cho số liệu và trạng thái, dùng được với mọi chủ đề. / `StateCard`, `RollingNumber`, `SplitBar`, `TickMeter` for numbers and state, in any theme.
- `PillButton.progress` tô dần ngay trong nút, `PillButton.confirm` hỏi lại ngay trên nút. `ContextMenu` nhận `icons`, `notes`, `danger`. `Page.fade-edges` cho nội dung mờ dần ở mép còn cuộn được. / `PillButton.progress` fills the button in place, `PillButton.confirm` asks again on the button. `ContextMenu` takes `icons`, `notes`, `danger`. `Page.fade-edges` fades the content where there is more to scroll.
- Icon `Fluent.keyboard`, `Fluent.keyboard-filled` (web: `cino-keyboard`) cho phím tắt; `Fluent.key` là chìa khóa. / Icons `Fluent.keyboard`, `Fluent.keyboard-filled` (web: `cino-keyboard`) for shortcuts; `Fluent.key` is a door key.
- Bộ skill thiết kế trong `tools/skills/`: `cino-ui-design`, `-layout`, `-material`, `-motion`, `-sound`, `-logo`, cho cửa sổ nhỏ và lớn, điện thoại, web app, landing, email, bộ cài và theme theo mùa. / Design skills in `tools/skills/`: `cino-ui-design`, `-layout`, `-material`, `-motion`, `-sound`, `-logo`, for small and large windows, phones, web apps, landing pages, email, setup and seasonal themes.
- `UpdateBlock` có `failed-title` và `can-retry` cho lỗi không phải do tải về. `note` của `ModeCard` và `TrayPanel` tự xuống dòng, phím của `KeyCaps` và tên chế độ lớn theo cỡ chữ. / `UpdateBlock` has `failed-title` and `can-retry` for a failure that is not the download. The `note` of `ModeCard` and `TrayPanel` wraps, and the keys of `KeyCaps` and the mode name grow with the text size.

### Changed

- Viết lại README, có ảnh mới ở theme Giáng sinh. / Rewrote the README, with new pictures in the Christmas theme.
- Giấy phép đổi từ PolyForm Noncommercial sang PolyForm Shield 1.0.0: công ty được dùng, kể cả trong sản phẩm bán ra, miễn là không cạnh tranh với bộ này hoặc sản phẩm làm từ nó. Giải thích ở `COMMERCIAL.md`. Các bản đã phát hành giữ giấy phép cũ. / The license moves from PolyForm Noncommercial to PolyForm Shield 1.0.0: companies may use the kit, also in products they sell, as long as those do not compete with it or with products made with it. Explained in `COMMERCIAL.md`. Versions already released keep their license.
- Tiêu đề trang và hộp thoại dùng font weight 600 thay cho 700, cả trong app lẫn trên web. Indicator của `SelectorBar` và highlight của `ContextMenu` trượt sang mục mới. / Page and dialog titles use weight 600 instead of 700, in apps and on the web. The mark of `SelectorBar` and the light of `ContextMenu` glide to the new item.
- Skill `email-templates` và `kit-gates` đổi tên thành `cino-ui-email` và `cino-ui-gates`. / The skills `email-templates` and `kit-gates` are now `cino-ui-email` and `cino-ui-gates`.

### Fixed

- Icon nửa vòng tròn của "Tự động" (`Fluent.dark-theme`, `dark-theme-filled`) có vòng mảnh và mịn như các icon khác. Trước đây FemtoVG vẽ vòng này đậm và gãy nét ở cỡ 14 đến 20px, rõ nhất trên màn hình 100%. / The half-disc icon of Auto (`Fluent.dark-theme`, `dark-theme-filled`) has a thin, smooth ring like the other icons. FemtoVG used to draw that ring heavy and stepped at 14 to 20px, most visibly on a 100% display.

## [0.15.4] - 2026-12-23

### Added

- `tools/docs_check.py`, chạy trong CI: báo lỗi khi link hỏng, thiếu component hay đầu vào `Theme` trong tài liệu, hoặc hai ngôn ngữ lệch nhau. / `tools/docs_check.py`, run in CI: fails on a broken link, a component or `Theme` input missing from the docs, or two languages that differ.
- `Theme.pill-edge` và `--cino-pill-edge`: màu viền của nút phụ. / `Theme.pill-edge` and `--cino-pill-edge`: the edge of a secondary button.

### Changed

- Viết lại tài liệu: README ngắn lại, mỗi việc một trang trong `docs/` (bắt đầu, component, giao diện, bố cục, cửa sổ Windows, thiết kế, build), tiếng Việt và tiếng Anh. Ảnh mới vẽ thẳng từ kit bằng `tools/docs_images.py`. Ghi chép của các bản cũ chuyển vào `docs/history/`. / Rewrote the docs: a shorter README and one page per task in `docs/` (getting started, components, theming, layouts, Windows, design, build), in Vietnamese and English. New pictures are drawn from the kit by `tools/docs_images.py`. Notes from old versions moved to `docs/history/`.

### Fixed

- Nút phụ (`PillButton` không `primary`, `cino-btn` trên web) có viền mảnh. Trước đây ở Cinder sáng, nền nút chỉ lệch nền cửa sổ 1,02:1 nên khó thấy. Ở chế độ tương phản cao, nút phụ không có viền nào, giờ có viền rõ. Liquid Glass không đổi. / A secondary button (`PillButton` without `primary`, `cino-btn` on the web) has a thin edge. In light Cinder its fill was only 1.02:1 against the window, so it was hard to see. In high contrast it had no edge at all and now has a clear one. Liquid Glass is unchanged.

## [0.15.3] - 2026-12-22

### Changed

- Trên Windows, "Tự động" và các cài đặt trợ năng (độ trong suốt, tương phản, cỡ chữ) đổi theo khi Windows báo có thay đổi, thay vì kit đọc lại mỗi 1 và 3 giây. App nằm ở khay ít bị đánh thức hơn. Vẫn có một lần đọc dự phòng mỗi 30 giây (`prefs::FALLBACK_POLL`). `bootstrap!`, `prefs::watch_os`, `prefs::watch_look` dùng như cũ, app không phải sửa gì. / On Windows, Auto and the accessibility settings (transparency, contrast, text size) follow when Windows announces a change, instead of being read again every 1 and 3 seconds. An app in the tray is woken less. A fallback read stays every 30 seconds (`prefs::FALLBACK_POLL`). `bootstrap!`, `prefs::watch_os` and `prefs::watch_look` are used as before; apps change nothing.
- `haptics` mượn `Context` của Android thay vì bọc nó như tham chiếu cục bộ. Cách rung không đổi. / `haptics` borrows the Android `Context` instead of wrapping it as a local reference. The feedback itself is the same.

## [0.15.2] - 2026-12-22

### Fixed

- `NumberBox` hiện đúng số khi app tự đổi `value` sau lần sửa đầu của người dùng, ví dụ nút "Khôi phục mặc định". Trước đây ô giữ số cũ, và rời ô thì số cũ ghi đè lại. Số đang gõ dở không bị mất. Nối bằng `value <=> ...`: nối một chiều `value: ...` vẫn mất sau lần sửa đầu. / `NumberBox` shows the right number when the app changes `value` itself after the user's first edit, such as "Restore defaults". It used to keep the old number, and leaving the box wrote that number back. A number being typed is not lost. Bind with `value <=> ...`: a one-way `value: ...` still ends at the first edit.

## [0.15.1] - 2026-12-22

### Added

- `web/email/`: 19 mẫu email theo giao diện của kit: đăng ký và hủy nhận, tin tức, ưu đãi, sau khi mua, khảo sát, tiếng Việt và tiếng Anh, bản HTML và bản chữ thuần, nền sáng và tối. Màu lấy từ `ui/theme.slint` qua `tools/web_email.py`; CI kiểm tra tương phản, nút hủy nhận và phần thông tin người gửi. Email mới viết bằng một file JSON ngắn (`--spec`), lỗi báo theo từng khối; trợ lý AI đọc `tools/skills/email-templates`. `--design` xuất trang để xem hoặc nhập vào Figma bằng Artifact to Figma, layer có tên và có biến màu sáng, tối. / `web/email/`: nineteen email templates in the kit's look: joining and leaving, news, offers, after buying, surveys, in Vietnamese and English, HTML and plain text, light and dark. Colours come from `ui/theme.slint` through `tools/web_email.py`; CI checks contrast, the opt-out and the sender details. A new mail is one short JSON file (`--spec`), with errors named by block; AI assistants read `tools/skills/email-templates`. `--design` writes pages to look at or to import into Figma with Artifact to Figma, with named layers and light and dark colour variables.

## [0.15.0] - 2026-12-22

Xem [UPGRADING](docs/UPGRADING.md) nếu app tạo `prefs::Appearance` bằng literal. / See [UPGRADING](docs/UPGRADING.en.md) if the app builds `prefs::Appearance` with a literal.

### Added

- Lựa chọn "Tự động" cho chế độ màu, ngôn ngữ và màu nhấn trong `AppearanceGroup`. Kit đọc giá trị của Windows và đổi theo trong khoảng 1 giây. `bootstrap!` tự nối; app tự nối thì dùng `prefs::os_look`, `prefs::watch_look` và `set_os_look!`. Không có giá trị của hệ thống thì các hàng giữ như cũ. / An "Auto" choice for colour mode, language and accent in `AppearanceGroup`. The kit reads Windows' values and follows a change within about a second. `bootstrap!` wires it; an app with its own wiring uses `prefs::os_look`, `prefs::watch_look` and `set_os_look!`. Without a system value the rows stay as they were.
- `AppearanceEvents.os-changed`: báo app khi hệ thống làm giá trị đổi, để đổi icon khay, nền cửa sổ và chuỗi bên Rust. `AppearanceGroup.auto-changed`: người dùng bật hoặc tắt "Tự động". / `AppearanceEvents.os-changed` tells the app that the system changed a value, for tray art, the window backdrop and Rust strings. `AppearanceGroup.auto-changed`: the user turned Auto on or off.
- `Segmented.icons`: icon đứng trước nhãn. / `Segmented.icons`: an icon before each label.
- `windows::windows_accent`, `windows::windows_is_vietnamese`.

### Changed

- Lần mở đầu (chưa có file appearance), `bootstrap!` để cả ba mục ở "Tự động". File cũ giữ nguyên lựa chọn đã lưu. / On the first start (no appearance file yet) `bootstrap!` puts all three on Auto. An older file keeps the saved choices.
- `prefs::Appearance` có thêm `auto_dark`, `auto_language`, `auto_accent`. / `prefs::Appearance` gains `auto_dark`, `auto_language`, `auto_accent`.

### Fixed

- `RadioRow` lề ngang 16px như `Row`, trước đây lệch 2px. / `RadioRow` has 16px side padding like `Row`; it was 2px off.
- Số phần trăm của hàng "Độ đục kính" không còn bị cắt ở cỡ chữ lớn. / The percentage in the "Glass opacity" row is no longer cut off at large text sizes.

## [0.14.3] - 2026-12-22

Thêm thuộc tính, không phá tương thích; mặc định giữ giao diện cũ trừ hai mục ở phần Changed. / New properties, no breaking change; the defaults keep today's look except for the two entries under Changed.

### Added

- `SidebarItem.badge`: số đếm ở cuối dòng; nhãn dài rút gọn trước số, trình đọc màn hình đọc "Đang tải, 3". / `SidebarItem.badge`: a count at the end of the row; a long label elides before it, screen readers read "Active, 3".
- `SidebarItem.has-focus` (chỉ đọc): dòng đang giữ focus bàn phím. / `SidebarItem.has-focus` (read-only): the row holds keyboard focus.
- `Badge.icon`: icon 12px đứng trước chữ, cùng màu chữ. / `Badge.icon`: a 12px icon before the text, in its colour.
- `StatTile`: `icon` cạnh nhãn, `note` là dòng nhạt dưới số, `value-color`, và ô nhỏ `dense` (nhãn ở trên, số 17px, cao dưới 79px ở cỡ chữ 100%). / `StatTile`: an `icon` beside the label, a muted `note` under the number, `value-color`, and a small `dense` tile (label on top, 17px number, under 79px tall at 100% text).
- `PageHeader.inset`: đặt `false` khi tiêu đề nằm trong cột đã có lề, để thẳng mép với thẻ bên dưới. / `PageHeader.inset`: set it to `false` inside a column with its own padding, so the title lines up with the cards below.
- `ProgressState.success` (màu `success-text`, đọc là "Xong") và `ProgressBar.bar-height` (mặc định 8px). / `ProgressState.success` (`success-text`, read as "Done") and `ProgressBar.bar-height` (8px by default).

### Changed

- `ProgressBar`: độ dài thanh chuyển động 200ms khi `value` đổi, tắt khi giảm chuyển động. / `ProgressBar`: the bar moves over 200ms when `value` changes, not under reduced motion.
- `Badge` trên Liquid Glass (sáng và tối): nền gần đặc, chữ giữ từ 4,5:1 trên mọi hình nền; `tools/contrast.py` kiểm tra điều này. / `Badge` on Liquid Glass (light and dark): a nearly solid fill, so the text stays at 4.5:1 or more over any wallpaper; `tools/contrast.py` gates it.

### Fixed

- `Slider` và `Switch` trên Liquid Glass: nút tròn chỉ còn một vòng viền, trước đây hai vòng chồng nhau và lệch nửa pixel. / `Slider` and `Switch` on Liquid Glass: the round thumb has one ring; two overlapped before, half a pixel apart.
- `SidebarItem` có `indicator: true`: viền focus không còn bị cắt mất khi đi bằng phím Tab. / `SidebarItem` with `indicator: true`: the focus ring is no longer clipped away when you move with Tab.

## [0.14.2] - 2026-12-22

Thêm component và thuộc tính, không phá tương thích. / New components and properties, no breaking change.

### Added

- Bố cục điện thoại và máy tính bảng (`ui/mobile.slint`), theo Material 3 Expressive và iOS 26: `MobileShell` (thanh tab dưới 600px, rail từ 600px, rail mở từ 840px, vùng an toàn, vuốt chuyển tab), `NavBar` (dính đáy hoặc viên nang nổi thu nhỏ khi cuộn xuống, nút tìm riêng, chấm/số trên icon, phím mũi tên), `NavRail` (96px / 220px, nút menu, FAB), `TopAppBar` và `MobilePage` (tiêu đề lớn gập lại khi cuộn, báo hướng cuộn), `FloatingToolbar` + `ToolbarButton`, `Fab`, `BottomSheet` (kéo thanh xuống, chạm nền mờ hoặc Esc để đóng), `MobileBreakpoints`. Gallery có trang "Di động" và cờ `--touch`. / Phone and tablet layouts (`ui/mobile.slint`), after Material 3 Expressive and iOS 26: `MobileShell` (tab bar under 600px, rail from 600px, open rail from 840px, safe area, swipe between tabs), `NavBar` (docked or a floating capsule that shrinks while the page scrolls down, separate search button, dot/count badges, arrow keys), `NavRail` (96px / 220px, menu button, FAB), `TopAppBar` and `MobilePage` (large title that folds on scroll, scroll direction), `FloatingToolbar` + `ToolbarButton`, `Fab`, `BottomSheet` (drag the grabber, tap the scrim or press Esc to close), `MobileBreakpoints`. The gallery has a "Mobile" page and a `--touch` flag.
- Phần còn lại cho app điện thoại (`ui/mobile-parts.slint`, `ui/mobile-pages.slint`): `BackScope` (nút Back của Android), `SubPage`, `ListDetail`, `SearchView`, `Onboarding`, `AuthPage`, `OtpField`, `NowBar`, `CardGrid`, `SwipeRow`, `Snackbar`, `FilterChips`, `ActionSheet`, `DatePicker`, `TimePicker`, `Calendar`. `MobilePage` có kéo để làm mới (`refreshable`, `refreshing`, `refresh`) và nút trên thanh tiêu đề (`actions`); `MobileShell`, `BottomSheet` có `keyboard` để tránh bàn phím ảo; `MobileShell.accessory` chừa chỗ cho `NowBar`. / The rest of a phone app (`ui/mobile-parts.slint`, `ui/mobile-pages.slint`): `BackScope` (Android's Back), `SubPage`, `ListDetail`, `SearchView`, `Onboarding`, `AuthPage`, `OtpField`, `NowBar`, `CardGrid`, `SwipeRow`, `Snackbar`, `FilterChips`, `ActionSheet`, `DatePicker`, `TimePicker`, `Calendar`. `MobilePage` gains pull to refresh (`refreshable`, `refreshing`, `refresh`) and title-bar buttons (`actions`); `MobileShell` and `BottomSheet` gain `keyboard` to clear the on-screen keyboard; `MobileShell.accessory` makes room for a `NowBar`.
- Rung khi chạm: global `Haptics` và `cino_ui::haptics::play` (feature `android`, cần quyền VIBRATE; nơi khác im lặng). / Touch feedback: the `Haptics` global and `cino_ui::haptics::play` (feature `android`, needs the VIBRATE permission; silent elsewhere).
- Mật độ chạm `Theme.touch`: control 44px, mục danh sách 48px, thanh 52px, dòng 56px; thắng `compact`. / Touch density `Theme.touch`: 44px controls, 48px list items, 52px bars, 56px rows; it wins over `compact`.
- App mẫu `examples/mobile` (`cino-ui-mobile`): chạy trên Android (`android_main`, NativeActivity, femtovg trên OpenGL ES) và xem thử trên máy tính; `--features render -- --render <thư mục>` vẽ các màn điện thoại và tablet. CI `android.yml` build APK (arm64 + x86_64). / Sample app `examples/mobile` (`cino-ui-mobile`): runs on Android (`android_main`, NativeActivity, femtovg on OpenGL ES) and as a desktop preview; `--features render -- --render <dir>` draws the phone and tablet screens. CI `android.yml` builds the APK (arm64 + x86_64).
- Web: `web/mobile.css` và `web/mobile.js` (không bắt buộc) cho web app điện thoại và PWA: thanh tab dưới đáy (dính đáy hoặc viên nang nổi thu nhỏ khi cuộn, tìm riêng), rail từ 600px, rail mở từ 840px, thanh tiêu đề lớn, danh sách 48px, FAB, thanh công cụ nổi, bottom sheet trên `<dialog>`, vùng an toàn, vuốt chuyển tab; ví dụ `examples/mobile.html` + `mobile.webmanifest`, icon PWA trong `web/brand/`. / Web: `web/mobile.css` and `web/mobile.js` (optional) for phone web apps and PWAs: bottom tab bar (docked or a floating capsule that shrinks on scroll, search apart), rail from 600px, open rail from 840px, large-title app bar, 48px lists, FAB, floating toolbar, bottom sheet on `<dialog>`, safe area, swipe between tabs; example `examples/mobile.html` + `mobile.webmanifest`, PWA icons in `web/brand/`.

- Web: `mobile.css` / `mobile.js` có thêm trang con, danh sách + chi tiết, tìm kiếm có lịch sử, giới thiệu lần đầu, ô mã một lần, thanh nhỏ, lưới thẻ, chip lọc, dòng vuốt, nhấn giữ, kéo làm mới, thông báo Hoàn tác, bảng lệnh; nút Back của trình duyệt đóng lớp trên cùng; tránh bàn phím ảo; `window.CinoMobile`. `web/sw.js`: service worker để web app mở được khi mất mạng. / Web: `mobile.css` / `mobile.js` gain sub-pages, list + detail, search with history, first-run pages, a one-time code, the mini bar, a card grid, filter chips, swipe rows, long press, pull to refresh, a message with Undo and action sheets; the browser's Back closes the top layer; the bars clear the on-screen keyboard; `window.CinoMobile`. `web/sw.js`: a service worker, so the web app opens without a network.

### Changed

- Rail mở (từ 840px): icon và chữ thẳng hàng, số đếm nằm ở cuối dòng thay vì đè lên chữ. / Open rail (from 840px): icons and labels line up, and the count sits at the end of the row instead of over the label.
- `web/app.js`: phím mũi tên bỏ qua tab đang ẩn. / `web/app.js`: arrow keys skip hidden tabs.

## [0.14.1] - 2026-12-21

Bản vá, không phá tương thích; chỉ thêm file web. / A patch release with no breaking change; it only adds web files.

### Added

- Web: khung trượt `cino-carousel` (`web/components.css`) với `web/carousel.js` (không bắt buộc): nút Trước/Sau và chấm chọn slide (vùng bấm 44px, icon của kit, phím mũi tên), tự chuyển tùy chọn có nút Tạm dừng, dừng khi rê chuột hay focus bên trong, tắt hẳn khi giảm chuyển động hoặc tab bị ẩn; tên đọc "2 trên 3: ..." và `aria-roledescription`, slide khuất là `inert`; vuốt trên điện thoại; không JS thì các slide xếp dọc. `examples/home.html` có ví dụ ba app. / Web: a `cino-carousel` showcase (`web/components.css`) with `web/carousel.js` (optional): Previous / Next buttons and dots (44px targets, kit icons, arrow keys), optional rotation with a Pause button that waits on hover or focus inside and never runs under reduced motion or in a hidden tab; "2 of 3: ..." names and `aria-roledescription`, slides out of view are `inert`; swipe on touch screens; without JavaScript the slides stack. `examples/home.html` shows three apps.
- Web: nút giao diện ba chế độ Tự động / Sáng / Tối bằng icon của kit (`data-cino-theme-cycle` trong `theme.js`), icon đúng ngay lần vẽ đầu, `aria-label` và tooltip báo chế độ, Tự động xoá lựa chọn đã lưu; `data-key` đổi khóa lưu, `CinoTheme.get/set/onChange` cho site tự đồng bộ (ví dụ cookie). Nút ngôn ngữ dạng thẻ `cino-lang--tag` ("EN"/"VIE", 44px). / Web: a three-mode Auto / Light / Dark theme button with kit icons (`data-cino-theme-cycle` in `theme.js`), the right icon from the first paint, `aria-label` and tooltip name the mode, Auto clears the saved choice; `data-key` sets the storage key, `CinoTheme.get/set/onChange` let a site sync it (a cookie, say). A `cino-lang--tag` language button ("EN"/"VIE", 44px).
- Web: logo Cino trong `web/brand/` (bản cho nền tối và nền sáng, cắt sát ô cho header); mọi trang ví dụ dùng cặp logo này theo theme thay cho chữ C tạm. / Web: the Cino logo in `web/brand/` (for dark and light backgrounds, cropped to the tile for headers); every example page uses the pair, following the theme, instead of the placeholder C.

## [0.14.0] - 2026-12-20

Số giữa tăng vì `prefs::Appearance` có trường mới; mật độ gọn mặc định tắt nên giao diện app không đổi. / The middle number goes up because `prefs::Appearance` has a new field; the compact density is off by default, so apps look the same.

### Added

- Mật độ gọn (giai đoạn F): `Theme.compact` lấy 4px khỏi mọi chiều cao cố định của control, mục và thanh: nút, ô nhập, ô chọn 28px, mục sidebar, danh sách, dòng bảng 32px, SelectorBar, CommandBar 36px, dòng cài đặt 44px. Không thấp hơn ngưỡng 28px của vùng bấm; cỡ chữ không đổi và cỡ chữ hệ thống vẫn làm control cao thêm. Token `Theme.h-control`, `h-item`, `h-bar`, `density-cut` cho component của app. `AppearanceGroup.show-density` thêm dòng "Mật độ gọn"; `bootstrap!` lưu `compact`. Gallery: dòng ở trang Giao diện, `--compact` và `GALLERY_COMPACT=1`, `--render ... --compact`. / Compact density (phase F): `Theme.compact` takes 4px off every fixed control, item and bar height: buttons, fields, combo boxes 28px, sidebar items, list items, table rows 32px, SelectorBar, CommandBar 36px, settings rows 44px. Never below the 28px hit-target floor; text sizes stay and the system text size still grows controls. Tokens `Theme.h-control`, `h-item`, `h-bar`, `density-cut` for an app's own components. `AppearanceGroup.show-density` adds a "Compact density" row; `bootstrap!` saves `compact`. Gallery: a row on the Appearance page, `--compact` and `GALLERY_COMPACT=1`, `--render ... --compact`.

### Changed

- `prefs::Appearance` có trường `compact` (file appearance thêm dòng `compact = false`; file cũ vẫn đọc được). / `prefs::Appearance` has a `compact` field (the appearance file gains `compact = false`; old files still load).

## [0.13.1] - 2026-12-20

Bản vá, không phá tương thích; chỉ thêm file web. / A patch release with no breaking change; it only adds web files.

### Added

- `web/app.css`: màn hình app chạy trong trình duyệt hoặc panel plugin, dùng cùng token với kit Slint. Bố cục 7 (`cino-compact`), 5 (`cino-split`, `cino-side-pane`, nổi lên dưới 1008px) và 4 (`cino-selector-bar`, `cino-segmented`), `cino-action-bar`, và các điều khiển nút, ô nhập, ô chọn, ô số, công tắc, nhóm, thông báo, vùng thả file, mục mở rộng, chip, chấm màu; mật độ chuẩn (32px) hoặc `cino-dense` (28px). `web/app.js` (không bắt buộc): phím mũi tên giữa các tab, nút chọn, mở/đóng bảng bên bằng Esc và trả focus. Ví dụ `web/examples/compact.html` (376x454) và `split.html` (880x616). / `web/app.css`: app screens in a browser or a plugin panel, from the same tokens as the Slint kit. Layouts 7 (`cino-compact`), 5 (`cino-split`, `cino-side-pane`, floating below 1008px) and 4 (`cino-selector-bar`, `cino-segmented`), `cino-action-bar`, and controls: button, field, select, number, switch, group, notice, drop zone, disclosure, chip, swatch; standard density (32px) or `cino-dense` (28px). `web/app.js` (optional): arrow keys between tabs, segmented buttons, opening and closing the side pane with Esc and focus return. Examples `web/examples/compact.html` (376x454) and `split.html` (880x616).

## [0.13.0] - 2026-12-20

Không cần sửa code: app đang ở 0.12.x chỉ đổi số phiên bản. Số giữa tăng vì `Page` nay hiện lên có chuyển động (tắt bằng `entrance: false`) và các đường cong chuyển động đổi. / No code change needed: apps on 0.12.x only change the version number. The middle number goes up because `Page` now animates in (turn it off with `entrance: false`) and the motion curves change.

### Added

- `DataTable` (`ui/table.slint`) với `TableColumn` và `SortOrder`: bảng chữ có hàng tiêu đề; cột rộng cố định hoặc chia phần còn lại, `end` căn phải cho số và ngày; bấm tiêu đề gọi `sort-requested(cột, thứ tự)` để app tự sắp xếp dữ liệu rồi đặt `sort-column`, `sort-order`; dòng hiện tại có thanh chọn Fluent, Lên/Xuống, Page Up/Down, Home/End, Enter hoặc bấm đúp gọi `row-activated`; `empty-text` khi không có dòng; vai trò `table` và tên đọc cho từng dòng. Mỗi dòng vẽ bằng `Rectangle` thường để danh sách dài vẫn nhẹ. / `DataTable` (`ui/table.slint`) with `TableColumn` and `SortOrder`: a text table under a header; columns are fixed width or share the rest, `end` right-aligns numbers and dates; a header click calls `sort-requested(column, order)` so the app sorts its data and sets `sort-column`, `sort-order`; the current row has the Fluent selection pill, Up/Down, Page Up/Down, Home/End, Enter or a double click calls `row-activated`; `empty-text` when there are no rows; a `table` role and a name for every row. Rows are plain `Rectangle`s so long lists stay light.
- Chuyển động mượt hơn: `Motion.enter` (200 ms) và `Motion.rise` (8px) cho phần tử hiện ra; global mới `Curves` với `decelerate`, `standard`, `accelerate` (đường cong Fluent 2). `Page`, `Dialog`, `ListSheet` mờ dần và trượt lên khi hiện; `ContextMenu` và `Toast` mờ dần; `Expander` mở và gập trơn; thanh chỉ báo của `SidebarItem` mọc ra từ giữa. Mọi hiệu ứng có sẵn của kit dùng `Curves` thay cho số viết cứng, và các đổi màu trước đây chạy tuyến tính nay có đường cong. Slint 1.19 đã tự tắt hoạt ảnh khi Windows bật giảm chuyển động. / Smoother motion: `Motion.enter` (200 ms) and `Motion.rise` (8px) for things that appear; a new `Curves` global with `decelerate`, `standard`, `accelerate` (Fluent 2 curves). `Page`, `Dialog`, `ListSheet` fade and rise in; `ContextMenu` and `Toast` fade; `Expander` opens and folds smoothly; the `SidebarItem` indicator grows from the middle. Every existing kit animation uses `Curves` instead of literal numbers, and colour changes that ran linear now have a curve. Slint 1.19 already turns animations off when Windows asks for reduced motion.
- `cino_ui::render` (feature `render`): vẽ màn hình của app ra PNG không cần cửa sổ hay màn hình (renderer software của Slint), chạy được trên máy Linux của CI. `VARIANTS` cho bốn bản sáng/tối × vi/en, tên file `<màn-hình>-<light|dark>-<vi|en>.png`, kèm `<png>.json` ghi commit, phiên bản app và kit, cỡ, tỉ lệ, sha256. Gallery: `--render <thư mục> [--pages ...]`. / `cino_ui::render` (feature `render`): draws an app's screens to PNG with no window and no display (Slint's software renderer), so it runs on a Linux CI runner. `VARIANTS` gives the four light/dark x vi/en shots, files are named `<screen>-<light|dark>-<vi|en>.png`, each with a `<png>.json` holding the commit, the app and kit versions, size, scale and sha256. Gallery: `--render <dir> [--pages ...]`.
- Web: `web/icons/` có icon của kit dạng SVG theo `currentColor` (122 icon `Fluent`, nét của icon kính, `sprite.svg`, icon app `cino-ui.svg`), sinh bằng `tools/web_icons.py`, CI kiểm; lớp `cino-icon`. Cặp ảnh sáng/tối `cino-themed` (`cino-on-dark`, `cino-on-light`) theo `data-theme` lẫn hệ thống, một tên đọc, ảnh ẩn chỉ tải khi cần. / Web: `web/icons/` holds the kit's icons as SVG in `currentColor` (122 `Fluent` icons, the glass icons' line art, `sprite.svg`, the `cino-ui.svg` app icon), generated by `tools/web_icons.py` and checked in CI; a `cino-icon` class. A `cino-themed` light/dark image pair (`cino-on-dark`, `cino-on-light`) that follows `data-theme` and the system, with one spoken name, and the hidden image loads only when needed.
- Icon `Fluent` mới: `forward`, `language`, `external` (và bản `-filled`). / New `Fluent` icons: `forward`, `language`, `external` (and their `-filled` twins).
- `tools/upgrade_check.py` báo lỗi khi một file import cùng một tên từ `@cino-ui` và `std-widgets.slint`, hoặc vừa import vừa tự định nghĩa, và gợi ý component app tự viết mà kit đã có. / `tools/upgrade_check.py` reports a file that imports the same name from `@cino-ui` and `std-widgets.slint`, or imports a name it also defines, and points out the app's own components the kit already has.

### Changed

- Icon Cino UI mới: ba lớp kính chồng lên nhau trên ô Cinder (`assets/logo/cino-ui.svg`, `assets/cino-ui-icon.png`, `.ico`). / New Cino UI icon: three stacked glass panes on a Cinder tile (`assets/logo/cino-ui.svg`, `assets/cino-ui-icon.png`, `.ico`).

## [0.12.1] - 2026-12-20

Bản vá, không phá tương thích. / A patch release with no breaking change.

### Fixed

- Icon Liquid Glass kiểu Nét và Trong không còn răng cưa: nét icon vẽ từ SVG một màu (`ui/glyphs/line/`, sinh bằng `tools/line_svg.py` từ `parts`, CI kiểm) qua `Image.colorize`, resvg dựng ở đúng cỡ hiển thị nên mịn trên FemtoVG ở mọi tỉ lệ, thay cho `Path` chỉ có một pixel chuyển màu. Nét đậm hơn (1.8 trên lưới 24). / Liquid Glass icons in the Line and Clear styles no longer step: the outline is a one-colour SVG (`ui/glyphs/line/`, written by `tools/line_svg.py` from `parts`, checked in CI) tinted through `Image.colorize`, which resvg rasterises at the shown size, so it stays smooth on FemtoVG at every scale, instead of a `Path` with a one-pixel edge ramp. Strokes are heavier (1.8 on the 24 grid).
- Kiểu Trong: nét icon dùng màu mực đặc (trước là 86%) và lớp bóng kính nằm dưới icon thay vì phủ lên, nên icon trên ô kính sáng đạt tương phản. / Clear style: the outline uses solid ink (was 86%) and the glass sheen sits under the glyph instead of over it, so icons on light glass tiles have proper contrast.
- Gallery trên Windows không còn tràn stack khi mở (binary gallery xin stack 8 MB). / The gallery no longer overflows its stack on Windows at start (the gallery binary asks for an 8 MB stack).

### Added

- `IconData.line`, `IconData.line-fill`: ảnh nét một màu và nền duotone cho icon có `parts`. Icon riêng của app không có hai trường này vẫn vẽ bằng `parts` như cũ. / `IconData.line`, `IconData.line-fill`: the one-colour outline and duotone backdrop for an icon with `parts`. An app's own icons without them still draw from `parts` as before.
- Gallery: `--glass` và `--icon-style line|clear|color` khi chụp; workflow `Gallery screenshots` chụp bộ ảnh gallery trên máy Windows của GitHub Actions. / Gallery: `--glass` and `--icon-style line|clear|color` for captures; a `Gallery screenshots` workflow takes the gallery set on a GitHub Actions Windows runner.

## [0.12.0] - 2026-12-20

Thêm mới, không phá tương thích: app đang ở 0.11.x chỉ cần đổi số phiên bản (xem docs/UPGRADING.md nếu app có component trùng tên). / Additions only, no breaking change: apps on 0.11.x only change the version number (see docs/UPGRADING.md if the app has components with the same names).

### Added

- Thành phần giai đoạn D trong `ui/controls.slint`: `Checkbox` (có `indeterminate`), `ComboBox` (Lên/Xuống đổi ngay khi đóng, Alt+Xuống/F4/Enter/Space mở danh sách), `SearchBox` (Esc xoá chữ, nút xoá), `NumberBox` (bước, Page Up/Down, kẹp trong khoảng, `unit`), `TooltipBubble` (hình gợi ý của kit cho phần tử `Tooltip` của Slint), `Expander`, `SelectorBar` (tab trên cùng, cuộn ngang khi hẹp), `Breadcrumb`, `CommandBar` + `CommandButton` + `CommandSeparator`, `EmptyState`, `Skeleton` (dừng nhấp nháy khi giảm chuyển động), `Avatar`. Mỗi cái có vai trò và tên cho trình đọc màn hình, vòng focus của kit và cao theo cỡ chữ. / Phase D components in `ui/controls.slint`: `Checkbox` (with `indeterminate`), `ComboBox` (Up/Down change it while closed, Alt+Down/F4/Enter/Space open the list), `SearchBox` (Esc clears, clear button), `NumberBox` (steps, Page Up/Down, clamped to its range, `unit`), `TooltipBubble` (the kit's look for Slint's `Tooltip` element), `Expander`, `SelectorBar` (top tabs, scroll sideways when narrow), `Breadcrumb`, `CommandBar` + `CommandButton` + `CommandSeparator`, `EmptyState`, `Skeleton` (stops pulsing under reduced motion), `Avatar`. Each has a screen-reader role and name, the kit's focus ring, and grows with the text size.
- Bốn bố cục còn lại trong `docs/layouts.md`: tab trên cùng, nội dung và bảng thuộc tính, trình hướng dẫn, tiện ích gọn; khối dựng mới trong `ui/layouts.slint`: `SidePane` (nằm cạnh nội dung từ 1008px, nổi lên khi hẹp), `WizardSteps`, `ActionBar`, `CompactShell`. Gallery có trang **Nhập liệu** và bốn bản chạy mới ở trang **Bố cục**. / The four remaining layouts in `docs/layouts.md`: top tabs, content and property pane, wizard, compact utility; new blocks in `ui/layouts.slint`: `SidePane` (beside the content from 1008px, floating when narrower), `WizardSteps`, `ActionBar`, `CompactShell`. The gallery has an **Inputs** page and four new demos on the **Layouts** page.
- Web: `web/components.css` (khung trang, nút, nhãn, header có điều hướng và nút đổi theme/ngôn ngữ, footer, hero, thẻ và lưới 3/2/1 cột, trang chi tiết app, trang văn bản, 404; điểm ngắt 641/1008px, mọi đích bấm tối thiểu 44px, chế độ tương phản Windows), `web/theme.js` tuỳ chọn (nút sáng/tối nhớ lựa chọn), và bốn trang mẫu `web/examples/`. / Web: `web/components.css` (page column, buttons, badge, header with navigation and theme/language toggles, footer, hero, card and 3/2/1 card grid, app detail page, text page, 404; 641/1008px breakpoints, every target at least 44px, Windows contrast themes), optional `web/theme.js` (a light/dark button that remembers the choice), and four example pages in `web/examples/`.
- Gallery: `--gallery --out` chụp bằng renderer khi không ở Windows (hoặc với `--snapshot`), `--page inputs`. / Gallery: `--gallery --out` takes the renderer's picture off Windows (or with `--snapshot`), `--page inputs`.

## [0.11.3] - 2026-12-20

Bản vá, không đổi gì phía Slint hay Rust: thêm thư mục `web/` cho trang web. / A patch release with no Slint or Rust change: adds a `web/` folder for web pages.

### Added

- `web/tokens.css`: màu Cinder (tối, sáng), khoảng cách, bo góc, thang chữ dưới dạng biến `--cino-*`, sinh từ `ui/theme.slint` bằng `tools/web_tokens.py` nên luôn khớp màu kit vẽ; chọn theme bằng `data-theme`, không có thì theo hệ thống; `data-accent` cho bốn màu nhấn tuyển chọn còn lại (token suy ra giữ chuẩn WCAG AA như kit); `forced-colors` dùng màu hệ thống. CI kiểm file không bị cũ. / `web/tokens.css`: Cinder colours (dark, light), spacing, radii and the type ramp as `--cino-*` custom properties, generated from `ui/theme.slint` by `tools/web_tokens.py`, so they always match what the kit draws; `data-theme` picks the theme, else the system's; `data-accent` gives the other four curated accents (derived tokens keep WCAG AA as in the kit); `forced-colors` uses system colours. CI checks the file is not stale.
- `web/fonts.css` và `web/fonts/`: Inter và Be Vietnam Pro 400/500/600/700 dạng WOFF2, cùng bộ ký tự Latin + tiếng Việt như font kit nhúng, tự host (`tools/web_fonts.py`). / `web/fonts.css` and `web/fonts/`: Inter and Be Vietnam Pro 400/500/600/700 as WOFF2, the same Latin + Vietnamese cut as the kit's fonts, self-hosted (`tools/web_fonts.py`).
- `web/base.css`: chữ trang, liên kết, vòng focus của kit (chỉ khi dùng bàn phím), skip link `.cino-skip-link`, `prefers-reduced-motion`, `data-font="be-vietnam-pro"`. Hướng dẫn ở `web/README.md`, trang thử `web/demo.html`. Layout và component web để 0.12. / `web/base.css`: page text, links, the kit's focus ring (keyboard only), a `.cino-skip-link`, `prefers-reduced-motion`, `data-font="be-vietnam-pro"`. Guide in `web/README.md`, try-out page `web/demo.html`. Web layouts and components are planned for 0.12.

## [0.11.2] - 2026-12-20

Bản vá, không phá tương thích: app đang ở 0.11.1 chỉ cần đổi số phiên bản. / A patch release with no breaking change: apps on 0.11.1 only change the version number.

### Added

- `Dialog` và `ListSheet` trả focus về control đã mở chúng khi đóng (WCAG 2.4.3), app không phải tự gọi nữa. Áp dụng cho `PillButton`, `ValueRow`, `LinkRow`, `LinkText`. Một câu trả lời giữ hộp thoại mở (ví dụ `busy` khi đang tải bản cập nhật) thì focus vẫn ở trong hộp thoại. Thuộc tính mới `Dialog.return-focus` và `ListSheet.return-focus` (mặc định `true`, đặt `false` nếu app tự chuyển focus), `returns-focus` trên bốn control kia, global `FocusReturn`, và `FocusRing.returns-focus`, `note()`, `restore` cho control app tự viết.
- `Dialog` and `ListSheet` give the focus back to the control that opened them when they close (WCAG 2.4.3), so apps no longer have to. Works for `PillButton`, `ValueRow`, `LinkRow`, `LinkText`. An answer that keeps the dialog open (say `busy` while an update downloads) keeps the focus inside. New `Dialog.return-focus` and `ListSheet.return-focus` (default `true`, set `false` when the app moves the focus itself), `returns-focus` on those four controls, the `FocusReturn` global, and `FocusRing.returns-focus`, `note()`, `restore` for an app's own controls.
- Icon khay: chấm cập nhật kiểu Windows 11. `Frame::render_badged(look, taskbar, badge)` với `tray::Badge::Dot { fill }` vẽ chấm tròn có mũi tên trắng ở góc trên phải, khoét khe trong suốt quanh chấm nên tách khỏi icon trên thanh tác vụ sáng lẫn tối; `tray::DOT_BLUE` (`#0f6cbd`, xanh Fluent) là màu thường dùng; `tray::paint_update_dot` dùng riêng được. `render_on` giữ mũi tên xanh lá (`Badge::Arrow`), ra đúng từng byte như trước. Lấy từ bản UDM tự vẽ để các app dùng chung một hàm.
- Tray icon: a Windows 11 style update dot. `Frame::render_badged(look, taskbar, badge)` with `tray::Badge::Dot { fill }` paints a solid dot with a white up arrow at the top right, cut out of the icon by a transparent gap so it stands off the tile on light and dark taskbars; `tray::DOT_BLUE` (`#0f6cbd`, Fluent blue) is the usual fill; `tray::paint_update_dot` is public on its own. `render_on` keeps the green arrow (`Badge::Arrow`), byte for byte as before. Taken from the dot UDM drew itself, so the apps share one function.
- `TextField.label`: tên cho trình đọc màn hình, để trống thì dùng `placeholder` như trước. / `TextField.label`: the screen-reader name; left empty, the `placeholder` names the field as before.
- Token `Theme.glass-style-opacity`: độ đục khởi đầu của từng preset kính (0.45, 0.20, 0.05), `AppearanceGroup` dùng nó thay cho số viết cứng. / Token `Theme.glass-style-opacity`: each glass preset's starting opacity (0.45, 0.20, 0.05), which `AppearanceGroup` now uses instead of hard-coded numbers.

### Changed

- Tên preset kính và kiểu icon đi qua `Lang`: tiếng Việt là "Thường", "Trong", "Pha lê" và "Nét", "Trong", "Màu"; tiếng Anh giữ "Regular", "Clear", "Crystal" và "Line", "Clear", "Color". Chỉ số `glass-style`, `glass-icon-style` và file lưu không đổi. / Glass preset and icon style names go through `Lang`: Vietnamese "Thường", "Trong", "Pha lê" and "Nét", "Trong", "Màu"; English keeps "Regular", "Clear", "Crystal" and "Line", "Clear", "Color". The `glass-style` and `glass-icon-style` indexes and the saved file are unchanged.
- Nút mặc định của `Dialog` đi qua `Lang`: "Đồng ý" / "OK". / The default `Dialog` button goes through `Lang`: "Đồng ý" / "OK".
- `Swatch` lớn lên 28px (trước 26px), bằng cỡ chạm tối thiểu của kit; `AccentPicker` thu khoảng cách còn 8px nên hàng màu gần như giữ bề rộng. / `Swatch` grows to 28px (was 26px), the kit's minimum target size; `AccentPicker` spacing drops to 8px, so the row keeps about the same width.

### Fixed

- `ThemeSwitch` không còn cắt chữ "Sáng" / "Tối" ở cỡ chữ Windows lớn (đến 225%): công tắc rộng ra theo nhãn dài hơn. Ở 100% vẫn rộng 100px. / `ThemeSwitch` no longer clips "Light" / "Dark" at large Windows text sizes (up to 225%): it widens to fit the longer label, and stays 100px wide at 100%.
- Icon Liquid Glass không còn thành chấm đặc ở theme tương phản cao: lớp nền duotone (`IconPalette.glass-fill`) bỏ đi, chỉ còn nét viền một màu; icon vừa có ảnh màu vừa có nét vector (`settings`, `pack-*`, `lists`...) vẽ bằng nét vector thay vì tô ảnh thành một khối. / Liquid Glass icons no longer turn into solid blobs in a contrast theme: the duotone backdrop (`IconPalette.glass-fill`) is dropped there, leaving the one-colour outline, and icons that have both a colour asset and vector parts (`settings`, `pack-*`, `lists`...) draw the vector outline instead of tinting the asset into one shape.
- `TextField` nhận được tên riêng cho trình đọc màn hình: trước đây app không đặt được `accessible-label` (Slint báo lỗi vì gốc component không có vai trò), nay dùng `label`. / `TextField` can take its own screen-reader name: apps could not set `accessible-label` on it (Slint refuses it on a component whose root has no role); `label` does it now.

### Docs

- `docs/DESIGN.md` ghi đúng `glass-opacity` mặc định 0.45 (trước ghi 0.35) và tên preset mới. / `docs/DESIGN.md` gives the right `glass-opacity` default, 0.45 (it said 0.35), and the new preset names.
- README (VI/EN): bảng cỡ chữ theo thang Fluent 2 của 0.11.0 (thêm `fs-title-large`, `fs-subtitle`), `Theme` có 13 đầu vào (thêm `font`), đếm lại SVG glyph; mô tả crate trên docs.rs ghi "UDM và Yeager". / README (VI/EN): the type table follows the 0.11.0 Fluent 2 ramp (adds `fs-title-large`, `fs-subtitle`), `Theme` has 13 inputs (adds `font`), SVG glyph count corrected; the docs.rs crate summary says "UDM and Yeager".
- `NOTICE.md`: ghi rõ cino-ui là source-available (không phải open source theo OSI); câu về bản MIT 0.1.0 chuyển sang thì quá khứ có ngày và nói rõ tag đó nay tải được công khai; thêm đoạn tương ứng ở phần tiếng Việt; thêm cách xin phép dùng thương mại (issue hoặc qua GitHub, phép bằng văn bản ghi rõ sản phẩm). Giấy phép không đổi. / `NOTICE.md`: states that cino-ui is source-available (not open source in the OSI sense); the 0.1.0 MIT sentence is now past tense with its date and says that tag is now publicly downloadable; the Vietnamese part gains the same paragraph; it says how to ask for commercial permission (an issue or GitHub, a written permission naming the product). The license itself is unchanged.

### Removed

- 42 ảnh bằng chứng 0.2.0 (`docs/screenshots/0.2.0-rc1/`, `docs/screenshots/0.2.0-backends/`, khoảng 188 MB, hơn 90% dung lượng checkout) rời khỏi cây; vẫn còn trong lịch sử (tag `v0.11.1` trở về trước). `MANIFEST.md` của bộ hai backend giữ lại. Crate không đổi vì `include` vốn đã bỏ `docs/`. / The 42 0.2.0 evidence screenshots (about 188 MB, over 90% of a checkout) leave the tree; they stay in history (tag `v0.11.1` and earlier). The two-backend `MANIFEST.md` stays. The crate is unchanged, as `include` already left `docs/` out.

## [0.11.1] - 2026-12-20

Bản vá, không phá tương thích: app đang ở 0.11.0 chỉ cần đổi số phiên bản. / A patch release with no breaking change: apps on 0.11.0 only change the version number.

### Added

- `SmoothRect.rim-stops` (struct mới `RimGradient`: `angle`, `c0`, `c1`/`p1`, `c2`/`p2`, `c3`): viền gradient cho bằng điểm dừng màu, nên `SmoothRect` vẽ được viền mịn. Góc là vòng mịn một màu lấy mẫu trên cung (ba màu mỗi góc trên hình nhỏ, nơi gradient đổi nhanh), cạnh thẳng giữ đúng màu gradient và vẽ theo từng hàng pixel thiết bị nên không dày lên hay mỏng đi theo tỉ lệ màn hình. `rim` kiểu brush cũ vẫn chạy như trước.
- `SmoothRect.rim-stops` (new struct `RimGradient`: `angle`, `c0`, `c1`/`p1`, `c2`/`p2`, `c3`): a gradient rim given as colour stops, so `SmoothRect` can draw it smooth. Corners are smooth one-colour rings sampled on the arc (three tones per corner on small shapes, where the gradient turns quickly); straight sides keep the gradient's exact colours and are drawn one device-pixel row at a time, so they never come out thicker or thinner at any display scale. The older `rim` brush works as before.
- Token `Theme.glass-border-stops`, `card-border-stops`, `glass-control-rim-stops`, `glass-pill-border-stops`, `switch-off-border-stops`, `toast-border-stops`, `glass-ambient-ring-stops`: các viền sáng sẵn có dưới dạng điểm dừng màu (cùng màu, cùng vị trí). / The existing lit edges as colour stops (same colours, same positions).

### Fixed

- Viền sáng Liquid Glass (thẻ, hộp thoại, toast, nút, công tắc, Segmented, thanh trượt) và viền thẻ Cinder không còn răng cưa ở góc trên FemtoVG 125-200%: control của kit chuyển sang `rim-stops`. / Liquid Glass lit rims (cards, dialogs, toasts, buttons, switches, Segmented, sliders) and Cinder card edges no longer step at the corners on FemtoVG at 125-200%: the kit's controls now use `rim-stops`.
- `SmoothRect` có đổ bóng và nền trong suốt (nút kính, hộp thoại, mục chọn Segmented...) nay vẽ nền bằng các mảnh mịn như mọi bề mặt khác. Bóng vẫn đến từ một hình chữ nhật bo góc cùng màu nền, nhưng hình đó nằm ngoài vùng cắt nên chỉ bóng của nó hiện ra, đúng chỗ và đúng độ đậm như trước. / A `SmoothRect` with a shadow and a translucent fill (glass buttons, dialogs, the Segmented selection...) now paints its fill with the smooth pieces like every other surface. The shadow still comes from a rounded rectangle in the fill colour, but that rectangle sits outside a clip, so only its shadow shows, in the same place and at the same strength as before.

- Icon khay trên thanh tác vụ sáng (`tray::lighten_tile`) không còn vệt ngang mờ: màu nền tối gốc nay là một đường thẳng khớp theo chiều cao qua mọi pixel nền, thay vì trung bình từng hàng (hàng nằm dưới logo hay dọc viền có ít hoặc không có pixel nền nên lệch màu). / The tray icon on a light taskbar (`tray::lighten_tile`) no longer shows faint horizontal lines: the original dark tile is now a straight-line fit down the icon through every tile pixel, instead of a mean per row (rows under the logo or along the rim had few or no tile pixels and came out off).

### Ghi chú / Notes

- Một bề mặt có viền mịn dùng nhiều hình chữ nhật hơn: khoảng 20 (bề mặt lớn) đến 30 (control nhỏ, ở 150%) thay vì 11. Viền chỉ có ở Liquid Glass và thẻ, nên Cinder gần như không đổi. / A surface with a smooth rim uses more rectangles: about 20 (large surfaces) to 30 (small controls, at 150%) instead of 11. Rims exist only in Liquid Glass and on cards, so Cinder is nearly unchanged.
- Vẫn vẽ bằng path, chưa mịn: vòng cung `RingProgress`, icon, viền trong và lớp bóng sáng của `GlassSurface`, góc cửa sổ khi DWM không bo. / Still drawn as paths, not smoothed: the `RingProgress` arc, icons, the inner rim and sheen of `GlassSurface`, window corners when DWM does not round them.

## [0.11.0] - 2026-12-19

Bản này phá tương thích; xem [docs/UPGRADING.md](docs/UPGRADING.md) và chạy `python tools/upgrade_check.py <thư mục app>` trước khi nâng. This release breaks compatibility; see [docs/UPGRADING.en.md](docs/UPGRADING.en.md) and run `python tools/upgrade_check.py <app folder>` before upgrading.

### Phá tương thích / Breaking

- `GlassSurface.fill` nay là `color`, không còn `brush`: gradient phải đổi thành một màu. / `GlassSurface.fill` is now a `color`, not a `brush`: a gradient has to become one colour.
- Nền và viền của `GlassSurface`, `StatTile`, `Dialog`, `ListSheet`, `DialogFrame`, `ContextMenu`, `Toast`, `NoticeStrip`, `CountdownPill` do `SmoothRect` bên trong vẽ: bỏ `background` và `border-*` app tự đặt. / Their fill and border are painted by an inner `SmoothRect`: remove any `background` and `border-*` the app sets on them.
- Global `Icons` đổi tên thành `Cino` (icon Fluent là `Fluent`), tên từng icon giữ nguyên. / The `Icons` global is renamed `Cino` (Fluent icons are `Fluent`), icon names unchanged.
- Thang chữ theo Fluent 2: một số `Theme.fs-*` đổi cỡ (`fs-display` 28, `fs-page` 20, `fs-heading` 14...). / Fluent 2 type ramp: some `Theme.fs-*` sizes change (`fs-display` 28, `fs-page` 20, `fs-heading` 14...).
- Bốn đầu vào `Theme` mới: `high-contrast`, `contrast-colors`, `text-scale`, `font`. / Four new `Theme` inputs: `high-contrast`, `contrast-colors`, `text-scale`, `font`.
- Control của kit dùng icon Fluent một màu thay cho ký tự chữ và ảnh màu. / Kit controls use one-colour Fluent icons instead of text characters and colour art.

### Added

- `SmoothRect` (`ui/smooth.slint`): hình tròn, viên thuốc hoặc chữ nhật bo góc có mép mịn trên mọi renderer. Mép được vẽ bằng điểm dừng gradient tính theo từng pixel trên các hình chữ nhật thẳng, thay vì đường path, nên dốc khử răng cưa luôn rộng một pixel thiết bị ở FemtoVG, Skia lẫn software, ở mọi tỉ lệ màn hình. Thuộc tính: `fill`, `stroke`, `stroke-width`, `rim`, `rim-width`, `radius`, `shadow-blur`, `shadow-offset-x`, `shadow-offset-y`, `shadow-color`.
- `SmoothRect` (`ui/smooth.slint`): a circle, pill or rounded rectangle with a smooth edge on every renderer. The edge is drawn with gradient stops, evaluated per pixel over plain axis-aligned rectangles, instead of a path, so the anti-aliasing ramp is one device pixel wide on FemtoVG, Skia and software alike, at any display scale. Properties: `fill`, `stroke`, `stroke-width`, `rim`, `rim-width`, `radius`, `shadow-blur`, `shadow-offset-x`, `shadow-offset-y`, `shadow-color`.
- Token `Theme.toast-edge`: màu viền đặc của `Toast` ở Cinder (`toast-border` nay dùng nó).
- Token `Theme.toast-edge`: the solid `Toast` border colour in Cinder (`toast-border` now uses it).
- Token suy ra `Theme.accent-fill`, `Theme.accent-text`, `Theme.knob-on`, `Theme.slider-thumb`: màu nhấn cho nền, cho chữ, núm công tắc bật và núm thanh trượt, giữ sắc của `accent` và dời độ sáng Oklch vào dải đạt WCAG AA (cách của WinUI: chế độ sáng nền sẫm chữ trắng, chế độ tối nền sáng chữ đen). Áp dụng cho mọi màu nhấn, kể cả màu app tự đặt.
- Derived tokens `Theme.accent-fill`, `Theme.accent-text`, `Theme.knob-on`, `Theme.slider-thumb`: the accent for fills, for text, the on-switch knob and the slider thumb. They keep the `accent` hue and move its Oklch lightness into the WCAG AA band (the WinUI way: a deeper fill under white text in light mode, a lighter fill under black text in dark mode), for any accent, an app's own included.
- `tools/contrast.py`: kiểm thêm chữ trên nền nhấn, chữ màu nhấn, chữ trạng thái, badge, núm, chấm thanh trượt, thanh tiến độ và vòng focus cho năm màu tuyển chọn ở Cinder, Cinder trên Mica, giảm trong suốt và Liquid Glass có Nền mờ; quét mọi sắc độ Oklch làm màu nhấn. Bộ đánh giá hiểu `to-oklch()` và `oklch()`.
- `tools/contrast.py`: new gates for text on the accent, accent text, status text, badges, knobs, the slider dot, progress fills and the focus ring, for the five curated accents in Cinder, Cinder over Mica, reduced transparency and Liquid Glass with `frosted` on; plus a sweep of every Oklch hue as the accent. The evaluator now reads `to-oklch()` and `oklch()`.
- Gallery: biến `GALLERY_FROSTED` bật Nền mờ khi mở (dùng để chụp ảnh).
- Gallery: `GALLERY_FROSTED` starts with the frosted background on (for screenshots).
- Trình đọc màn hình (WCAG 4.1.2, 4.1.3): mọi control có vai trò và tên. `Switch` trong `ToggleRow` lấy tiêu đề hàng; `Segmented` là nhóm radio, mỗi đoạn là nút radio; `RadioRow` và `Swatch` là nút radio (`Swatch.name`, `AccentPicker.names`, mặc định tên năm màu); `ValueRow`, `LinkRow`, `LinkText` là nút có tên; `PowerButton` là công tắc (`PowerButton.label`); `ProgressBar` và `RingProgress` báo phần trăm (`RingProgress.label`), trạng thái tạm dừng và lỗi; `Slider` có bước và hành động tăng giảm; nút tiêu đề cửa sổ có tên "Thu nhỏ", "Phóng to"/"Khôi phục", "Đóng"; `Sidebar` là vùng điều hướng, `SidebarItem` báo trang đang chọn, `Page` là vùng nội dung chính; `GroupBox`, `Dialog`, `ListSheet` là nhóm có tên; `ContextMenu` và danh sách gần đây của `PathPicker` là danh sách; `Toast` và `NoticeStrip` là vùng thông báo (`accessible-live-region`), đọc ra mà không đổi focus. Thêm `accessible-enabled` và hành động mặc định cho control.
- Screen readers (WCAG 4.1.2, 4.1.3): every control has a role and a name. A `Switch` in a `ToggleRow` takes the row title; `Segmented` is a radio group with a radio button per segment; `RadioRow` and `Swatch` are radio buttons (`Swatch.name`, `AccentPicker.names`, the five colour names by default); `ValueRow`, `LinkRow`, `LinkText` are named buttons; `PowerButton` is a switch (`PowerButton.label`); `ProgressBar` and `RingProgress` report a percentage (`RingProgress.label`) and the paused and error states; `Slider` has a step and increment / decrement actions; the caption buttons are named "Minimize", "Maximize"/"Restore", "Close"; `Sidebar` is the navigation landmark, `SidebarItem` reports the current page as selected, `Page` is the main landmark; `GroupBox`, `Dialog`, `ListSheet` are named groups; `ContextMenu` and the `PathPicker` recents are lists; `Toast` and `NoticeStrip` are live regions, read out without moving focus. Controls also report `accessible-enabled` and a default action.
- `tools/a11y_check.py` (chạy trong CI): mọi component tương tác phải có `accessible-role` và tên. Gallery có test headless `src/a11y_tests.rs` mở mọi trang, hộp thoại và sheet rồi kiểm tra cây trợ năng.
- `tools/a11y_check.py` (run in CI): every interactive component must declare `accessible-role` and a name. The gallery gains a headless test, `src/a11y_tests.rs`, that opens every page, the dialog and the sheet and checks the accessibility tree.
- Bàn phím (WCAG 2.1.1, 2.4.3): `Dialog` giữ focus bên trong (Tab ở nút cuối quay về liên kết hoặc nút đầu, Shift+Tab ngược lại), Esc chọn nút `cancel-index` (mặc định nút đầu không phải nút chính, `-1` tắt), nút `primary-index` nhận focus khi mở và nhận Enter; thuộc tính mới `primary-index` (mặc định nút cuối như cũ, đặt `0` để theo thứ tự Fluent). `Segmented` và `AccentPicker` chỉ là một điểm dừng Tab, mũi tên chọn đoạn hoặc màu kế bên, Home/End nhảy về đầu cuối. `Slider` thêm Home/End và PageUp/PageDown (bước lớn bằng `max(step, khoảng / 10)`). `ContextMenu` vòng quanh khi lên xuống, Home/End, Esc gọi callback mới `dismissed()`. Mũi tên mở danh sách của `PathPicker` và các dòng gần đây nhận focus bằng Tab (Enter/Space/mũi tên xuống mở, Esc đóng). `Page` cuộn bằng PageUp/PageDown/Home/End. `LinkText` có `has-focus` và `take-focus()`, `Swatch` có `tab-stop`, callback `arrow(int)` và `take-focus()`.
- Keyboard (WCAG 2.1.1, 2.4.3): `Dialog` keeps focus inside (Tab on the last button wraps to the link or the first button, Shift+Tab the other way), Esc answers the `cancel-index` button (by default the first non-primary one, `-1` turns it off), and the `primary-index` button takes focus on open and answers Enter; new property `primary-index` (defaults to the last button as before, set `0` for the Fluent order). `Segmented` and `AccentPicker` are one Tab stop each, the arrow keys pick the neighbouring segment or colour, Home/End jump to the ends. `Slider` gains Home/End and PageUp/PageDown (a large step of `max(step, range / 10)`). `ContextMenu` wraps at the ends, adds Home/End, and Esc calls the new `dismissed()` callback. The `PathPicker` dropdown arrow and recent rows are reachable with Tab (Enter/Space/Down opens, Esc closes). `Page` scrolls with PageUp/PageDown/Home/End. `LinkText` gains `has-focus` and `take-focus()`; `Swatch` gains `tab-stop`, an `arrow(int)` callback and `take-focus()`.
- Gallery có test bàn phím headless `src/keyboard_tests.rs`: Esc, Enter và Tab vòng trong hộp thoại, mũi tên của `Segmented` và màu nhấn, Home/End/PageUp của `Slider`.
- The gallery gains headless keyboard tests, `src/keyboard_tests.rs`: Esc, Enter and the Tab wrap in the dialog, arrow keys on `Segmented` and the accent swatches, Home/End/PageUp on `Slider`.
- Tương phản cao (chủ đề tương phản của Windows, WCAG 1.4.3, 1.4.11) và cỡ chữ (WCAG 1.4.4). Ba đầu vào `Theme` mới, thêm theo gói trợ năng đã duyệt: `high-contrast`, `contrast-colors` (struct mới `ContrastColors`, tám màu hệ thống) và `text-scale` (1.0 đến 2.25). Khi `high-contrast` bật, kit chỉ vẽ bằng bảng màu hệ thống ở cả Cinder lẫn Liquid Glass: bề mặt `window`, chữ và viền `window-text`, nút chính và công tắc bật `highlight` dưới `highlight-text`, liên kết `hotlight`, hover và mục chọn là viền `highlight` (token mới `sel-outline`), biểu tượng một màu, không bóng, gradient, blur hay trong suốt; nút đóng cửa sổ dùng token mới `close-ink`. `text-scale` nhân mọi `fs-*`; token mới `line-grow` cho `PillButton`, `Segmented`, `TextField`, `SidebarItem`, `SidebarSection`, `SidebarBrand`, `ListItem`, `Flyout`, `CountdownPill`, `PathPicker`, `ContextMenu` cao thêm thay vì cắt chữ; `Segmented` rộng thêm theo cỡ chữ.
- High contrast (Windows contrast themes, WCAG 1.4.3, 1.4.11) and text size (WCAG 1.4.4). Three new `Theme` inputs, added with the approved accessibility pack: `high-contrast`, `contrast-colors` (new struct `ContrastColors`, the eight system colours) and `text-scale` (1.0 to 2.25). With `high-contrast` on the kit paints only with the system palette in both Cinder and Liquid Glass: surfaces `window`, text and edges `window-text`, the primary button and the on switch `highlight` under `highlight-text`, links `hotlight`, hover and selection a `highlight` outline (new token `sel-outline`), icons in one colour, and no shadows, gradients, blur or translucency; the caption close glyph uses the new `close-ink` token. `text-scale` multiplies every `fs-*`; with the new `line-grow` token `PillButton`, `Segmented`, `TextField`, `SidebarItem`, `SidebarSection`, `SidebarBrand`, `ListItem`, `Flyout`, `CountdownPill`, `PathPicker` and `ContextMenu` grow instead of clipping, and `Segmented` widens with the text.
- Rust: module `cino_ui::accessibility` (`ContrastPalette` với bảng `AQUATIC` / `DESERT`, macro `contrast_colors!`, `text_scale_from_percent`) và, với feature `windows`, `windows::contrast_palette()` (GetSysColor khi High Contrast bật) và `windows::text_scale_factor()` (`TextScaleFactor`). Gallery theo cài đặt Windows và nhận `GALLERY_HC=dark|light`, `GALLERY_TEXT_SCALE` để chụp ảnh.
- Rust: module `cino_ui::accessibility` (`ContrastPalette` with the `AQUATIC` / `DESERT` palettes, the `contrast_colors!` macro, `text_scale_from_percent`) and, with feature `windows`, `windows::contrast_palette()` (GetSysColor while High Contrast is on) and `windows::text_scale_factor()` (`TextScaleFactor`). The gallery follows the Windows settings and takes `GALLERY_HC=dark|light` and `GALLERY_TEXT_SCALE` for screenshots.
- `tools/contrast.py` kiểm chủ đề tương phản Aquatic và Desert ở cả hai theme: mọi vai trò chữ trên mọi bề mặt 4.5:1, viền, vòng focus, viền chọn và núm 3:1, mọi bề mặt là màu `window` của hệ thống. Bộ đánh giá đọc được struct. Gallery có test cỡ chữ và tương phản cao.
- `tools/contrast.py` checks the Aquatic and Desert contrast themes in both families: every text role on every surface 4.5:1, edges, focus ring, selection outline and knobs 3:1, every surface the system `window` colour. The evaluator reads structs. The gallery gains text size and high contrast tests.
- `cino_ui::bootstrap!` (module mới `cino_ui::prefs`): một lệnh nối cửa sổ app với kit. Nạp lựa chọn giao diện đã lưu (chủ đề, tối/sáng, màu nhấn, kiểu kính, độ đục, kiểu biểu tượng, nền mờ, ngôn ngữ), theo cài đặt trợ năng của Windows (giảm trong suốt, tương phản cao, cỡ chữ; kiểm lại mỗi 3 giây) và lưu mỗi thay đổi trong `AppearanceGroup` vào `appearance.ini` trong thư mục cấu hình của app. `Appearance` đọc ghi file `key = value`, bỏ qua dòng lạ. `accessibility::os_settings()` gom ba cài đặt OS.
- `cino_ui::bootstrap!` (new module `cino_ui::prefs`): one call wires an app window to the kit. It loads the saved Appearance choices (theme, dark/light, accent, glass style, opacity, icon style, frosted, language), follows the Windows accessibility settings (less transparency, high contrast, text size; checked again every 3 seconds) and saves every change made in `AppearanceGroup` to `appearance.ini` in the app's config folder. `Appearance` reads and writes the `key = value` file and skips lines it does not know. `accessibility::os_settings()` gathers the three OS settings.
- Global `AppearanceEvents` (`changed()`, `accent-picked(color)`): `AppearanceGroup` gọi nó sau mỗi thay đổi, nên Rust nghe được mà không cần nối từng callback. Các callback cũ của `AppearanceGroup` vẫn chạy như trước.
- Global `AppearanceEvents` (`changed()`, `accent-picked(color)`): `AppearanceGroup` calls it after every change, so Rust can listen without wiring each callback. `AppearanceGroup`'s own callbacks work as before.
- `examples/starter`: app nhỏ nhất trên cino-ui (thanh bên, hai trang, `AppearanceGroup`, `bootstrap!`), chép cả thư mục để bắt đầu app mới; có test headless cho việc nạp và lưu lựa chọn.
- `examples/starter`: the smallest app on cino-ui (sidebar, two pages, `AppearanceGroup`, `bootstrap!`), to copy when starting a new app; headless tests cover loading and saving the choices.
- `docs/UPGRADING.md` / `.en.md`: app phải sửa gì khi nâng từ 0.10 lên 0.11. `tools/upgrade_check.py <thư mục app>` quét `.slint` và `.rs` của app và báo những chỗ đó (chạy selftest trong CI).
- `docs/UPGRADING.md` / `.en.md`: what an app changes when moving from 0.10 to 0.11. `tools/upgrade_check.py <app folder>` scans the app's `.slint` and `.rs` files and reports those places (selftest runs in CI).
- Khung điều hướng tự đổi theo bề rộng cửa sổ (`ui/navigation.slint`, [docs/layouts.md](docs/layouts.md)): `NavigationView` (thanh 220px có nhãn từ 1008px, thanh icon 48px từ 641px, nút menu khi hẹp hơn, mục cuối ghim dưới cùng, nút menu thu thanh về thanh icon hoặc mở thanh đè lên nội dung; Esc đóng), struct `NavItem`, enum `NavPaneMode`, global `Breakpoints` (điểm ngắt Fluent 641px và 1008px, `size-class`, `columns`, `cell-width` cho lưới thẻ), `Splitter` (thanh kéo đổi cỡ khung, mũi tên và Home/End), `Pane` (khung có tiêu đề và mũi tên quay lại khi cửa sổ hẹp), `PageHeader` (đầu trang cố định với breadcrumb và nút hành động canh phải). Token `Theme.content-wide` (1200px) cho danh sách và bảng. Biểu tượng `Icons.menu`, `Icons.back`. Tài liệu bốn bố cục dựng sẵn và mười quy tắc bố cục.
- Adaptive navigation frame (`ui/navigation.slint`, [docs/layouts.en.md](docs/layouts.en.md)): `NavigationView` (a 220px labelled pane from 1008px, a 48px icon rail from 641px, a menu button below that, footer entries pinned to the bottom, the menu button folds the pane to the rail or opens it over the content; Esc closes), the `NavItem` struct, the `NavPaneMode` enum, the `Breakpoints` global (Fluent breakpoints at 641px and 1008px, `size-class`, `columns`, `cell-width` for card grids), `Splitter` (a draggable pane divider with arrow keys and Home/End), `Pane` (a pane with a title and a back arrow in narrow windows), `PageHeader` (a fixed page header with a breadcrumb and right-aligned actions). Token `Theme.content-wide` (1200px) for lists and tables. Icons `Icons.menu`, `Icons.back`. Docs for four ready-made layouts and ten layout rules.
- `SidebarItem.compact` (chỉ icon, cho thanh icon) và `SidebarItem.selected-icon` (bản Filled khi chọn). `TitleBar.icon` đặt icon app 16px trước tiêu đề canh trái như Windows 11; `AppLayout` chuyển `title-alignment`, `title-inset`, `icon` cho `TitleBar`. Mặc định giữ tiêu đề ở giữa.
- `SidebarItem.compact` (icon only, for the rail) and `SidebarItem.selected-icon` (the Filled twin while selected). `TitleBar.icon` puts the 16px app icon before a left-aligned title, as in Windows 11; `AppLayout` passes `title-alignment`, `title-inset`, `icon` to `TitleBar`. The centred title stays the default.
- Gallery: trang Bố cục chạy ba bố cục (ba khung, dashboard, danh sách việc); test headless `src/layout_tests.rs` cho chế độ thanh điều hướng theo bề rộng, nút menu, thanh đè, `Splitter` và `Sidebar` không có phần giãn. App mẫu dùng `NavigationView` và `PageHeader`.
- Gallery: a Layouts page runs three layouts (three panes, dashboard, task list); headless tests in `src/layout_tests.rs` cover the pane mode by width, the menu button, the overlay, `Splitter` and a `Sidebar` with no filler. The starter app uses `NavigationView` and `PageHeader`.
- Icon giao diện một màu: global `Fluent` (`ui/fluent.slint`), 58 icon của Fluent UI System Icons (Microsoft, MIT, giấy phép trong `ui/glyphs/fluent/LICENSE`) ở hai kiểu Regular và Filled (`-filled`). Trường mới `IconData.glyph` (path tô kín trên lưới 20 đơn vị, nhuộm bằng `Icon.color`, không có ô kính ở Liquid Glass). `tools/fluent_icons.py` sinh `ui/fluent.slint` từ gói `@fluentui/svg-icons` 1.1.348 và sinh file riêng cho app từ danh sách của app; selftest chạy trong CI. Gallery: trang Biểu tượng có bảng Fluent, thanh bên và các bố cục dùng icon Fluent với bản Filled khi chọn.
- One-colour interface icons: the `Fluent` global (`ui/fluent.slint`), 58 Fluent UI System Icons (Microsoft, MIT, licence in `ui/glyphs/fluent/LICENSE`) in Regular and Filled (`-filled`). New field `IconData.glyph` (a filled path on a 20-unit grid, tinted by `Icon.color`, no glass tile in Liquid Glass). `tools/fluent_icons.py` generates `ui/fluent.slint` from `@fluentui/svg-icons` 1.1.348 and writes an app's own file from the app's list; its selftest runs in CI. Gallery: the Icons page shows the Fluent set, and the sidebar and layouts use Fluent icons with the Filled twin when selected.
- Phông chữ: `Theme.font` thành đầu vào (mặc định `"Inter"`), theo giai đoạn font đã duyệt của đề xuất thiết kế lại. Năm gói font tuỳ chọn trong `ui/fonts` (Be Vietnam Pro, IBM Plex Sans, Noto Sans, Lexend, Geist; SIL OFL 1.1), mỗi gói bốn độ đậm cắt còn Latin và tiếng Việt, import qua thư viện mới `@cino-ui-fonts` (`cino_ui::library_paths()` trả thêm nó); app chỉ nhúng gói nó import. Mỗi họ chữ có hệ số bù cỡ theo chiều cao chữ thường của Inter, Be Vietnam Pro giãn dòng thêm. Token mới `fs-title-large` (40px) và `fs-subtitle` (20px). `AppearanceGroup.fonts` thêm lựa chọn Phông chữ, `RadioRow.title-font`, `prefs::Appearance.font` và `bootstrap!` lưu lựa chọn. `tools/font_pack.py` dựng gói và đo chiều cao chữ (selftest trong CI). Gallery: trang Giao diện có lựa chọn font và thang chữ, `GALLERY_FONT`; test `src/font_tests.rs`.
- Fonts: `Theme.font` becomes an input (default `"Inter"`), from the approved font phase of the redesign proposal. Five optional font packs in `ui/fonts` (Be Vietnam Pro, IBM Plex Sans, Noto Sans, Lexend, Geist; SIL OFL 1.1), four weights each cut to Latin and Vietnamese, imported through the new `@cino-ui-fonts` library (`cino_ui::library_paths()` now returns it too); an app embeds only the packs it imports. Each family gets a size correction against Inter's lowercase height, and Be Vietnam Pro extra line height. New tokens `fs-title-large` (40px) and `fs-subtitle` (20px). `AppearanceGroup.fonts` adds a Font choice, with `RadioRow.title-font`; `prefs::Appearance.font` and `bootstrap!` save it. `tools/font_pack.py` builds a pack and measures it (selftest in CI). Gallery: the Appearance page has the font choice and the type ramp, plus `GALLERY_FONT`; tests in `src/font_tests.rs`.
- Logo theo theme: `AccentLogo` đổi ô nền và đầu ombre theo theme (than ở Cinder tối; ô sáng và đầu mực tối `tip-light` ở chế độ sáng; ô kính và viền kính ở Liquid Glass; một màu chữ trên màu cửa sổ ở tương phản cao). `accent` mặc định là `Theme.accent`. `follow-theme: false` giữ kiểu than cũ. Thuộc tính ra `tip-now`, `mono`. Gallery: trang Biểu tượng có nhóm logo.
- Logo that follows the theme: `AccentLogo` changes its tile and ombre tip with the theme (graphite in Cinder dark; a light tile and the dark `tip-light` in light mode; the glass tile and rim in Liquid Glass; one text colour on the window colour in high contrast). `accent` defaults to `Theme.accent`. `follow-theme: false` keeps the old graphite look. Out properties `tip-now`, `mono`. Gallery: the Icons page has a logo group.
- Icon khay theo màu thanh tác vụ: `tray::Taskbar` (`Dark`, `Light`), `Frame::render_on(look, taskbar)` (ô nền sáng `LIGHT_TILE`, đầu ombre mực tối `LIGHT_TIP` ngay cả khi app tắt, viền `LIGHT_EDGE`; `Dark` cho đúng ảnh như `render`), `tray::recolor_between`, `tray::lighten_tile`, và `windows::taskbar_prefers_light()` đọc `SystemUsesLightTheme`.
- Tray icon that follows the taskbar colour: `tray::Taskbar` (`Dark`, `Light`), `Frame::render_on(look, taskbar)` (a light tile `LIGHT_TILE`, a dark ombre tip `LIGHT_TIP` even while the app is off, edge `LIGHT_EDGE`; `Dark` gives the same pixels as `render`), `tray::recolor_between`, `tray::lighten_tile`, and `windows::taskbar_prefers_light()` reading `SystemUsesLightTheme`.

### Changed

- **Phá tương thích:** global `Icons` đổi tên thành `Cino`: icon kit tự vẽ gọi là `Cino`, icon Fluent gọi là `Fluent`. Tên từng icon giữ nguyên (`Icons.home` thành `Cino.home`). Bên trong `Cino` có hai bộ riêng: tải về, danh mục và loại tệp (16 ảnh màu, làm cho UDM, giữ trong kit để app khác và extension trình duyệt dùng chung), và logo trình duyệt Chrome, Firefox (chỉ để báo tương thích, theo hướng dẫn thương hiệu của Google và Mozilla). `tools/upgrade_check.py` báo ERROR ở từng chỗ còn dùng `Icons`.
- **Breaking:** the `Icons` global is renamed `Cino`: the kit's own icons are `Cino`, the Fluent icons are `Fluent`. Icon names stay the same (`Icons.home` becomes `Cino.home`). `Cino` holds two sets of their own: downloads, categories and file kinds (16 colour images, made for UDM, kept in the kit for other apps and browser extensions), and the Chrome and Firefox browser logos (to show compatibility only, per Google's and Mozilla's brand guidelines). `tools/upgrade_check.py` reports an ERROR at each remaining `Icons` use.
- Thang chữ theo Fluent 2 (Windows 11): `fs-display` 28px (trước 26), `fs-page` 20px (trước 22), `fs-heading` 14px (trước 13), `fs-sub` 12px (trước 12.5, cỡ này mờ ở tỉ lệ 100%). `fs-title`, `fs-body`, `fs-caption` giữ nguyên. Tên token không đổi, nên app không phải sửa code, nhưng tiêu đề trang nhỏ đi và tiêu đề nhóm to hơn một chút.
- Fluent 2 type ramp (Windows 11): `fs-display` 28px (was 26), `fs-page` 20px (was 22), `fs-heading` 14px (was 13), `fs-sub` 12px (was 12.5, which blurred at 100% scaling). `fs-title`, `fs-body`, `fs-caption` are unchanged. The token names stay, so apps change no code, but page titles get a little smaller and group headings a little larger.
- Control của kit dùng icon Fluent một màu thay cho ký tự chữ và ảnh màu: mũi tên cuối `ValueRow` và `LinkRow` (trước là "›" màu `label3`, nay icon màu `label2`), nút xoá dòng của `ListSheet` và nút đóng của `NoticeStrip` (trước là "✕"), thư mục và mũi tên mở danh sách của `PathPicker`, nút menu và quay lại của `NavigationView` và `Pane`.
- The kit's controls use one-colour Fluent icons instead of text characters and colour art: the trailing chevrons of `ValueRow` and `LinkRow` (was "›" in `label3`, now an icon in `label2`), the `ListSheet` remove buttons and the `NoticeStrip` close button (was "✕"), the `PathPicker` folder and dropdown arrow, and the `NavigationView` and `Pane` menu and back buttons.
- `GlassSurface.fill` nay là `color` thay vì `brush` (điểm dừng gradient chỉ nhận màu). Mã truyền màu đặc vẫn chạy; mã truyền gradient cần đổi sang màu. Thay đổi này phá tương thích nên bản phát hành kế tiếp nên là 0.11.0.
- `GlassSurface.fill` is now a `color` instead of a `brush` (gradient stops take colours only). Code passing a flat colour keeps working; code passing a gradient has to pass a colour. This is a breaking change, so the next release should be 0.11.0.
- Nền và viền của `GlassSurface`, `StatTile`, `Dialog`, `ListSheet`, `DialogFrame`, `ContextMenu`, `Toast`, `NoticeStrip`, `CountdownPill` nay do một `SmoothRect` con vẽ. Nếu app tự đặt `background` hoặc `border-*` trên các component này, lớp đó sẽ chồng thêm lên trên.
- The fill and border of `GlassSurface`, `StatTile`, `Dialog`, `ListSheet`, `DialogFrame`, `ContextMenu`, `Toast`, `NoticeStrip` and `CountdownPill` are now painted by an inner `SmoothRect`. An app that sets `background` or `border-*` on these components itself gets that layer on top.
- Màu nhấn không còn dùng nguyên trên control: nút chính, công tắc bật, thanh trượt, thanh tiến độ, `RingProgress`, `MiniBarChart`, vạch chọn, radio, viền ô nhập đang focus, `PowerButton` và huy hiệu `Flyout` dùng `accent-fill`; liên kết, badge nhấn, delta, icon mục chọn ở thanh bên và `SummaryCard` dùng `accent-text`. `on-accent` nay là đen ở chế độ tối. Ở chế độ tối nút chính sáng hơn và chữ đen; ở chế độ sáng xanh lá và cam sẫm hơn rõ (chữ trắng trên xanh lá và cam trước đây chỉ 2.2:1).
- The accent is no longer painted raw on controls: the primary button, the on switch, the slider, progress, `RingProgress`, `MiniBarChart`, selection bars, radios, the focused text field edge, `PowerButton` and the `Flyout` badge use `accent-fill`; links, accent badges, deltas, the selected sidebar icon and `SummaryCard` use `accent-text`. `on-accent` is now black in dark mode. In dark mode the primary button is lighter with black text; in light mode green and orange are clearly deeper (white text on green and orange used to be 2.2:1).
- `success-text`, `warning-text`, `danger-text` nay suy ra từ `success`, `warning`, `danger` theo cùng quy tắc (trước đây là mã màu cố định, `success-text` sáng chỉ 4.4:1 và `danger-text` tối 4.2:1). `ProgressBar` tạm dừng và lỗi, `CountdownPill` hết giờ dùng các màu này.
- `success-text`, `warning-text`, `danger-text` are now derived from `success`, `warning`, `danger` by the same rule (they were fixed hex values; light `success-text` was 4.4:1 and dark `danger-text` 4.2:1). Paused and failed `ProgressBar` and an expired `CountdownPill` use them.
- Liquid Glass: `switch-on-bg` và `pill-primary-bg` nay đặc (`accent-fill`) thay vì màu nhấn trong suốt (chữ trắng trên nút chính kính sáng trước đây 1.8-2.7:1). Nền mờ (`frosted`) đậm hơn: nền cửa sổ từ 0.66 (tối) / 0.73 (sáng), thẻ và thanh bên từ 0.81 / 0.83, nền phụ tối thấp hơn, để mọi chữ đạt 4.5:1 trên mọi hình nền. Viền công tắc tắt ở kính tối là vòng trắng 50% thay cho viền gradient.
- Liquid Glass: `switch-on-bg` and `pill-primary-bg` are now solid (`accent-fill`) instead of a translucent accent (white text on the primary button over light glass was 1.8-2.7:1). The frosted background is denser: the window veil starts at 0.66 (dark) / 0.73 (light), cards and the sidebar at 0.81 / 0.83, and the dark inset fill is lower, so every text role reaches 4.5:1 over any wallpaper. The off-switch edge on dark glass is a flat 50% white ring instead of a gradient rim.
- Núm `Slider` theo WinUI: đĩa `slider-thumb` có chấm `accent-fill` 8px (núm trắng trên thẻ trắng trước đây 1.0:1). Badge dùng nền nhạt 10% thay cho 15%.
- The `Slider` thumb follows WinUI: a `slider-thumb` disc with an 8px `accent-fill` dot (a white thumb on a white card used to be 1.0:1). Badges use a 10% tint instead of 15%.
- `Toast` dùng nền `toast-bg` (sàn của popup) thay cho `group-alt` trong suốt (chữ trên Toast kính tối trước đây khoảng 2:1).
- `Toast` uses `toast-bg` (the popup floor) instead of the translucent `group-alt` (text on a dark glass toast used to be about 2:1).
- `label3` không còn dùng cho chữ: tiêu đề nhóm `SidebarSection`, đơn vị và số chờ của `StatTile`, nhãn cột `MiniBarChart`, tiêu đề cha của `TitleBar` khi cửa sổ không active nay dùng `label2` (`label3` sáng chỉ 4.0:1). `FocusRing` luôn có dải trong màu đen ở chế độ tối.
- `label3` is no longer used for text: the `SidebarSection` heading, `StatTile` unit and idle figure, `MiniBarChart` labels and the inactive `TitleBar` parent title now use `label2` (light `label3` is 4.0:1). `FocusRing` always draws its black inner band in dark mode.
- `Toast` không tự ẩn khi con trỏ đang nằm trên nó (WCAG 2.2.1), hết giờ lại khi con trỏ rời đi.
- `Toast` no longer hides itself while the pointer rests on it (WCAG 2.2.1); the timer restarts once the pointer leaves.

### Fixed

- `Sidebar` tự giãn hết chiều cao cửa sổ khi app không thêm phần giãn ở cuối: trước đây chiều cao các mục giới hạn luôn cửa sổ (app mẫu chỉ cao được 420px). Các mục nay xếp từ trên xuống; phần giãn app tự thêm vẫn đẩy mục sau nó xuống đáy như cũ. Các mục cũng không còn đặt chiều cao tối thiểu cho cửa sổ: `min-height` của cửa sổ quyết định.
- `Sidebar` now fills the window height when the app adds no filler at the end: before, the entries' height capped the window (the starter app stopped at 420px). Entries now stack from the top; a filler the app adds still pushes what follows to the bottom. The entries no longer set a minimum window height either: the window's `min-height` decides.
- `SidebarBrand` canh tên sát trái khi không có logo.
- `SidebarBrand` keeps the name at the left edge when there is no logo.
- Hết răng cưa ở mép cong khi chạy renderer FemtoVG (renderer mặc định của Yeager và UDM) ở tỉ lệ 125-200%: FemtoVG chỉ khử răng cưa nửa pixel ở các tỉ lệ này. `Switch`, `ThemeSwitch`, `Slider`, `Segmented`, `PillButton`, `Badge`, `TextField`, `ProgressBar`, rãnh `RingProgress`, `PowerButton`, `ScrollBar`, `MiniBarChart`, `ListRow`, `ValueRow`, `LinkRow`, `SidebarItem`, `SidebarBrand`, `FocusRing`, các thẻ và hộp thoại nay vẽ bằng `SmoothRect`. Skia gần như không đổi; software khớp với Skia hơn.
- Curved edges no longer step on the FemtoVG renderer (the default in Yeager and UDM) at 125-200% display scaling, where FemtoVG anti-aliases only half a pixel. `Switch`, `ThemeSwitch`, `Slider`, `Segmented`, `PillButton`, `Badge`, `TextField`, `ProgressBar`, the `RingProgress` track, `PowerButton`, `ScrollBar`, `MiniBarChart`, `ListRow`, `ValueRow`, `LinkRow`, `SidebarItem`, `SidebarBrand`, `FocusRing`, the cards and the dialogs now draw with `SmoothRect`. Skia looks virtually unchanged; software now matches Skia more closely.
- Giọt kính của `RingProgress` nay nằm đúng giữa đầu cung tiến độ: trước đây nó tính vị trí theo cả khung `size`, trong khi cung chỉ vẽ trong phần đã trừ nửa độ dày nét, nên lệch xuống dưới và ra ngoài.
- The `RingProgress` glass droplet now sits centred on the end of the arc: it used to be placed against the full `size` box, while the arc is drawn inset by half the stroke, so it drifted down and outwards.
- Còn lại trên FemtoVG (giới hạn của renderer, kit không sửa được): cung tiến độ của `RingProgress`, biểu tượng và glyph vẽ bằng `Path`, viền gradient của Liquid Glass, nền gradient (cột nổi bật của `MiniBarChart`, ô biểu tượng kính, logo) và góc cửa sổ khi DWM không bo góc. Hình có bóng đổ và nền trong suốt giữ cách vẽ cũ để bóng không đổi.
- Still stepped on FemtoVG (renderer limits the kit cannot fix): the `RingProgress` arc, icons and glyphs drawn with `Path`, Liquid Glass gradient rims, gradient fills (the highlighted `MiniBarChart` bar, glass icon tiles, the logo) and window corners when DWM does not round them. Shadowed shapes with a translucent fill keep the old drawing so their shadow stays the same.

## [0.10.1] - 2026-12-19

### Changed

- Cập nhật các dependency lên bản tương thích mới nhất.
- Dependencies refreshed to the newest compatible releases.

### Fixed

- Trên Windows, hiệu ứng mờ nền và vòng kiểm tra khung hình khi rảnh nay tạm dừng lúc cửa sổ bị ẩn hoặc thu nhỏ, nên app không còn tốn tài nguyên cho cửa sổ không ai nhìn thấy.
- On Windows, backdrop blur and idle frame polling now suspend while the window is hidden or minimized, so the app no longer spends resources on a window nobody can see.

## [0.10.0] - 2026-12-19

### Added

- `IconPalette` có thêm 9 brush gradient hai màu 135° (`blue-grad`, `cyan-grad`, `green-grad`, `amber-grad`, `orange-grad`, `red-grad`, `violet-grad`, `pink-grad`, `slate-grad`) theo bảng màu Fluent, tự đổi theo tối/sáng.
- `IconPalette` gains 9 two-ink 135-degree gradient brushes (`blue-grad`, `cyan-grad`, `green-grad`, `amber-grad`, `orange-grad`, `red-grad`, `violet-grad`, `pink-grad`, `slate-grad`) matching the Fluent palette, switching with dark/light.

### Changed

- `IconPart.ink` nay là `brush` thay vì `color`, nên mỗi phần biểu tượng nhận được cả màu phẳng lẫn gradient; mã gán màu phẳng vẫn dùng được. Ô kính của `Icon` căn đệm theo pixel nguyên và glyph đặc ở chế độ Clear sáng rõ tương phản hơn.
- `IconPart.ink` is now a `brush` instead of a `color`, so each icon part accepts flat colours and gradients alike; code assigning a flat colour keeps working. The `Icon` glass tile snaps its padding to integer pixels and solid Clear glyphs get higher contrast in light mode.
- Liquid Glass, biểu tượng Clear, Mica của Cinder, `PowerButton` và thanh bên/`LinkRow` được trau chuốt lại; `SidebarBrand` căn lề trái 10px thẳng hàng với mục thanh bên.
- Liquid Glass, Clear icons, Cinder Mica, `PowerButton` and the sidebar/`LinkRow` are polished; `SidebarBrand` pads 10px on the left, aligning with sidebar entries.

### Fixed

- Vòng tròn của `Swatch` và `RadioRow` vẽ bằng gradient xuyên tâm SDF nên mép tròn mịn, hết răng cưa dưới pixel trên màn hình DPI cao.
- `Swatch` and `RadioRow` circles render through analytical radial-gradient SDF stops, so edges stay smooth with no sub-pixel fringe aliasing on high-DPI displays.

## [0.9.1] - 2026-12-18

### Fixed

- Nền ô biểu tượng Liquid Glass (`Theme.glass-icon-tile-bg`) ở chế độ sáng nay dùng cùng mặt kính trắng mờ cho cả kiểu biểu tượng `Clear` và `Color`, thay vì nền xám tối ở `Color` khiến icon màu bị chìm.
- The Liquid Glass icon tile background (`Theme.glass-icon-tile-bg`) in light mode now uses the same bright frosted white surface for both `Clear` and `Color` icon styles, instead of a dark slate fill in `Color` that muted colorful icons.

## [0.9.0] - 2026-12-18

### Added

- `MiniBarChart` có trợ năng: trình đọc màn hình đọc biểu đồ như một danh sách, mỗi cột đọc nhãn, giá trị và trạng thái nổi bật. Thuộc tính mới `title` (tên biểu đồ, mặc định "Biểu đồ cột"/"Bar chart") và `value-texts` (chữ đọc cho từng cột, ví dụ "1,2 GB"; mặc định là phần trăm).
- `MiniBarChart` is accessible: screen readers read the chart as a list, and each bar reads its label, value and highlighted state. New properties `title` (the chart's name, default "Biểu đồ cột"/"Bar chart") and `value-texts` (the spoken value per bar, such as "1.2 GB"; percent by default).
- `ThemeSwitch` có nhãn trợ năng "Chế độ tối"/"Dark mode" kèm giá trị hiện tại.
- `ThemeSwitch` has a "Chế độ tối"/"Dark mode" accessibility label with the current value.
- Token mới, đều suy ra từ đầu vào của `Theme`: `sidebar-edge`, `chart-track`, `chart-bar`, `bead-highlight`, `bead-rim`. `MiniBarChart` và giọt kính `GlassDroplet` dùng các token này thay cho mã màu cứng.
- New tokens, all derived from the `Theme` inputs: `sidebar-edge`, `chart-track`, `chart-bar`, `bead-highlight`, `bead-rim`. `MiniBarChart` and the `GlassDroplet` bead use them instead of hard-coded colours.
- Gallery: biến môi trường `GALLERY_SNAPSHOT=<tệp.png>` (kèm `GALLERY_SIZE=<rộng>x<cao>` nếu cần) lưu ảnh cửa sổ rồi thoát, chạy được cả trên Linux.
- Gallery: the `GALLERY_SNAPSHOT=<file.png>` environment variable (with optional `GALLERY_SIZE=<w>x<h>`) saves a shot of the window and quits, on Linux too.

### Changed

- Cinder và Liquid Glass dùng chung một bố cục: thanh bên Liquid Glass nay là ô phẳng đầy chiều cao như Cinder (bỏ thanh nổi bo góc), mục chọn là hình chữ nhật bo `r-control` ở cả hai theme, icon thanh bên nằm trong ô 22px nên chữ thẳng hàng. Đổi theme chỉ đổi bề mặt và màu, không đổi vị trí. App dùng Liquid Glass sẽ thấy thanh bên mới khi nâng cấp; không cần sửa code.
- Cinder and Liquid Glass share one layout: the Liquid Glass sidebar is now a flat full-height pane like Cinder's (the floating rounded panel is gone), the selected entry is an `r-control` rectangle in both themes, and sidebar icons sit in a 22px slot so labels line up. Switching theme changes surfaces and colour, not positions. Apps on Liquid Glass see the new sidebar after upgrading; no code change is needed.
- `GroupBox`, `StatTile` và `SummaryCard` dựng trên `GlassSurface`, nên thẻ lồng trong thẻ có viền và vòng bóng trên nền kính sáng thay vì gần như biến mất. `StatTile` nay kế thừa `GlassSurface` (trước là `Rectangle`) và có thêm `fill`, `radius`, `blur`, `elevated`; các thuộc tính cũ giữ nguyên.
- `GroupBox`, `StatTile` and `SummaryCard` are built on `GlassSurface`, so a card nested in a card keeps its rim and ambient ring on light glass instead of nearly vanishing. `StatTile` now inherits `GlassSurface` (was `Rectangle`) and gains `fill`, `radius`, `blur` and `elevated`; its existing properties are unchanged.
- Nhãn mặc định của `ThemeSwitch` theo ngôn ngữ (`Lang`): "Sáng"/"Tối" hoặc "Light"/"Dark", thay cho tiếng Anh cố định.
- `ThemeSwitch` default labels follow the language (`Lang`): "Sáng"/"Tối" or "Light"/"Dark", instead of fixed English.
- Tài liệu: README và `docs/liquid-glass.md` (bản Việt và Anh) mô tả `MiniBarChart`, `BarDatum`, `RingProgress`, `ThemeSwitch`, `GlassSurface`, `Theme.glass-icon-style`, các token mới và bố cục dùng chung; danh mục component nay ghi 67 export; sửa giá trị `glass-opacity` mặc định trong tài liệu thành 0.45.
- Docs: README and `docs/liquid-glass.md` (Vietnamese and English) cover `MiniBarChart`, `BarDatum`, `RingProgress`, `ThemeSwitch`, `GlassSurface`, `Theme.glass-icon-style`, the new tokens and the shared layout; the component catalogue now lists 67 exports; the documented default `glass-opacity` is corrected to 0.45.

### Fixed

- Đường ngăn Liquid Glass rõ hơn: thấp nhất 1.36:1 trên thẻ ở mọi kiểu kính và mọi nền (trước đó thấp nhất 1.19:1, ở Crystal sáng). `tools/contrast.py` nay chặn ngưỡng 1.3:1 cho đường ngăn kính.
- Liquid Glass separators are easier to see: at least 1.36:1 on cards for every glass style and backdrop (was as low as 1.19:1, on light Crystal). `tools/contrast.py` now gates glass separators at 1.3:1.
- Nền cửa sổ Liquid Glass giữ độ đục tối thiểu 0.32 khi chưa bật "Nền mờ", nên tiêu đề trang ở Clear và Crystal đạt ít nhất 2.1:1 trên nền khó nhất, thay vì 1.2 đến 1.8:1 như trước. Thẻ vẫn trong như preset.
- The Liquid Glass window keeps a minimum opacity of 0.32 with Frosted off, so the page title in Clear and Crystal reaches at least 2.1:1 on the hardest backdrop, up from 1.2 to 1.8:1. Cards stay as clear as their preset.

## [0.8.1] - 2026-12-18

### Added

- Thêm biểu tượng kính chính thức của Cino UI (`assets/cino-ui-icon.png` và `assets/cino-ui-icon.ico`); gallery hiển thị biểu tượng này ở thanh bên thay cho hình vẽ accent trước đây.
- Added the official Cino UI glass icon (`assets/cino-ui-icon.png` and `assets/cino-ui-icon.ico`); the gallery shows it in the sidebar instead of the previous accent drawing.
- Phát hành nay tự động tạo GitHub Release từ mục changelog của phiên bản sau khi đăng lên crates.io, nên ghi chú phát hành luôn khớp với changelog.
- Publishing now creates the GitHub Release automatically from the version's changelog section after the crates.io publish, so the release notes always match the changelog.

### Changed

- `SidebarBrand` nay căn lề 12px ở cả hai phía, thẳng hàng với các mục thanh bên.
- `SidebarBrand` now pads 12px on both sides, aligning with the sidebar entries.
- Giọt kính `GlassDroplet` ở đầu `ProgressBar` và `RingProgress` sáng rõ hơn ở cả chế độ tối và sáng, mặt bóng rõ nét và không còn vệt nối ở đầu cung.
- The `GlassDroplet` bead at the tip of `ProgressBar` and `RingProgress` glows more clearly in both dark and light mode, with a glossier cap and no seam bleed-through at the arc end.

### Fixed

- Giọt kính của `RingProgress` nay đặt đúng tâm ở đầu cung với kích thước 11px, không còn lệch theo bề rộng nét vẽ.
- The `RingProgress` glass droplet now centres exactly on the arc end at 11px, instead of offsetting with the stroke width.

## [0.8.0] - 2026-12-17

### Added

- Component hiển thị dữ liệu mới: `MiniBarChart` (biểu đồ cột mini theo `BarDatum`), `RingProgress` (vòng tiến trình có chữ ở giữa) và `ThemeSwitch` (công tắc tối/sáng dạng viên thuốc kính, điều khiển bằng bàn phím, có nhãn trợ năng).
- New data display components: `MiniBarChart` (a mini bar chart from `BarDatum` values), `RingProgress` (a progress ring with centre text) and `ThemeSwitch` (a glass pill dark/light switch, keyboard-operable, with accessibility labels).
- Kiểu biểu tượng Liquid Glass ba chế độ `Theme.glass-icon-style` (`Line`, `Clear`, `Color`, mặc định `Clear`): biểu tượng thanh bên nằm trên ô kính bo góc ở chế độ `Clear` và `Color`. `AppearanceGroup` có hàng "Kiểu biểu tượng" khi chọn Liquid Glass (`glass-icon-style-changed(int)` để app lưu).
- Three-mode Liquid Glass icon style `Theme.glass-icon-style` (`Line`, `Clear`, `Color`, default `Clear`): sidebar icons sit on a rounded glass tile in `Clear` and `Color` modes. `AppearanceGroup` shows an "Icon style" row with Liquid Glass selected (`glass-icon-style-changed(int)` for the app to save).

### Changed

- Liquid Glass được trau chuốt lại: bề mặt, hộp thoại, thanh điều hướng và widget theo cùng một ngôn ngữ kính; gallery trình diễn component mới.
- Liquid Glass is polished throughout: surfaces, dialogs, navigation and widgets follow one glass language; the gallery showcases the new components.
- Khung cửa sổ Win32: chuyển backdrop xóa lớp phủ accent cũ trước khi áp backdrop DWM, nên rời Liquid Glass về Cinder không còn làm mất Mica/Acrylic; nút caption không còn bị vẽ kiểu GDI cổ điển khi di chuột.
- Win32 window frame: backdrop transitions clear the legacy accent policy before applying the DWM backdrop, so leaving Liquid Glass for Cinder no longer wipes Mica/Acrylic; caption buttons are no longer painted in the classic GDI style on hover.
- Cập nhật dependency và Rust lên bản tương thích mới nhất.
- Dependencies and Rust refreshed to the newest compatible releases.

## [0.7.2] - 2026-12-17

### Changed

- Số phiên bản hiện hành trong tài liệu tự đồng bộ theo `Cargo.toml` khi phát hành, kèm kiểm tra tự động nếu lệch.
- The current-version strings in the docs sync automatically from `Cargo.toml` at release, with an automated check if they drift.

### Fixed

- `CrystalAcrylic` lúc khởi động phủ màu theo đúng chế độ tối hoặc sáng của app, không còn luôn phủ màu tối.
- `CrystalAcrylic` now tints from the app's real dark or light mode at startup instead of always tinting dark.
- Độ đục kính mặc định là 0.45, khớp mức của kiểu kính `Regular` ngay từ lần chọn đầu tiên.
- The default glass opacity is 0.45, matching the `Regular` glass style from the first selection.
- Hàng phiên bản trong gallery hiện đúng phiên bản của kit.
- The gallery version row shows the kit's real version.

## [0.7.1] - 2026-12-17

### Added

- Tùy chọn **Nền mờ** `Theme.frosted` (mặc định tắt), dùng chung cho hai theme. Liquid Glass: kính cửa sổ và thẻ đục hơn ở mọi kiểu kính để chữ đọc được trên hình nền sáng. Cinder: nền cửa sổ và thanh bên trong suốt để Mica hiện ra, thẻ theo màu thẻ WinUI trên Mica, popup vẫn đặc. Cinder chỉ trong suốt khi app đặt thêm `Theme.mica-active` sau khi áp Mica thành công trên khung DWM bo góc, nên Windows 10 và góc `Classic` vẫn đặc. `AppearanceGroup` có hàng "Nền mờ" khi `show-frosted: true` (`mica-available`, `frosted-changed(bool)`). Hướng dẫn: [docs/liquid-glass.md](docs/liquid-glass.md).
- **Frosted background** option `Theme.frosted` (off by default), shared by both themes. Liquid Glass: denser window and card glass in every style, so text reads on bright wallpapers. Cinder: transparent window and sidebar so Mica shows through, cards use the WinUI card fill over Mica, popups stay solid. Cinder only turns transparent when the app also sets `Theme.mica-active` after Mica applied on a DWM-rounded frame, so Windows 10 and `Classic` corners stay solid. `AppearanceGroup` shows a "Frosted background" row with `show-frosted: true` (`mica-available`, `frosted-changed(bool)`). Guide: [docs/liquid-glass.md](docs/liquid-glass.md).
- Token mới thay cho màu viết cứng trong component: `card-border` (viền thẻ), `switch-off-border`, `knob`, `knob-pressed`, `knob-shadow`, `knob-ring`, `segment-shadow`, `toast-bg`, `toast-border`, `toast-shadow`, `toast-badge`. `widgets.slint`, `glass.slint` và `dialogs.slint` không còn mã màu hex.
- New tokens replacing colours hard-coded in components: `card-border` (card edge), `switch-off-border`, `knob`, `knob-pressed`, `knob-shadow`, `knob-ring`, `segment-shadow`, `toast-bg`, `toast-border`, `toast-shadow`, `toast-badge`. `widgets.slint`, `glass.slint` and `dialogs.slint` no longer hold hex colours.

### Changed

- Cinder: viền thẻ (`GroupBox`, `GlassSurface`) sáng hơn ở mép trên như thẻ WinUI (`card-border`). Bảng màu Cinder viết bằng màu gốc có tên và độ trong (`separator`, `sidebar-sel`, `sidebar-hover` theo mức WinUI), giá trị gần như không đổi.
- Cinder: card edges (`GroupBox`, `GlassSurface`) are lighter along the top, like WinUI cards (`card-border`). The Cinder palette is written as named base colours with alpha (`separator`, `sidebar-sel`, `sidebar-hover` follow WinUI's levels); the values barely change.
- Liquid Glass: chữ đủ tương phản trên mọi hình nền. Độ đục tối thiểu của thẻ, thanh bên và cửa sổ cao hơn, nên `label` trên thẻ đạt 4.5:1 ở mọi kiểu kính kể cả trên nền trắng. Ở nền sáng, đường ngăn và ô chọn thanh bên chuyển sang màu tối để thấy được; viền công tắc tắt đậm hơn (`#6e6e73`).
- Liquid Glass: text holds its contrast over any wallpaper. Cards, the sidebar and the window have a higher minimum opacity, so `label` on a card reaches 4.5:1 in every style, even over white. In light mode, separators and the sidebar selection turn dark so they show; the off-switch edge is darker (`#6e6e73`).
- Liquid Glass: bo góc giống Cinder (`r-group` 12px, `r-hero` 14px, `r-control` 8px, `r-popup` 12px); nút dạng viên thuốc giữ nguyên.
- Liquid Glass: radii match Cinder (`r-group` 12px, `r-hero` 14px, `r-control` 8px, `r-popup` 12px); pill-shaped controls stay pills.
- `tools/contrast.py` đọc được theme hiện tại và kiểm tra cả hai theme (Cinder đặc và trên Mica, Liquid Glass ở ba kiểu kính trên năm nền giả định). CI chạy nó trên `ui/theme.slint` ở mỗi PR. Xem [docs/BUILD.md](docs/BUILD.md).
- `tools/contrast.py` reads the current theme and checks both themes (Cinder solid and over Mica, Liquid Glass in all three styles over five reference backdrops). CI runs it on `ui/theme.slint` on every PR. See [docs/BUILD.en.md](docs/BUILD.en.md).

## [0.7.0] - 2026-12-17

### Added

- Theme có tên: bảng màu hiện tại (bề mặt xám trung tính Windows 11, nền tối màu than) tên là **Cinder**. Đầu vào thứ ba `Theme.family` (chỉ số trong `Theme.families`, mặc định `0` = Cinder) để thêm theme sau này; `Theme.family-name` cho tên đang chọn. App không đặt `family` vẫn là Cinder, màu không đổi.
- Named themes: the current palette (Windows 11 neutral surfaces, charcoal in dark mode) is called **Cinder**. A third input `Theme.family` (an index into `Theme.families`, default `0` = Cinder) leaves room for more themes; `Theme.family-name` gives the selected name. Apps that never set `family` stay on Cinder with unchanged colors.
- `AppearanceGroup`: hàng "Chủ đề" chọn theme ở đầu nhóm (`show-family`, bật mặc định; `family-changed(int)` để app lưu).
- `AppearanceGroup`: a "Theme" row at the top of the group (`show-family`, on by default; `family-changed(int)` for the app to save).
- Theme thứ hai **Liquid Glass** (`Theme.family = 1`, `Theme.families` giờ là `["Cinder", "Liquid Glass"]`, `Theme.glass` bật khi chọn): bề mặt trong mờ có `backdrop-blur`, viền phản xạ Fresnel 135° (`Theme.glass-border`), viền trong, lớp bóng chéo, vòng bóng tiếp xúc ở nền sáng; bo góc lớn hơn (`r-group` 16px, `r-hero` 18px, `r-control` 10px, `r-popup` 16px); `Sidebar` thành đảo nổi; `Segmented`, `PillButton` và mục thanh bên bo dạng viên thuốc; núm `Switch` và `Slider` thành thấu kính trong khi nhấn hoặc kéo. Cinder (`family = 0`, mặc định) giữ nguyên màu và hình. Hướng dẫn: [docs/liquid-glass.md](docs/liquid-glass.md).
- Second theme **Liquid Glass** (`Theme.family = 1`; `Theme.families` is now `["Cinder", "Liquid Glass"]`; `Theme.glass` is true while it is selected): translucent surfaces with `backdrop-blur`, a 135° Fresnel rim (`Theme.glass-border`), an inner rim, a diagonal sheen and a contact ring on light surfaces; larger radii (`r-group` 16px, `r-hero` 18px, `r-control` 10px, `r-popup` 16px); the `Sidebar` becomes a floating island; `Segmented`, `PillButton` and sidebar entries turn pill-shaped; the `Switch` and `Slider` knobs become a clear lens while pressed or dragged. Cinder (`family = 0`, the default) keeps its colors and shapes. Guide: [docs/liquid-glass.md](docs/liquid-glass.md).
- Vật liệu kính: `Theme.glass-style` chọn một trong `Theme.glass-styles` (`Regular` mờ dày, `Clear` vừa, `Crystal` gần trong suốt) và `Theme.glass-opacity` (0 đến 1, mặc định 0.35) chỉnh độ đục. Token mới `glass-blur`, `glass-blur-heavy`, `glass-popup` (nền popup có mức đục tối thiểu để chữ trong `Dialog`, `ListSheet`, `ContextMenu`, `Flyout` vẫn đọc được ở `Crystal`), `glass-inner-rim`, `glass-ambient-ring`, `glass-pill-border`, `glass-sheen`, `glass-shadow`. Ở Cinder các token này bằng màu Cinder cũ (`glass-popup` = `group`, `glass-border` = `separator`).
- Glass material: `Theme.glass-style` picks one of `Theme.glass-styles` (`Regular` heavier frost, `Clear` medium, `Crystal` nearly clear) and `Theme.glass-opacity` (0 to 1, default 0.35) sets the frost. New tokens `glass-blur`, `glass-blur-heavy`, `glass-popup` (a popup fill with a minimum opacity so text in `Dialog`, `ListSheet`, `ContextMenu` and `Flyout` stays legible at `Crystal`), `glass-inner-rim`, `glass-ambient-ring`, `glass-pill-border`, `glass-sheen`, `glass-shadow`. Under Cinder they resolve to the old Cinder values (`glass-popup` = `group`, `glass-border` = `separator`).
- `AppearanceGroup`: khi chọn Liquid Glass có thêm hàng "Kiểu kính" (Segmented) và "Độ đục kính" (thanh trượt có phần trăm), cùng callback `glass-style-changed(int)` và `glass-opacity-changed(float)` để app lưu. Đổi kiểu kính thì độ đục về mức của kiểu đó (0.45 / 0.20 / 0.05). Ẩn cùng hàng Chủ đề khi `show-family: false`.
- `AppearanceGroup`: with Liquid Glass selected it adds a "Glass style" row (Segmented) and a "Glass opacity" row (a slider with a percentage), plus `glass-style-changed(int)` and `glass-opacity-changed(float)` for the app to save. Picking a style resets the opacity to that style's level (0.45 / 0.20 / 0.05). Both hide with the Theme row under `show-family: false`.
- Component mới `Slider` (`value`, `minimum`, `maximum`, `step`, `enabled`, `changed(float)`, điều khiển bằng bàn phím có vòng focus) và `GlassSurface` (thẻ kính tự dựng: `fill`, `radius`, `blur`, `elevated`; ở Cinder là thẻ đặc thường).
- New components `Slider` (`value`, `minimum`, `maximum`, `step`, `enabled`, `changed(float)`, keyboard-operable with a focus ring) and `GlassSurface` (a custom glass card: `fill`, `radius`, `blur`, `elevated`; a plain solid card under Cinder).
- Tính năng `windows`: `FrameConfig.backdrop` (`BackdropMode`: `None` mặc định, `ClearGlass`, `CrystalAcrylic`, `Acrylic`, `Mica`, `Tabbed`) để DWM vẽ nền kính sau cửa sổ, nên dùng cùng `CornerMode::Smooth` hoặc `Auto`; `set_window_backdrop(window, mode, dark)` đổi nền lúc chạy mà không làm đen cửa sổ. `ClearGlass` khuyên dùng cho Liquid Glass. App dựng `FrameConfig` bằng `..Default::default()` không phải sửa gì.
- `windows` feature: `FrameConfig.backdrop` (`BackdropMode`: `None` by default, `ClearGlass`, `CrystalAcrylic`, `Acrylic`, `Mica`, `Tabbed`) has DWM paint a glass backdrop behind the window; use with `CornerMode::Smooth` or `Auto`; `set_window_backdrop(window, mode, dark)` switches it at runtime without blacking out the window. `ClearGlass` is the one to use for Liquid Glass. Apps that build `FrameConfig` with `..Default::default()` need no change.
- Trợ năng cho kính: `cino_ui::windows::is_transparency_enabled()`, `is_high_contrast_enabled()` và `should_reduce_transparency()` đọc thiết lập Windows; app đặt `Theme.reduced-transparency` theo đó, Liquid Glass bỏ blur và dùng nền đặc đủ tương phản, và app nên giữ `BackdropMode::None`.
- Accessibility for glass: `cino_ui::windows::is_transparency_enabled()`, `is_high_contrast_enabled()` and `should_reduce_transparency()` read the Windows settings; the app sets `Theme.reduced-transparency` from them, Liquid Glass then drops the blur and uses solid, high-contrast surfaces, and the app should keep `BackdropMode::None`.
- Tính năng tùy chọn `glass-optics`: module `cino_ui::glass` vẽ thấu kính quang học bằng CPU thành `slint::Image` (`GlassMaterial`, `render_showcase_scene_styled`, `Backdrop::composite_group`) cho cảnh trình diễn. Tắt mặc định nên không làm nặng app.
- Optional `glass-optics` feature: the `cino_ui::glass` module renders an optical lens on the CPU into a `slint::Image` (`GlassMaterial`, `render_showcase_scene_styled`, `Backdrop::composite_group`) for showcase scenes. Off by default, so apps carry none of it.
- Blur bên trong app (`backdrop-blur`) chỉ chạy với renderer Skia: bật tính năng `renderer-skia` và chạy `SLINT_BACKEND=winit-skia`. Với `renderer-femtovg` (mặc định của Yeager, UDM), nền DWM `ClearGlass` vẫn xuyên thấu và mờ, còn các thẻ giữ màu kính, viền và lớp bóng nhưng không làm mờ phần tử Slint phía sau.
- In-app blur (`backdrop-blur`) works only with the Skia renderer: enable the `renderer-skia` feature and run with `SLINT_BACKEND=winit-skia`. With `renderer-femtovg` (Yeager's and UDM's default), the DWM `ClearGlass` backdrop still shows through and blurs, while cards keep their glass tint, rim and sheen but do not blur the Slint content behind them.

### Changed

- `WindowFrame.smooth` và `FrameVisualState::smooth` (mới): khi DWM bo góc cửa sổ (`CornerMode::Smooth`, hoặc `Auto` trên Windows 11 có card đồ họa thật), `WindowShell` vẽ thân cửa sổ vuông và để DWM lo đường cong, không còn vệt tối mảnh giữa đường bo của DWM và đường bo tự vẽ ở giao diện tối. Viền 1px ở các cạnh thẳng vẫn giữ. App tự dựng `WindowFrame` trong Rust phải thêm `smooth: state.smooth` vào callback của `bind_frame` (thay đổi phá vỡ, vì vậy bản này là 0.7.0).
- `WindowFrame.smooth` and `FrameVisualState::smooth` (new): when DWM rounds the window (`CornerMode::Smooth`, or `Auto` on Windows 11 with a hardware display), `WindowShell` draws a square body and leaves the curve to DWM, so no thin dark seam shows between DWM's arc and a self-drawn one in dark mode. The 1px border on the straight edges stays. Apps that build `WindowFrame` in Rust must add `smooth: state.smooth` in their `bind_frame` callback (breaking, hence 0.7.0).
- Trợ năng: `CaptionButton`, `SidebarBrand`, `PillButton` được đọc là nút; `RadioRow`, `Swatch` là nút có trạng thái chọn; `Swatch` nhận focus bằng Tab và chọn bằng Space hoặc Enter, có vòng focus; nút xóa trong `ListSheet` có nhãn "Xóa"; nút đóng của `NoticeStrip` lớn hơn (28px), có nền khi rê chuột, nhãn "Đóng" và dùng được bằng bàn phím. Thông báo lỗi trong `ListSheet` dùng `danger-text` cho đủ tương phản. `FocusRing.radius` (mới) để vòng focus theo góc bo của control.
- Accessibility: `CaptionButton`, `SidebarBrand` and `PillButton` read as buttons; `RadioRow` and `Swatch` read as checkable buttons; `Swatch` takes Tab focus and selects with Space or Enter, with a focus ring; the `ListSheet` remove button is labelled "Remove"; the `NoticeStrip` dismiss button is larger (28px), shows a hover fill, is labelled "Dismiss" and works from the keyboard. The `ListSheet` error text uses `danger-text` for contrast. `FocusRing.radius` (new) lets the ring follow a control's corner radius.

## [0.6.0] - 2026-12-16

### Added

- `ListRow`: một dòng của danh sách phẳng (lượt tải, tệp, lịch sử), không thẻ riêng cho từng dòng mà có vạch mảnh giữa các dòng; rê chuột hoặc chọn thì nền nhạt và vạch ẩn đi, dòng đang chọn có vạch nhấn ngắn ở mép trái (`indicator`), `last` bỏ vạch ở dòng cuối. Đưa về từ UDM.
- `ListRow`: one row of a flat list (downloads, files, history), with a hairline between rows instead of a card per row; hover or selection shows a soft fill and hides the line, the selected row gets a short accent bar inside its left edge (`indicator`), and `last` drops the line under the final row. Promoted from UDM.
- `SidebarItem.indicator` (tắt mặc định): vạch nhấn ngắn nằm trong mép trái mục đang chọn, như Windows 11 Settings; mục được cắt theo góc bo để vạch không lòi ra ngoài. Đặt `height: 32px` cho thanh trang Cài đặt gọn hơn.
- `SidebarItem.indicator` (off by default): a short accent bar inside the selected entry's left edge, like Windows 11 Settings; the entry clips to its rounded corner so the bar never pokes out. Set `height: 32px` for a denser Settings page rail.
- `AppLayout.sidebar-width` (mặc định 0): tô `Theme.sidebar-bg` ở phần trái của dải caption, để màu thanh bên chạy liền tới mép trên, không còn góc khuyết dưới dải. Chỉ là màu: không chứa gì, không nhận click, cả dải vẫn kéo được, nên vẫn đúng quy tắc dải caption.
- `AppLayout.sidebar-width` (0 by default): paints `Theme.sidebar-bg` on the left part of the caption strip, so the sidebar color runs up to the top edge with no notch under the strip. Paint only: it holds nothing and takes no clicks, and the whole strip still drags, so the caption-strip rule holds.
- `Page.title`: tiêu đề trang (cỡ `fs-page`) cho cửa sổ không có hàng tiêu đề hợp nhất; để trống khi `TitleBar` đã hiện tên trang.
- `Page.title`: a page heading (`fs-page`) for windows without a unified title row; leave it empty when the `TitleBar` already shows the page name.
- `IconPalette.slate`: màu xám xanh trung tính cho icon tiện ích hoặc chung chung, để tím dành cho logo.
- `IconPalette.slate`: a neutral blue-grey for utility or generic glyphs, leaving violet for the brand mark.

### Changed

- Bảng màu theo Windows 11: nền tối chuyển từ gần đen pha xanh lạnh (#131315) sang xám than của WinUI (`window-bg` #202020, `group` #2b2b2b, `sidebar-bg` #1c1c1c); nền sáng #f3f3f3; chữ theo độ mờ chữ chính/phụ của WinUI. `tools/contrast.py` vẫn đạt (thấp nhất: `label2` nền sáng 6.0:1).
- Windows 11 palette: dark surfaces move from a cool near-black (#131315) to the WinUI charcoal greys (`window-bg` #202020, `group` #2b2b2b, `sidebar-bg` #1c1c1c); light mode uses the WinUI #f3f3f3 base; text uses the WinUI primary/secondary alphas. `tools/contrast.py` still passes (worst: light `label2` 6.0:1).

## [0.5.0] - 2026-12-16

### Added

- Token mới: `label3` (chữ cấp ba), `control-off-ring`, `success-text` / `warning-text` / `danger-text` (màu chữ trạng thái đủ tương phản trên nền sáng), `r-hero`, lưới khoảng cách `sp-1`..`sp-8`, `content-max`, thang chữ `fs-display` / `fs-page` / `fs-heading` / `fs-caption`.
- New tokens: `label3` (tertiary text), `control-off-ring`, `success-text` / `warning-text` / `danger-text` (status text colors with enough contrast on light surfaces), `r-hero`, the `sp-1`..`sp-8` spacing grid, `content-max`, and the `fs-display` / `fs-page` / `fs-heading` / `fs-caption` type steps.
- Token `sidebar-hover`: nền hàng thanh bên khi rê chuột, nhạt hơn `sidebar-sel`; `SidebarItem` và `SidebarBrand` dùng `sidebar-sel` khi đang nhấn, nên rê chuột, nhấn và đang chọn không còn trùng màu.
- New token `sidebar-hover`: the sidebar row hover fill, a step below `sidebar-sel`; `SidebarItem` and `SidebarBrand` show `sidebar-sel` while pressed, so hover, press and selection no longer share one color.
- Component mới: `StatTile`, `SummaryCard`, `BadgeTone` (thuộc tính `tone` của `Badge`), `Toast`, `SidebarSection`; `SidebarItem.dot`; `Page.description`.
- New components: `StatTile`, `SummaryCard`, `BadgeTone` (the `Badge.tone` property), `Toast`, `SidebarSection`; `SidebarItem.dot`; `Page.description`.
- Hàng tiêu đề hợp nhất (tùy chọn): `TitleBar.title-alignment` / `title-inset` / `title-size` / `title-weight`, `WindowFrame.button-height`, và `FrameConfig.button_height` cho hit-test native (nút caption thấp hơn dải tiêu đề, phần dưới nút vẫn kéo được).
- Unified title row (opt-in): `TitleBar.title-alignment` / `title-inset` / `title-size` / `title-weight`, `WindowFrame.button-height`, and `FrameConfig.button_height` for native hit-testing (caption buttons shorter than the strip, the strip below them still drags).
- `FrameConfig.corners` (`CornerMode`: `Classic` mặc định, `Smooth`, `Auto`): `Smooth` để DWM bo góc mịn có bóng đổ trên Windows 11 thay cho region GDI; `Auto` chỉ chọn `Smooth` khi máy chạy Windows 11 và có card đồ họa thật (không phải máy ảo hay driver hiển thị cơ bản), còn lại giữ region.
- `FrameConfig.corners` (`CornerMode`: `Classic` default, `Smooth`, `Auto`): `Smooth` lets DWM draw anti-aliased corners with the Windows 11 shadow instead of the GDI region; `Auto` picks `Smooth` only on Windows 11 with a hardware display adapter (not a VM or the basic display driver) and keeps the region elsewhere.
- Glyph mới `Icons.pack-block` (bát giác có thanh ngang, màu đỏ của bảng màu) cho trang chặn quảng cáo hoặc chặn nội dung; hình vẽ riêng của kit, nguồn `ui/glyphs/sources/block.svg`.
- New glyph `Icons.pack-block` (an octagon with a bar, in the palette red) for ad-blocking or content-blocking pages; original kit artwork, source `ui/glyphs/sources/block.svg`.
- `TitleBar.title-parent`: tiêu đề trang con dạng "Chung › Giấy phép" như breadcrumb của Windows 11 Settings, tên trang cha màu `label2`. Chỉ là chữ, dải tiêu đề vẫn kéo được.
- `TitleBar.title-parent`: a sub-page title that reads "General › License", like the Windows 11 Settings breadcrumb, with the parent in `label2`. Text only, so the strip still drags.
- Glyph mới `Icons.pack-home` (ngôi nhà, tím), `Icons.pack-network` (bộ định tuyến, cam), `Icons.pack-license` (tài liệu có ruy băng, xanh dương), hình Fluent filled cùng kiểu với các icon thanh bên.
- New glyphs `Icons.pack-home` (house, violet), `Icons.pack-network` (router, orange), `Icons.pack-license` (document with a ribbon, blue), Fluent filled shapes in the same style as the other sidebar icons.
- `RadioRow.icon` / `icon-size` (mặc định 20px): biểu tượng vuông đặt trước tên, tên vẫn dùng font và độ đậm của kit (đậm khi đang chọn). Dùng cho danh sách thương hiệu như nhà cung cấp DNS để mọi dòng cùng một kiểu; bỏ qua khi có `logo`.
- `RadioRow.icon` / `icon-size` (20px by default): a square icon before the name, which keeps the kit's font and weight (bold when selected). For lists of brands such as DNS providers, so every row reads the same; ignored while `logo` is set.

### Changed

- Icon điều hướng và thanh bên (`pack-shield`, `pack-bolt`, `pack-globe`, `pack-block`, `settings`, `theme`) chuyển từ PNG 96px sang SVG: Slint vẽ đúng kích thước hiển thị nên mép mượt, không còn răng cưa khi thu nhỏ còn 18px. Hình và màu giữ nguyên; `tools/pack_svg.py` tạo SVG từ nguồn Fluent.
- The navigation and sidebar icons (`pack-shield`, `pack-bolt`, `pack-globe`, `pack-block`, `settings`, `theme`) move from 96px PNGs to SVG: Slint draws them at the shown size, so their edges stay smooth instead of jagged when shrunk to 18px. Shapes and colors are unchanged; `tools/pack_svg.py` writes the SVG from the Fluent source.
- Font chuyển từ Be Vietnam Pro sang **Inter** (4 trọng lượng, cắt gọn Latin + tiếng Việt); `fs-title` 15 -> 18px, `fs-body` 13 -> 14px, `fs-sub` 11.5 -> 12.5px, line-height 1.21 -> 1.25 / 1.3 / 1.36.
- Font moves from Be Vietnam Pro to **Inter** (4 weights, Latin + Vietnamese subset); `fs-title` 15 -> 18px, `fs-body` 13 -> 14px, `fs-sub` 11.5 -> 12.5px, line height 1.21 -> 1.25 / 1.3 / 1.36.
- Bề mặt tối tách lớp rõ hơn (`window-bg` #131315, `group` #28282c, `sidebar-bg` đặc #1c1c1f), `separator` đậm hơn; bo góc `r-group` 10 -> 12px, `r-control` 7 -> 8px, `r-popup` 11 -> 12px; nút đóng theo màu Windows 11 (#c42b1c).
- Dark surfaces separate more clearly (`window-bg` #131315, `group` #28282c, opaque `sidebar-bg` #1c1c1f), stronger `separator`; radii `r-group` 10 -> 12px, `r-control` 7 -> 8px, `r-popup` 11 -> 12px; the close button uses the Windows 11 red (#c42b1c).
- `Switch` tắt có viền 1px để đạt tương phản 3:1; `PowerButton` 80px có quầng sáng khi bật; tiêu đề `GroupBox` 13px đậm màu chữ chính; `ValueRow` dạng nhãn dùng màu chữ trạng thái.
- The off `Switch` gets a 1px ring for 3:1 contrast; `PowerButton` is 80px with a halo when on; `GroupBox` headings are 13px semibold in the primary label color; pill `ValueRow` uses the status text color.
- Phụ thuộc được làm mới hằng ngày: workflow `deps.yml` nâng mọi crate, kể cả slint, lên bản tương thích mới nhất rồi mở một pull request để duyệt; CI thêm bước kiểm tra lỗ hổng RustSec. `rust-version` nâng từ 1.82 lên 1.95, mức tối thiểu mà slint 1.19 cần. Cargo.lock vượt qua RUSTSEC-2026-0649, -0650, -0659 (serde_json) và thay các bản serde đã bị gỡ.
- Dependencies refresh daily: the `deps.yml` workflow moves every crate, slint included, to its newest compatible release and opens one pull request for review; CI adds a RustSec vulnerability check. `rust-version` rises from 1.82 to 1.95, the minimum slint 1.19 needs. Cargo.lock clears RUSTSEC-2026-0649, -0650, -0659 (serde_json) and replaces the yanked serde releases.
- Phần gọi API Windows (tính năng `windows`) chuyển từ windows-sys 0.59 lên 0.101.
- The Windows API bindings (the `windows` feature) move from windows-sys 0.59 to 0.101.

## [0.4.9] - 2026-12-14

### Added

- Bố cục cửa sổ `AppLayout`: dải caption (`TitleBar`) chiếm toàn bộ chiều ngang trên cùng, vùng nội dung (menu, thanh bên, thanh công cụ) nằm bên dưới dải caption, kèm hằng hợp đồng `cino_ui::layout::CAPTION_STRIP_HEIGHT` (44) và kiểm tra bố cục gallery.
- `AppLayout` window layout: the caption strip (`TitleBar`) spans the full width on top and the content row (menu, sidebar, toolbars) sits below the strip, with the `cino_ui::layout::CAPTION_STRIP_HEIGHT` (44) contract constant and a gallery layout test.

## [0.4.8] - 2026-12-13

### Added

- Ba biểu tượng màu mới cho nút Settings: `check-updates` (Check for Updates), `drop-target` (Open Drop Target), `instruction` (Instruction); hình Fluent gốc ở revision đã ghim, gradient hai mực theo bảng màu sẵn có (xanh dương, tím, hổ phách), PNG 96px, dùng chung cho cả bản tối và bản sáng.
- Three new colored icons for the Settings buttons: `check-updates` (Check for Updates), `drop-target` (Open Drop Target), `instruction` (Instruction), drawn from genuine Fluent geometry at the pinned revision with two-ink palette gradients (blue, violet, amber) as 96px PNGs shared by the dark and light themes.

## [0.4.7] - 2026-12-12

### Fixed

- TextField forwards accessible-label to inner text input (placeholder fallback), so UIA/AccessKit names the editable element instead of leaving it unnamed.

## [0.4.6] - 2026-12-12

### Fixed

- Nút thu nhỏ trên thanh tiêu đề tùy chỉnh nay thu nhỏ cửa sổ xuống thanh tác vụ; thả chuột ngoài nút hoặc hủy thao tác sẽ không thu nhỏ cửa sổ.
- The minimize button on custom title bars now minimizes the window to the taskbar; releasing outside the button or cancelling the press leaves the window unchanged.

## [0.4.4] - 2026-12-11

### Fixed

- Phân loại hit-test khung cửa sổ theo tọa độ window rect thay vì client rect: viền resize vô hình của DWM làm lệch điểm góc SE vào vùng nút đóng và điểm caption xuống dưới dải caption.

## [0.4.3] - 2026-12-11

### Fixed

- Khôi phục DWM non-client rendering (`DWMNCRP_ENABLED`): bản 0.4.2 tắt NC rendering để bỏ bóng ngoài, nhưng đó là nghi phạm chính khiến kéo cạnh và phóng to cửa sổ không hoạt động; phép đo bóng trước đó không hợp lệ nên bóng ngoài có thể quay lại cho tới khi có phép đo đúng.

## [0.4.1] - 2026-12-11

### Fixed

- Nút phóng to trên thanh tiêu đề tùy chỉnh nay nhận click đúng: bấm nút phóng to sẽ phóng to hoặc khôi phục cửa sổ như mong đợi.

## [0.4.0] - 2026-12-10

### Added

- Các thành phần khung cửa sổ dùng chung trạng thái native để đồng bộ nút phóng to, màu tiêu đề khi mất focus và bán kính bo góc; ứng dụng nối một thuộc tính `WindowFrame` với `windows::bind_frame`.

- Khung cửa sổ Windows dùng hit-test native cho kéo, đổi cỡ và các nút tiêu đề; gallery có nút phóng to hỗ trợ Snap Layouts. Hỗ trợ bán kính nhỏ 4 DIP và bán kính tùy chọn; trạng thái bo góc tách riêng cho từng cửa sổ, không phụ thuộc kết quả thiết lập DWM.

- CI chạy selftest cho mọi công cụ cổng của kit trước khi kiểm tra: công cụ hỏng thì cổng báo đỏ thay vì cho qua.

- Cổng kiểm tra tính năng phụ thuộc bị cấm (`tools/feature_check.py` + `tools/forbidden-features.toml`) chạy trong CI: bản dựng của kit không còn kéo theo feature bị cấm của thư viện phụ thuộc.

- Bộ phát hiện shadow (`tools/shadow_check.py`): bắt các bản sao Slint cục bộ trong app tiêu thụ khi chúng lệch khỏi kit.

- Ảnh mẫu trong `docs/screenshots/` có tệp provenance đi kèm (`*.png.json`) ghi commit, phiên bản kit và hash của ảnh; cổng độ tươi trong CI đỏ khi giao diện đã đổi mà ảnh chưa chụp lại.

### Changed

- Cổng drift của kit tự kiểm chứng trong CI và fail-closed: drift không còn qua được khi cổng tự hỏng. Danh sách ngoại lệ drift của Yeager đã gỡ bỏ, chế độ kiểm tra Yeager chuyển sang chặn cứng.

- Chụp lại toàn bộ 13 ảnh mẫu từ bản dựng gallery 0.4.0 (sáng + tối, khung 880x620, riêng ảnh cửa sổ nhỏ giữ 700x500); provenance của từng ảnh ghi phiên bản 0.4.0 và commit phát hành.

## [0.3.2] - 2026-12-09
### Added

- Hai feature passthrough chọn renderer: `renderer-femtovg` (`slint/renderer-femtovg`) và `renderer-software` (`slint/renderer-software`). Gallery giữ nguyên dựng hình `femtovg` bằng cách bật `renderer-femtovg` của kit.

### Fixed

- Feature `winit` không còn ép `slint/renderer-femtovg`: app tiêu thụ (gói SIZE của Yeager) đổi được sang renderer software. Renderer là lựa chọn của app.

## [0.3.1] - 2026-12-09

### Added

- Ba biểu tượng màu mới cho thanh điều hướng: `pack-shield` (Engine), `pack-bolt` (TCP), `pack-globe` (DNS); hình lấy từ Fluent gốc đã ghim, tô gradient hai màu theo bảng màu sẵn có (xanh lá, hổ phách, xanh dương). Các biểu tượng nét `shield`, `bolt`, `globe` giữ nguyên cho chỗ dùng nội tuyến.

## [0.3.0] - 2026-12-08

### Added

- Bốn icon pack mới cho sidebar (`lists`, `dialogs`, `shapes`, `theme`): hình Fluent gốc ở revision đã ghim, phủ gradient hai mực theo hue, PNG 96px.

### Changed

- Đổi tên `udm-*` sang tên chuẩn, không giữ alias: `settings`, `info-filled`, `check-circle`, `sync`, `chevron-right-filled`, `add-circle`. Sidebar dùng pack, nét mảnh chỉ còn là bộ inline utility.

- Tên hiển thị gallery: `Cino UI gallery` và `Cino UI`; ảnh chụp `controls-dark.png` và `controls-light-en.png` mới cho README.
### Fixed

- Sửa lỗi góc cửa sổ trên máy có GPU: `apply_chrome_when_ready()` thử lại bounded sau frame đầu để region không bao giờ mất vì HWND lên chậm, region dựng từ visible bounds (`DWMWA_EXTENDED_FRAME_BOUNDS`) nên cung luôn khớp góc nhìn thấy.

- Sửa khung cửa sổ frameless: Windows không còn vẽ lại thanh caption gốc lên caption tùy chỉnh, và vùng client khớp toàn bộ cửa sổ cả khi phóng to (chặn `WM_NCPAINT`, `WM_NCACTIVATE`, `WM_NCUAHDRAWCAPTION`, `WM_NCUAHDRAWFRAME`; xử lý `WM_NCCALCSIZE` khi `wparam = 0`).

## [0.2.2] - 2026-12-08

### Added

- Phát hành trên crates.io với trusted publishing qua GitHub Actions.

### Fixed

- Trang crates.io hiển thị đúng hình ảnh và badge phiên bản nhờ bổ sung metadata repository và badge động.

## [0.2.1] - 2026-12-08

Bản tiếp theo chưa định số hiệu. 0.2.0 đã gắn tag `v0.2.0` ngày 2026-12-07.

### Added

- Thêm `select_backend()` (corner preference ngay khi tạo HWND) và `apply_chrome_when_ready()` (gắn chrome khi HWND đã có); `apply_chrome` cũ vẫn gọi được như trước.

### Changed

- Khung cửa sổ: góc bo 8px bằng window region native (`CreateRoundRectRgn` + `SetWindowRgn`, bán kính 8 DIP nhân theo DPI), thay cung Slint 14px; `Theme.r-window` còn `8px`. Không bóng DWM theo thiết kế, mép cắt răng cưa khoảng 1px. Chi tiết ở `docs/DESIGN.md` mục 5.

## [0.2.0] - 2026-12-07

Tương thích: Slint 1.19.1, feature `compat-1-2`. Edition 1.18 là mặc định khi biên dịch `.slint` trực tiếp. Edition 1.19 là opt-in (`CompilerConfiguration::with_edition((1, 19))`), gallery của repo này đã bật. Không đổi dependency Cargo (D2 vẫn hoãn).

### Added

- `Motion`: mọi `duration` trong `ui/` đi qua global này. `reduced` đưa fast/base/slow về 0ms. Phần phát hiện reduced-motion của hệ điều hành là phần thay được.
- `FocusRing` và `InputModality`: vòng focus chỉ hiện khi Tab. Chuột tắt vòng cho đến lần Tab sau.
- `focus-ring`: tối là `#ffffff`, sáng là `#000000`, để vòng đạt 3:1 trên nền accent và trên `window-bg`, `group`, `group-alt`. Accent xanh lá và cam trên theme tối thêm vòng trong `#000000`, vì một màu không đạt 3:1 với cả nền đó và bề mặt tối.
- Dialog: `DialogFrame`, `DialogHeader`, `DialogBody`, `DialogFooter`, `NoticeStrip`, `CountdownPill`, `PathPicker`. Footer giãn hint theo chiều ngang, không dùng `alignment: end`. `expired` của CountdownPill bắn một lần khi chạm 0, và bắn lại sau khi được lên dây.
- `LinkRow`: logo, tên, địa chỉ, vòng focus khi Tab. `BrandMark` vẫn ở phía app.
- `PillButton` có `loading`: chấm 8px, nhóm nhãn vẫn giữa, bấm bị nuốt.
- `ProgressBar` xác định và không xác định, màu theo `Theme`. `ContextMenu` trong cửa sổ (menu khay vẫn là menu native).
- Chrome: `WindowShell` cắt hover nút đóng theo cung 14px. `WindowMoveArea` phủ thanh tiêu đề.
- Gallery probe và CLI chụp: `Window::take_snapshot`, dự phòng `tools/os_capture.ps1`.

### Changed

- Giấy phép PolyForm Noncommercial 1.0.0, hiệu lực từ 0.2.0. Tag baseline 0.1.0 giữ nguyên văn bản MIT lịch sử.
- Thang chữ: `fs-sub` giữ 11.5px. `lh-sub`, `lh-body`, `lh-title` là 1.21, sàn từ usWinAscent của Be Vietnam Pro (1.526em so với hhea 1.265em).

## [0.1.0] - 2026-11-04

Bản đầu, tách từ Yeager (master 7962d1e) và skill ui-theme-accent (EasyKey).

### Added

- `Theme`: 2 đầu vào `dark` + `accent`, mọi màu khác suy ra; thêm `accents`, `success`, `danger`, `warning`, `scrim`, `shadow`, `close-hover`, `close-pressed`.
- `Lang.t(vi, en)`.
- `Icons` + `Icon`: 14 icon vector 24 đơn vị (sliders, shield, bolt, globe, appearance, power, home, refresh, info, check, close, chevron-right, plus, minus).
- Widget: Switch, GroupBox, Row, RowSeparator, ToggleRow, Segmented, PillButton, RadioRow, Swatch, TextField, ValueRow, PowerButton, ScrollBar, Badge, LinkText.
- Điều hướng: Sidebar, SidebarBrand, SidebarItem (nhận `IconData` thay cho `kind` của Yeager), Page.
- Khung cửa sổ: CaptionButton, TitleBar, WindowShell, ResizeEdge, ResizeFrame.
- Popup: Dialog, ListSheet (DomainListSheet của Yeager, tổng quát hóa), Flyout (thử nghiệm).
- AccentPicker, AppearanceGroup, AccentLogo (BrandMark của Yeager, tổng quát hóa).
- Rust: `library_paths()`, `color`, `tray` (TrayArt, Recolor Flat/Ombre, badge cập nhật), `window` (feature `winit`), `windows` (feature `windows`: Mica + bo góc, menu khay tối/sáng, cỡ icon khay theo DPI, đọc theme Windows).
- `tools/make_icons.py` có tham số (`--svg --out --name --logo-id`).
- Gallery `examples/gallery`.

[Unreleased]: https://github.com/iamcino/Cino-UI/compare/v0.20.3...HEAD
[0.20.3]: https://github.com/iamcino/Cino-UI/compare/v0.20.2...v0.20.3
[0.20.2]: https://github.com/iamcino/Cino-UI/compare/v0.20.1...v0.20.2
[0.20.1]: https://github.com/iamcino/Cino-UI/compare/v0.20.0...v0.20.1
[0.20.0]: https://github.com/iamcino/Cino-UI/compare/v0.19.0...v0.20.0
[0.19.0]: https://github.com/iamcino/Cino-UI/compare/v0.18.0...v0.19.0
[0.18.0]: https://github.com/iamcino/Cino-UI/compare/v0.17.0...v0.18.0
[0.17.0]: https://github.com/iamcino/Cino-UI/compare/v0.16.1...v0.17.0
[0.16.1]: https://github.com/iamcino/Cino-UI/compare/v0.16.0...v0.16.1
[0.16.0]: https://github.com/iamcino/Cino-UI/compare/v0.15.4...v0.16.0
[0.15.4]: https://github.com/iamcino/Cino-UI/compare/v0.15.3...v0.15.4
[0.15.3]: https://github.com/iamcino/Cino-UI/compare/v0.15.2...v0.15.3
[0.15.2]: https://github.com/iamcino/Cino-UI/compare/v0.15.1...v0.15.2
[0.15.1]: https://github.com/iamcino/Cino-UI/compare/v0.15.0...v0.15.1
[0.15.0]: https://github.com/iamcino/Cino-UI/compare/v0.14.3...v0.15.0
[0.14.3]: https://github.com/iamcino/Cino-UI/compare/v0.14.2...v0.14.3
[0.14.2]: https://github.com/iamcino/Cino-UI/compare/v0.14.1...v0.14.2
[0.14.1]: https://github.com/iamcino/Cino-UI/compare/v0.14.0...v0.14.1
[0.14.0]: https://github.com/iamcino/Cino-UI/compare/v0.13.1...v0.14.0
[0.13.1]: https://github.com/iamcino/Cino-UI/compare/v0.13.0...v0.13.1
[0.13.0]: https://github.com/iamcino/Cino-UI/compare/v0.12.1...v0.13.0
[0.12.1]: https://github.com/iamcino/Cino-UI/compare/v0.12.0...v0.12.1
[0.12.0]: https://github.com/iamcino/Cino-UI/compare/v0.11.3...v0.12.0
[0.11.3]: https://github.com/iamcino/Cino-UI/compare/v0.11.2...v0.11.3
[0.11.2]: https://github.com/iamcino/Cino-UI/compare/v0.11.1...v0.11.2
[0.11.1]: https://github.com/iamcino/Cino-UI/compare/v0.11.0...v0.11.1
[0.11.0]: https://github.com/iamcino/Cino-UI/compare/v0.10.1...v0.11.0
[0.10.1]: https://github.com/iamcino/Cino-UI/compare/v0.10.0...v0.10.1
[0.10.0]: https://github.com/iamcino/Cino-UI/compare/v0.9.1...v0.10.0
[0.9.1]: https://github.com/iamcino/Cino-UI/compare/v0.9.0...v0.9.1
[0.9.0]: https://github.com/iamcino/Cino-UI/compare/v0.8.1...v0.9.0
[0.8.1]: https://github.com/iamcino/Cino-UI/compare/v0.8.0...v0.8.1
[0.8.0]: https://github.com/iamcino/Cino-UI/compare/v0.7.2...v0.8.0
[0.7.2]: https://github.com/iamcino/Cino-UI/compare/v0.7.1...v0.7.2
[0.7.1]: https://github.com/iamcino/Cino-UI/compare/v0.7.0...v0.7.1
[0.7.0]: https://github.com/iamcino/Cino-UI/compare/v0.6.0...v0.7.0
[0.6.0]: https://github.com/iamcino/Cino-UI/compare/v0.5.0...v0.6.0
[0.5.0]: https://github.com/iamcino/Cino-UI/compare/v0.4.9...v0.5.0
[0.4.9]: https://github.com/iamcino/Cino-UI/compare/v0.4.8...v0.4.9
[0.4.8]: https://github.com/iamcino/Cino-UI/compare/v0.4.7...v0.4.8
[0.4.7]: https://github.com/iamcino/Cino-UI/compare/v0.4.6...v0.4.7
[0.4.6]: https://github.com/iamcino/Cino-UI/compare/v0.4.4...v0.4.6
[0.4.4]: https://github.com/iamcino/Cino-UI/compare/v0.4.3...v0.4.4
[0.4.3]: https://github.com/iamcino/Cino-UI/compare/v0.4.1...v0.4.3
[0.4.1]: https://github.com/iamcino/Cino-UI/compare/v0.4.0...v0.4.1
[0.4.0]: https://github.com/iamcino/Cino-UI/compare/v0.3.2...v0.4.0
[0.3.2]: https://github.com/iamcino/Cino-UI/compare/v0.3.1...v0.3.2
[0.3.1]: https://github.com/iamcino/Cino-UI/compare/v0.3.0...v0.3.1
[0.3.0]: https://github.com/iamcino/Cino-UI/compare/v0.2.2...v0.3.0
[0.2.2]: https://github.com/iamcino/Cino-UI/compare/v0.2.1...v0.2.2
[0.2.1]: https://github.com/iamcino/Cino-UI/compare/v0.2.0...v0.2.1
[0.2.0]: https://github.com/iamcino/Cino-UI/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/iamcino/Cino-UI/releases/tag/canonical-as-found-2026-12-06
