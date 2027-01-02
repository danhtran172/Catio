# Catcoin

Trạng thái: đã duyệt. Cả bốn bước đã có trong code, chưa commit. Bổ sung cho [bản thiết kế nuôi mèo](2026-12-29-phong-nuoi-design.md), thuộc đợt 2.

## Mục tiêu

- Có một loại xu để mua **trang phục** và **đồ trang trí**. Không mua được gì khác.
- Xu đến từ chính con mèo: nó tha về cho bạn. Chăm mèo không phải là việc làm công ăn lương, nên không thao tác chăm nào trả xu.
- Không phạt, không điểm danh, không mất xu, không tiền thật.

## Kiếm

| Nguồn | Được | Nhịp |
|---|---|---|
| Mèo tha về | 3 xu | Khoảng 30 phút một lần |
| Bếp | 2 xu | 20 phút mới có một lần |
| Cứ 2 giờ app chạy | 20 xu | Mèo tha về thành một cọc |
| Sinh nhật mèo (ẩn) | 200 xu | Mỗi năm một lần, đúng ngày đón mèo về, tính theo lịch ngoài đời chứ không theo tuổi mèo. Hôm đó không mở app thì lần mở sau vẫn có. Mèo lẳng lặng tha về một cọc, không chỗ nào trong app báo trước |
| Lần đầu có catcoin | 30 xu | Một lần, đủ mua một món rẻ. Người đang dùng bản cũ cũng được |

### Mèo tha về

Có một đồng hồ ẩn đếm tới 30 phút. Đếm xong thì mèo **có xu để tha**, và nó tha về ở lần xuất hiện lại gần nhất:

- Nó vừa chui ra từ sau icon, sau khi đã khuất hẳn.
- Quá 2 phút không có dịp nào thì nó tự chạy ra góc trái, khuất 5 đến 8 giây rồi về.

Về tới nơi, nó ngậm xu đi lại gần con trỏ, thả xuống thanh, ngồi nhìn bạn kèm hình đồng xu trên đầu.

**Đồng hồ chạy nhanh hay chậm** theo mức tình cảm:

| Mức | Tốc độ | Xu mỗi giờ |
|---|---|---|
| Dè chừng, Quen mặt | × 0,75 | 4,5 |
| Tin bạn | × 1 | 6 |
| Quấn bạn trở lên | × 1,25 | 7,5 |

**Lanh lẹ** nhân thêm vào đó. Mỗi món ăn làm mèo lanh lẹ thêm, thang 100: hạt khô 5, hạt trộn cá 10, pate gà 15, pate cá ngừ 25, cá nục 35, cá hồi 50. Lanh lẹ 100 thì đồng hồ chạy × 1,5, lanh lẹ 0 thì × 1 như bảng trên. Thức 1 giờ thì còn một nửa, ngủ thì chậm một nửa. Nhờ vậy mỗi món giữ mèo ở một mức riêng: ăn toàn hạt khô khoảng 6, toàn cá hồi khoảng 62. Cho ăn không ra xu, chỉ làm mèo tìm nhanh hơn, và mèo ăn hạt khô không bị thiệt so với trước.

**Đồng hồ đứng yên** khi app tắt, mèo đói hoặc khát hẳn, đang cọc, hoặc đã có 3 cọc xu nằm chờ.

**Ngủ sâu** thì mèo nằm yên, không đi lấy xu. Đồng hồ vẫn chạy, xu tìm được và cọc 20 xu cộng dồn lại. Khi được gọi dậy, lần đi lấy kế tiếp nó tha về tất cả trong một cọc.

Mèo chỉ đi tha khi bạn còn ở máy (chuột hoặc phím trong 60 giây gần nhất), không có app toàn màn hình, và nó không đang bận ăn, xin hay chơi. Chưa đủ điều kiện thì nó đợi, xu không mất.

### Xu nằm trên thanh

- Tối đa **3 cọc**. Xu không biến mất, tắt app mở lại vẫn còn.
- Bấm một cọc thì xu bay về chân mèo, hiện "+3" trong chốc lát. Không cần bấm trúng: vùng bấm rộng hơn hình 6 px mỗi bên.
- Mèo không ăn, không đá, không giẫm bay xu.
- Cọc nằm trên thanh, không đè lên icon của app. Bấm chỗ khác vẫn đi xuyên qua như cũ.

### Bếp

20 phút một lần, lượt nấu kế tiếp có xu. Trò nào cũng vậy: **làm trọn tới phần cuối cùng thì có xu**, đồng xu nằm ngay ở phần cuối đó trên thanh phần thưởng.

