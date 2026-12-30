# Phòng mới

Trạng thái: đã duyệt ngày 29/12/2026. Thay cho quyết định bỏ phòng trong [bản thiết kế nuôi mèo](2026-12-29-phong-nuoi-design.md).

## Mục tiêu

- Phòng nhỏ còn 380 × 230 (cũ 628 × 300), mèo giữ nguyên cỡ như ngoài thanh.
- Có tủ đồ mèo: bấm vào thì cánh mở và hiện thẻ Trang phục.
- Đổi được kiểu và màu của từng thứ, hoặc cất đi. App nhớ mọi lựa chọn.
- Mèo không làm vỡ, không làm rơi thứ gì bạn đã bày.

Mở và cất phòng bằng ô **Mở phòng** trên thẻ mèo. Lần đầu cài, phòng vẫn tự mở để chọn mèo.

## Trong phòng

| Chỗ | Kiểu | Cất được |
|---|---|---|
| Tường | Chân mèo, Sọc, Chấm bi, Trơn | |
| Sàn | Ván gỗ, Gạch ca rô, Thảm trải | |
| Rèm | Buộc hai bên, Rủ thẳng, Diềm ngắn | Có |
| Thảm | Tròn, Sọc, Chân mèo | Có |
| Tủ đồ | Cổ điển, Tối giản, Nan chớp | |
| Trụ cào | Cây hai tầng, Nhà mèo, Xương rồng | Có |
| Tranh | Chân mèo, Con cá, Gương tròn | Có |
| Đồ trên kệ | Sách và cây, Xương rồng nhỏ, Gấu bông | Có |
| Góc phòng | Chậu cây, Thùng carton, Ghế lười | Có |

- Mỗi thứ có chỗ cố định, một kiểu và một màu. Màu nhớ theo chỗ, đổi kiểu không mất màu.
- Màu: 9 màu có sẵn như ở thẻ Trang phục, và hai thanh kéo để chọn màu bất kỳ.
- Cửa sổ, kệ, hộp đồ chơi và đèn treo thì cố định. Hộp đồ chơi vẫn mở thẻ đồ chơi. Ban đêm đèn sáng.
- Mèo lên được bệ cửa sổ, kệ, nóc tủ, thanh rèm, cây hai tầng, nóc nhà mèo, ghế lười, và chui vào thùng carton, hộp đồ chơi. Thứ nào đã cất thì mèo không tới nữa.
- Bóng, lật đật và quả bóng treo trên cây vẫn đẩy được. Chúng không vỡ và không rời khỏi phòng.

## Trang trí

Bấm nút cọ vẽ trên tường. Rê chuột thì thứ bên dưới sáng viền, bấm vào thì thẻ phía trên phòng hiện các kiểu và màu của nó. Hai mũi tên trên thẻ, hoặc phím trái phải, đi qua từng chỗ. Đổi gì thấy ngay trong phòng. Esc hoặc bấm lại nút cọ để thôi. Lúc đang trang trí thì bấm vào phòng không gọi mèo.

## Cách vẽ

27 kiểu có sẵn vẽ bằng máy vẽ 3D của app (`diorama.rs`). 36 kiểu bán trong shop dựng bằng Blender (`art/house.py`, `art/room.py`), cùng góc nhìn và ánh sáng.

- Mỗi kiểu là một ảnh nhỏ có sáu ô: phần giữ màu, phần được tô, bóng đổ, mỗi thứ cho ngày và đêm.
- Phần được tô vẽ bằng màu xám. Khi chạy, app tính lại đúng độ sáng cho màu bạn chọn, nên màu nào cũng có bóng và nếp đúng.
- Hoa văn tường và sàn tính lúc chạy, không tốn thêm ảnh.

## Trong code

| File | Việc |
|---|---|
| `decor.rs` mới | Các chỗ, kiểu, màu; đọc ghi `room.txt`; ghép ảnh phòng |
| `diorama.rs` | Mô hình phòng và từng món; phần đồ bếp giữ nguyên |
| `room.rs` | Nút, chế độ trang trí, thẻ trang trí, chỗ mèo đứng được |
| `props.rs` | Chỉ còn bóng, lật đật, bóng treo |
| `world.rs`, `skits.rs`, `life.rs` | Nóc tủ, ghế lười; bỏ các cảnh xô đồ |

`room.txt` mỗi dòng một chỗ, ví dụ `rug = paw 3a7ca5`. Dòng hỏng thì dùng mặc định.

Bản thiết kế Catcoin nói phòng sẽ bị bỏ. Điều đó không còn đúng. Các kiểu ban đầu mở sẵn, còn 36 kiểu thêm sau thì mua bằng xu, xem [Catcoin](2026-12-29-catcoin-design.md).

## Bấm vào đồ

- Món nào trong phòng bấm vào cũng có phản ứng, kể cả tường và sàn, và gần như kiểu nào cũng có trò riêng.
- Đèn, nến, rèm và tranh trăng giữ trạng thái tới lần bấm sau. Radio và máy hát phát nhạc, bấm lại thì tắt; mỗi lúc chỉ một máy kêu.
- Mèo tới xem. Bấm chỗ cao thì nó nhảy lên đó, bấm thùng carton hay lều thì nó chui vào.
- Lúc đang trang trí thì bấm là chọn món, không phải chơi.
- Code ở `trick.rs` và `tune.rs`. Nhạc tính ra lúc chạy, không có file âm thanh.

## Kiểm tra

- Đọc ghi `room.txt`, file hỏng; mọi kiểu đều có ảnh; màu mặc định tô lên ra đúng ảnh vẽ thẳng bằng màu đó.
- Mèo tới được mọi chỗ ở mọi cỡ và mọi kiểu; đổi kiểu trong lúc mèo đang đứng trên đó thì nó xuống đất.
- `--draw FOLDER menus` vẽ ra phòng mặc định, vài cách bày, ngày và đêm, thẻ trang trí.