- Hụt thì đồng xu vẫn còn cho lượt sau, nhưng lượt nấu đã mất như bình thường.
- **Tủ lạnh đầy vẫn vào bếp được nếu đang có xu.** Phần ăn dư thì bỏ, thẻ ghi rõ trước khi chơi. Nếu không có luật này, mèo chỉ ăn khoảng một phần mỗi giờ nên tủ luôn đầy và nguồn này gần như không dùng được.

### Vì sao hai giờ một cọc

Trước đây sinh nhật là mỗi 12 giờ app, ra khoảng 17 xu mỗi giờ, và cọc 20 xu là mỗi 8 giờ. Từ 30/12/2026 sinh nhật theo lịch ngoài đời, một năm một lần, nên cọc 20 xu chuyển sang mỗi giờ để bù lại. Như vậy mèo đem về 20 xu quá thường, nên từ sau bản 0.2.7 là mỗi 2 giờ, và lên mức tình cảm không còn được xu. Giá món đồ giữ nguyên.

## Tiêu

### Trang phục

Mỗi chỗ 18 món, giá từ 10 đến 30 xu. 30 xu lúc đầu mua được một món bất kỳ, hoặc ba món đơn giản. Món sang nhất như vương miện hay áo phi hành gia là 30 xu, nên một lần sinh nhật mua được ít nhất sáu món.

| Đầu | Giá | | Cổ | Giá | | Thân | Giá |
|---|---|---|---|---|---|---|---|
| Nón len | 10 | | Vòng chuông | tặng sẵn | | Áo len | 20 |
| Mũ rơm | 15 | | Khăn quàng | 10 | | Áo sọc | 15 |
| Nơ | 10 | | Nơ cổ | 10 | | Áo choàng | 25 |
| Vương miện | 30 | | Huy chương | 20 | | Áo hoodie | 15 |
| Mũ phù thủy | 25 | | Ngọc trai | 30 | | Áo mưa | 15 |
| Mũ Noel | 15 | | Vòng hoa lei | 15 | | Áo khoác jean | 20 |
| Nón sinh nhật | 10 | | Khăn tam giác | 10 | | Áo ca rô | 10 |
| Mũ đầu bếp | 15 | | Cà vạt | 10 | | Áo Hawaii | 15 |
| Mũ cao bồi | 20 | | Cổ bèo | 15 | | Áo phao | 20 |
| Mũ lưỡi trai | 10 | | Yếm cá | 10 | | Áo yukata | 25 |
| Mũ nồi | 10 | | Dây chuyền tim | 25 | | Áo gấm Tết | 25 |
| Mũ ảo thuật | 25 | | Thẻ tên cá | 10 | | Váy ba lê | 20 |
| Mũ Viking | 25 | | Vòng gai | 15 | | Áo ong | 25 |
| Mũ ếch | 20 | | Máy ảnh | 25 | | Cánh thiên thần | 30 |
| Mũ cướp biển | 25 | | Trăng sao | 25 | | Áo khủng long | 25 |
| Vòng hoa | 15 | | Lá mùa thu | 15 | | Ba lô mèo | 20 |
| Tai nghe | 25 | | Khăn lông vũ | 20 | | Áo phi hành gia | 30 |
| Nón lá | 15 | | Túi bùa | 15 | | Mai rùa | 25 |

Mua một lần, mọi con mèo đều mặc được. Đổi màu miễn phí. Đang mặc món nào thì lưu theo từng con.

### Trang trí

Mỗi chỗ trong phòng có thêm bốn kiểu để mua, tổng 36 kiểu, giá từ 10 đến 30 xu. Các kiểu ban đầu vẫn miễn phí.

| Chỗ | Mua thêm |
|---|---|
| Tường | Trời sao 10, Mây trời 10, Ca rô vải 10, Cá nhỏ 15 |
| Sàn | Xương cá 10, Chiếu tatami 15, Đá mài 10, Bãi cỏ 15 |
| Rèm | Rèm ren 20, Rèm hạt 15, Rèm xếp 10, Rèm đèn 25 |
| Thảm | Cá khô 10, Bông hoa 10, Đám mây 15, Dưa hấu 10 |
| Tủ đồ | Tủ tai mèo 30, Tủ mây 20, Tủ sắt 20, Tủ hoàng gia 30 |
| Trụ cào | Nấm 25, Anh đào 30, Lâu đài 30, Bánh kem 25 |
| Tranh | Mặt trăng 10, Chân dung 20, Đồng hồ mèo 25, Dây ảnh 10 |
| Đồ trên kệ | Bể cá 20, Mèo thần tài 20, Radio cổ 20, Nến và đèn lồng 10 |
| Góc phòng | Đèn cây 20, Lều nhỏ 30, Máy hát 30, Máy kẹo 25 |

- Mua một lần, đổi qua đổi lại lúc nào cũng được. Đổi màu miễn phí.
- Món nào cũng có màu riêng lúc mới mua, tới khi bạn chọn màu cho chỗ đó.

### Cửa hàng

- Bấm số xu trên thẻ mèo, hoặc nút giỏ cạnh phòng, là vào cửa hàng.
- Bên trái là các mục cho mèo và cho nhà, giữa là các món, bên phải là món đang xem.
- Bấm một món thì thấy ngay trên mèo, hoặc trong hình phòng hiện tại của bạn ở khung bên phải, chưa mất xu. Món cho mèo thì mèo đứng trên bàn xoay, tự quay một vòng 9 giây để xem đủ 360 độ. Kéo để tự xoay, xoay tới đâu đứng lại tới đó. Phòng đang mở thì món đó cũng hiện thử trong phòng. Bấm Mua mới trừ xu và dùng luôn.
- Trong thẻ trang trí, kiểu chưa mua có ghi giá, bấm vào thì mở cửa hàng đúng món đó.
- Đồ đã mua ghi ở dòng `house` trong `purse.txt`.

### Mất bao lâu

Mua hết trang phục tốn 1.095 xu, mua hết trang trí tốn 660 xu, tổng 1.755 xu.

| Cách chơi, mô phỏng bằng `life/days.rs` từ mức Tin bạn | Xu mỗi giờ | Hết tủ đồ | Hết tất cả |
|---|---|---|---|
| Vụng, 2 giờ ghé bếp một lần | 18 | 59 giờ app | 96 giờ app |
| Bình thường, mỗi giờ một lần | 20 | 53 giờ app | 86 giờ app |
| Siêng, 15 phút một lần | 21 | 51 giờ app | 82 giờ app |

Số này đã gồm cọc 20 xu mỗi 2 giờ và 30 xu ban đầu, chưa gồm 200 xu sinh nhật mỗi năm.

## Giao diện

**Thẻ của mèo.** Ô Tủ đồ đã có trong khung Góc của mèo. Số xu nằm ở đầu thẻ, cạnh tên mèo, bấm vào thì mở Tủ đồ. Album mở từ mặt thông tin, chỗ 4 ảnh gần nhất, nên không cần ô riêng.

**Thẻ Tủ đồ.** Thêm phần mua vào thẻ Trang phục đang có, gồm mèo nhìn thẳng bạn bên trái, ba hàng Đầu, Cổ, Thân. Bấm một hàng thì ra đủ món của bộ phận đó, cả món đã có lẫn món trong shop, kèm hàng màu. Mỗi phần có ba trang, 8 ô một trang, lật bằng hai nút mũi tên hoặc con lăn chuột. Nút mũi tên bên trái tên hoặc phím Esc quay lại ba hàng, đồ đang thử vẫn giữ. Đồ trang trí là trang thứ hai, tên Nhà cửa.

- Số xu nằm cạnh tiêu đề thẻ.
- **Món đã có:** bấm là mặc hoặc dùng ngay, bấm Không thì cởi.
- **Món chưa có:** ghi giá. Bấm thì chỉ con mèo trong thẻ mặc thử, trên taskbar chưa đổi. Lúc đó dưới chân con mèo trong thẻ hiện nút **Mua nón len 60**. Mỗi chỗ thử được một món cùng lúc, nút Mua nói về món vừa bấm sau cùng. Bấm nút này mới mất xu, và món đó được mặc luôn.
- Không đủ xu thì nút mờ đi, ghi "Còn thiếu 12 xu".
- Đóng thẻ thì bỏ hết đồ đang thử.
- Không bán lại, không hoàn xu. Mua phải qua hai lần bấm ở hai chỗ khác nhau nên khó mua nhầm.

**Tên gọi:** "catcoin" trong cả hai ngôn ngữ, viết gọn là "xu" ở những chỗ hẹp. Tên hiển thị nằm một chỗ trong code để dễ đổi, vì nó trùng với một loại tiền mã hóa có thật.

## Trong code

| File | Việc |
|---|---|
| `purse.rs` mới | Toàn bộ luật: số xu, đồng hồ tha xu, đồng hồ bếp, mốc 8 giờ, món đã mua, mua hàng. Không biết gì về Windows |
| `coin.rs` mới | Các cọc xu trên thanh: hình, vùng bấm, bay về chân mèo. |
| `decor.rs` mới | Danh sách đồ trang trí, giá, món đang dùng |
| `clock.rs` | Mọi con số ở phần Kiếm |
| `dress.rs` | Thêm giá cho từng món |
| `life/care.rs` | Chuyến đi tha xu. Ngậm xu về và thả |
| `life.rs` | Chui ra từ sau icon thì tha xu về nếu đang có |
| `qte.rs`, `arcade.rs` | Đồng xu trong ba trò |
| `card.rs`, `glyphs.rs`, `tip.rs`, `words.rs` | Giá, mặc thử, nút Mua, trang Nhà cửa, số xu, hình đồng xu, nhãn |
| `nest.rs`, `goods.rs`, `kitchen.rs`, `diorama.rs` | Nệm, bát, tủ lạnh, bếp kiểu khác. Hai món đồ đứng |
| `config.rs` | Đọc và ghi `purse.txt` |

**Lưu:** `purse.txt` là của chủ, dùng chung cho mọi con mèo, cùng kiểu `tên = giá trị` như các file kia. Trong đó có số xu, các đồng hồ, số cọc đang nằm, món đã mua, đồ trang trí đang dùng. Đồ đang mặc hiện nằm trong `settings.txt`, và chuyển sang file của từng con khi làm phần Đón mèo. Mua xong hoặc nhặt xong là ghi ngay. Dòng nào hỏng thì bỏ qua, không mất các dòng khác.

File là chữ thường nên ai cũng mở ra được, và Cheat Engine với tới được bộ nhớ. Từ 01/01/2027 có một phép đối chiếu (`Purse::honest`):

- **Mức cho phép:** 30 xu ban đầu + quà + 35 xu × số giờ app chạy, giờ đang dở tính tròn một giờ. Quà là 200 xu sinh nhật, xu từ mã quà, và 20 xu cho mỗi mức tình cảm đã nhận tới bản 0.2.7. Người chơi giỏi nhất được khoảng 27 xu mỗi giờ. Tới bản 0.2.7 là 37, nên những giờ chơi trước khi có niêm phong vẫn tính 40 (`ONCE`).
- **Đem so:** xu đang có + xu đang nằm trên thanh hoặc mèo chưa tha về + giá mọi món đã mua (`bought`, ghi theo thứ tự mua và giá lúc mua).
- **Vượt mức thì:** tính lại mức chỉ với những giờ đã trọn. Khóa từng món từ mới mua nhất trở về trước cho tới khi phần còn lại vừa mức. Xu chỉ còn phần lẻ sau khi trừ giá các món giữ lại, rồi mất thêm 36% (`FINE`).
- **Báo cho người chơi:** một thẻ hiện trên đầu mèo, "Tài sản phi pháp đã bị thu hồi", ghi xu phi pháp, tiền phạt và số còn lại, không kể tên từng món (`notice.rs`). Nó ở đó tới khi bấm "Đã hiểu", tắt app rồi mở lại vẫn còn (`notice` trong `purse.txt`). Trong cửa hàng, món bị thu hồi có nhãn "Đã thu hồi" tới khi mua lại (`seized`).
- **Khóa** là trở lại thành món chưa mua: cởi khỏi mèo, gỡ khỏi phòng, mua lại được bằng xu thật. Món có trong file mà không có trong danh sách mua thì tính là mới nhất.
- **Ví từ bản cũ** không có thứ tự mua, nên khóa từ đồ trang trí, rồi trang phục, rồi món ăn. Số giờ lấy theo con mèo và nhân 4/3, vì trước đây lúc có app toàn màn hình chỉ đếm được ba phần tư.
- **Bộ nhớ:** số xu, số giờ, quà, xu chưa nhặt và các món đã có có một bản đối chiếu đã trộn, đổi sau mỗi lần ghi (`twin.rs`). Chương trình khác ghi đè lên thì số cũ trở lại và mất 36%.
- **File:** dưới `purse.txt` có một dòng niêm phong (`seal`) tính từ nội dung, mã máy của Windows và thư mục, nên sửa tay hay chép từ máy khác sang đều không khớp. Khi không khớp thì so với bản ghi cuối, nằm ở `HKCU\Software\Catio`: số giờ chỉ được hơn bấy nhiêu thời gian đã trôi qua, quà không được hơn. Chưa có bản ghi cuối thì lấy tuổi mèo làm mức trên và quà từ mã tối đa 1.000 xu, nhờ vậy ví của bản cũ vẫn mở được.
- **Mặc sẵn:** món ghi trong `settings.txt` hay `room.txt` mà chưa mua thì bị cởi ra, gỡ đi. Chỉ ví của bản cũ mới được tính là đã có.
- **Sinh nhật:** mỗi lần 200 xu cần ít nhất 10 giờ chơi (`YEARLY`), chỉnh lịch không đủ.
- **Tua nhanh:** giờ trong app không chạy nhanh hơn đồng hồ của Windows.
- **Vẫn qua được:** sửa file exe hoặc tự build, vì mã nguồn công khai; chỉnh đồng hồ Windows; xóa bản ghi cuối trong registry rồi sửa cả tuổi mèo, khi đó số giờ tối đa là từ ngày Catio ra đời. Chỉ máy chủ giữ xu mới chặn hết được.

Đổi giá món hay thêm nguồn xu thì xem lại `HOURLY`.

**Mặc đồ đã xong.** Đồ vừa 16 giống ở 5 dáng và mọi tư thế. Mặc đủ ba món thì vẽ một hình trên taskbar mất 2,3 đến 3,4 ms, không mặc gì là 1,3 đến 2,0 ms, xù lông là 11 đến 16 ms. Đo bằng test `how_long`.

**Có xu đã xong.** Chạy giả lập ba mức tình cảm, mỗi mức 5 giờ, đo được 4,2, 5,4 và 7,2 xu mỗi giờ, so với 4,5, 6 và 7,5 ở bảng trên. Phần hụt là lúc mèo chờ dịp để tha về. Hai chỗ làm rõ thêm so với bản duyệt:

- Lúc mèo ngồi chờ bạn nhặt, con trỏ lao tới nhanh không làm nó giật mình. Bình thường thì có.
- Đang ngậm xu mà có đồ chơi hay khách thì nó thả xu ngay tại chỗ.

**Mua được đã xong.** Ba chỗ làm rõ thêm so với bản duyệt:

- Món mèo đang mặc lúc mở app thì tính là đã có, vì trước đây mọi món đều miễn phí. Nhờ vậy hỏng `purse.txt` cũng không làm mèo mất đồ trên người.
- Đổi màu cho món đang thử thì màu đó được nhớ, dù chưa mua.

Không thêm thư viện nào.

## Thứ tự làm

1. **Mặc được đồ.** Đã xong, kèm thẻ Trang phục và pha màu.
2. **Có xu.** Đã xong. `purse.rs`, mèo tha về, nhặt xu, xu ở bếp, số xu trên thẻ.
3. **Mua được.** Đã xong. Thẻ Tủ đồ, mặc thử, mua trang phục.
4. **Trang trí.** 36 kiểu cho phòng, tương tác, và cửa hàng.

Mỗi bước chạy được riêng. Chưa xong bước 3 thì chưa phát hành, để không ai có xu mà không có chỗ tiêu. Bước 4 phát hành sau được.

## Kiểm tra

**Test tự động**

- Tắt app, ngủ sâu, đói hẳn, đang cọc, đủ 3 cọc: đồng hồ đứng yên.
- Sống thử nhiều giờ với ba con khác tính: số xu mỗi giờ khớp bảng trên, sai lệch trong khoảng 15%.
- Cho ăn, vuốt, chải 500 lần không ra xu nào.
- Tình cảm lên mức mới không ra xu nào.
- Không bao giờ âm xu, không mua được món đã có, mua không đủ xu thì không đổi gì.
- Mặc thử rồi đóng thẻ: taskbar và file không đổi.
- Bị xách giữa chừng thì xu vẫn còn cho lần sau.
- Tủ đầy mà có xu thì vào bếp được, tủ vẫn đúng 10 phần.
- Ghi rồi đọc lại giống hệt. File hỏng, file cũ không có `purse.txt` thì bắt đầu với 30 xu và vòng chuông.

**Vẽ ra ảnh bằng `--draw`:** 54 món trên 16 giống và 5 dáng, cả khi ngủ, chạy, bị xách; cọc xu; thẻ Tủ đồ sáng và tối; mọi món trang trí.

**Chạy thật trên taskbar:** một vòng tha về, nhặt, mua, mặc; tắt mở lại vẫn nhớ. Đo CPU khi mặc đủ 3 món, so với khi không mặc gì.

## Không làm

Bán lại, đổi tiền thật, quà hằng ngày, hộp may rủi, xu trong Công viên, mua đồ ăn hay lượt nấu bằng xu.
