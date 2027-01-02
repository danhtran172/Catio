# Catio thành app nuôi mèo

Trạng thái: bản 8. Đợt 1 đã có trong code, chưa commit. Thẻ Cài đặt, tuổi mèo, ảnh mỗi tháng và mặt thông tin đầy đủ của đợt 2 cũng đã có. Phần còn lại của đợt 2, đợt 3 và đợt 4 chưa làm.
Mockup bấm được: https://claude.ai/artifact/7anCoAB7qUQ87k6GRTFbQZ

## Mục tiêu

- Mỗi con mèo là một nhân dạng riêng: giống, màu, tính nết, tuổi, cân nặng, ảnh. Không đổi qua lại.
- Mèo có nhu cầu thật: đói, khát, xù lông. Nó tự tỏ ra. Riêng no, nước và lanh lẹ có ba cột ở mặt thông tin.
- Cân nặng như mèo thật: ăn bao nhiêu, vận động bao nhiêu.
- Mọi thứ của mèo chỉ chạy khi app chạy. Mọi chu kỳ nhanh gấp nhiều lần ngoài đời.
- Mọi thao tác bắt đầu từ **một** icon chân mèo trên taskbar.
- Bát đứng thẳng trên thanh. Tủ lạnh và bếp chỉ là thẻ, không hiện ra thanh. Phòng chơi là nơi riêng, xem [Phòng mới](2026-12-29-phong-moi-design.md).
- Tương tác với bạn thì mèo nhìn thẳng vào bạn. Làm việc với môi trường thì nó nhìn ngang.
- Mèo **không nói tiếng người**. Nó chỉ kêu, hoặc hiện một hình trên đầu.

Bỏ bê thì nhẹ nhàng: mèo dỗi, xin, xù lông, ốm đi, chăm lại là ổn. Không bệnh, không chết.

## Thời gian

**Mèo chỉ sống khi app chạy.** Tắt app hoặc máy ngủ thì đói, khát, lông, cân nặng, tuổi đều đứng yên. Đổi giờ máy không ảnh hưởng gì.

| Khái niệm | Cách tính |
|---|---|
| **Tuổi mèo** | Tuổi quy đổi, như mèo ngoài đời. Đón về lúc 1 tháng. 1 giờ app = 1 tháng tuổi. Sau 3 giờ, lúc 4 tháng, là mèo nhỡ, nặng khoảng một nửa mèo lớn. Sau 11 giờ, lúc 1 tuổi, là lớn hẳn. Sinh nhật thì theo lịch ngoài đời, tính từ ngày đón về. Từ 10 tuổi thẻ không ghi số nữa mà ghi *Trưởng thành*, ảnh mỗi tháng vẫn chụp |
| **Ngày nuôi** | Số ngày có mở app kể từ hôm đón, kèm tổng số giờ app chạy |

Ví dụ: đón ngày 10/12, tới 29/12 mở app 17 ngày, tổng 124 giờ. Thẻ ghi *Tuổi mèo 2 tuổi 1 tháng* và *Bạn đã nuôi 17 ngày*.

Mèo con nhỏ người, đầu to, chân ngắn, lớn dần tới 1 tuổi. Mèo không già yếu và không chết.

Mèo đang nuôi sẵn tính là 1 tuổi. App cũ không lưu ngày đón, nên ngày nuôi bắt đầu từ hôm cập nhật.

## Chân mèo và menu

Icon chân mèo 32 × 32 nằm **trong** thanh, sát góc trái. Bình thường mờ, rê tới mới rõ. Bấm chuột trái thì một thẻ ngang bật lên, cả khi mèo đang ngồi che móng. Bấm biểu tượng cạnh đồng hồ cũng ra thẻ này. Bấm chuột phải vào mèo thì ra thẳng mặt thông tin, bấm lần nữa thì đóng.

**Đầu thẻ:** hình mèo, tên (chỉ để xem), nút thông tin, Cài đặt, Thoát. Chưa đặt tên thì hiện tên giống.

**Thân thẻ:** 11 ô, chia 4 khung có tên và màu nền nhạt theo nhóm.

| Nhóm | Ô | Bấm vào thì |
|---|---|---|
| Cho ăn (vàng) | Tủ lạnh | Mở thẻ Tủ lạnh ngay tại chỗ |
| | Nấu ăn | Mở thẻ Nấu ăn ngay tại chỗ. Chọn món để chơi trò nhỏ. Bát nước nằm trong Tủ lạnh, không giới hạn, bấm thì dính vào con trỏ |
| Chăm và chơi (xanh lá) | Lược | Lược dính vào con trỏ, rê lên mèo để chải |
| | Đồ chơi | Hộp đồ chơi, 6 món. Không còn nút quăng nhanh |
| | Khách | Mời một vị khách tới |
| Hành động (xanh dương) | Về ổ | Mèo về nệm |
| | Ngủ | Về nệm ngủ, đủ giấc thì tự dậy |
| | Ngủ sâu | Về nệm ngủ, không tự thức |
| | Biểu cảm | Thẻ biểu cảm |
| Góc của mèo (tím) | Tủ đồ | Mở thẻ Trang phục |
| | Mở phòng | Phòng mọc lên, mèo vào chơi. Bấm lần nữa để cất |

- **Ngủ sâu** là để bạn tập trung làm việc, tooltip của ô ghi rõ như vậy. Đói, khát, lông, tâm trạng và tình cảm đều đứng yên, mèo không kêu. Chỉ dậy khi bạn bấm, vuốt, xách nó hoặc bấm Dậy.
- **Mặt thông tin:** xem phần Thẻ mèo. Đặt và sửa tên ở đây. Bốn hành động cũng nằm ở đây, trong một hàng mỏng dưới cùng.
- **Cài đặt là một thẻ riêng**, không dính tới phòng: cỡ, góc ngồi, tính nết, ngôn ngữ và 6 công tắc. Đổi gì thấy ngay, thẻ vẫn mở.
- **Tooltip:** để chuột yên nửa giây trên bất cứ thứ gì trong thẻ hoặc trên thanh thì có nhãn nhỏ cùng kiểu với thẻ, gồm tên và một dòng cho biết điều hình không nói. Lướt sang thứ khác thì đổi ngay, bấm thì ẩn, không bao giờ chặn chuột.
- **Bật app bằng tay** thì thẻ của mèo mở ra. Phòng cũ chỉ còn mở đúng một lần, lúc mới cài, để chọn mèo, cho tới khi có Đón mèo.
- Tô đồ ăn và bát nước đặt ra **30 giây là tự mất**, mèo có dùng hay không, và phần đó coi như đã dùng. Đồ ăn còn trên tay thì về lại tủ.
- Đợt 2 thêm Tủ đồ và số xu (xem [Catcoin](2026-12-29-catcoin-design.md)), Album mở từ mặt thông tin. Đợt 4 thêm Công viên.
- Mèo đã xin mà chưa được thì có chấm đỏ trên icon, và trên đúng ô đó.
- Nếu góc trái đã có nút Widgets hoặc icon canh trái, chân mèo đứng ngay sau chúng. Không đủ chỗ thì đứng cạnh khay hệ thống.
- Ẩn khi có app toàn màn hình.

## Cho ăn

1. Mèo đói, tới gần chân mèo, nhìn thẳng bạn, kêu "Meo~" kèm hình tô đồ ăn.
2. Bấm chân mèo, **Tủ lạnh**. Thẻ Tủ lạnh mở ra tại chỗ.
3. Chọn món. Tô tự hiện và dính vào con trỏ.
4. Bấm chỗ nào trên thanh cũng được để đặt tô. Để quá 12 giây thì tô tự đặt xuống.
5. Mèo chạy tới ăn, nhìn bạn, liếm lông, đi ngủ. Tô tự cất. Ăn no thì hiện hình tô có dấu tích xanh, uống đủ thì bình nước có dấu tích xanh, còn đói thì là trái tim. Đang no hay không khát mà vẫn được mời thì hình tô hoặc bình nước bị gạch chéo.
6. Hết đồ thì bấm **Nấu ăn**, chọn món, chơi QTE. Nấu xong cất vào tủ.

Tủ lạnh chứa tối đa **10 phần**, khoảng một ngày làm việc. Đầy thì bếp không nấu thêm. Lần đầu có sẵn 3 phần hạt khô. Đồ không hỏng.

**Thẻ Tủ lạnh và Nấu ăn.** Mỗi món chỉ có hình, tên và một dòng chữ nhỏ: `3 phần` trong tủ, `3 lượt` hay `chờ 4 giờ` ở bếp. Không có số nào đè lên hình. Rê tới món nào thì **bảng bên phải thẻ** (`aside.rs`) hiện No, Nước, Lanh lẹ của món đó, dưới cùng là số lượt và bao lâu nữa có thêm một lượt, nếu có. Hết chỗ bên phải thì bảng qua bên trái. Trong thẻ không còn dòng chú thích nào ở dưới. Bát nước nằm trong **Tủ lạnh**, dưới các món.

**Bếp: sáu món, sáu trò nhỏ kiểu QTE**, mỗi lượt khoảng 10 giây. Cả sáu chỉ có một nút: **bấm nút dưới khung chơi, hoặc phím cách, đúng lúc**. Trên nút ghi luôn việc nó làm: Đổ, Lấy, Cắt, Giữ để kéo (tới vùng xanh thì thành Thả!), Giật, Hứng. Bấm vào khung chơi cũng được. Xong ván thì nút thành Nấu tiếp. Khó là ở chỗ canh giờ. Lần đầu nấu món nào thì món đó dễ; nấu được trọn một ván thì lần sau khó hơn hẳn một bậc (nhanh hơn, vùng xanh hẹp hơn), bước nhảy lớn nhất là ngay lần thứ hai, tối đa 5 bậc, mỗi món nhớ riêng. Trong một ván cũng vậy: phần đầu dễ lấy, xong mỗi phần thì vùng xanh hẹp đi khoảng một phần năm và nhanh hơn 12%, nên được 2 phần khó hơn được 1 phần nhiều. Hụt trắng tay thì dễ lại một bậc. Vào trò có 1,7 giây đọc cách chơi, bấm để bắt đầu sớm.

| Món | Trò | Cụ thể | Đủ bao nhiêu thì được 1, 2, 3 phần | Năng lượng |
|---|---|---|---|---|
| Hạt khô | Đổ hạt | Bao hạt chạy qua lại, bấm khi bao vào vùng xanh để đổ xuống tô. Trúng xong tô dời chỗ | 2, 5, 8 | 1.00 |
| Hạt trộn cá | Băng chuyền | Hạt, cá, dưa leo chạy qua. Hạt và cá tới vạch xanh thì bấm, dưa leo thì để nó đi | 4, 7, 11 | 1.10 |
| Pate gà | Khui hộp | Dao chạy quanh hộp, bấm khi dao vào vùng xanh | 3, 8 | 1.15 |
| Pate cá ngừ | Kéo nắp | Giữ nút để kéo, thả ra khi kim vào vùng xanh. Kéo lố thì tuột tay | 3, 7 | 1.25 |
| Cá nục | Câu cá | Hiện `!` thì giật ngay, có 0,5 giây. Hiện `?` là cá chỉ ngó, đừng giật | 5 | 1.35 |
| Cá hồi | Hứng lưới | Cá phóng khỏi mặt nước, bấm khi nó vào lưới. Có cú nhảy thấp, lọt dưới lưới, đừng bấm. Trúng xong lưới dời chỗ | 5 | 1.50 |

- Trúng vùng xanh tính 1, trúng ngay giữa tính 2, trừ câu cá thì lần nào cũng tính 1. Trừ câu cá, mỗi lần trúng thì nhanh thêm 3 đến 5%.
- Bấm sai lúc thì mất 1 giây, không mất gì khác. Để lỡ thì chỉ phải chờ lần sau. Bấm bừa liên tục gần như không được gì.
- Cả sáu trò cùng một bố cục: thời gian ở trên, trò ở giữa, rồi tới nút bấm và thanh phần thưởng. Màu xanh lá luôn có nghĩa là lúc này, và vẽ rộng đúng bằng vùng được tính.
- Chỉ dùng phím cách, vì bộ gõ tiếng Việt hay chen vào phím chữ.
- Xong thì mèo của bạn hiện ra: được thì mừng, hụt thì buồn.
- Phần nào cũng làm no như nhau, phần nhiều năng lượng thì dễ mập hơn.
- Chơi hụt thì không được gì, kể cả hạt khô.
- Mỗi món có **lượt nấu riêng**. Bắt đầu chơi là mất một lượt, thắng hay thua cũng vậy, rồi hồi lại từng lượt khi app chạy. Món càng xịn càng ít lượt và hồi càng lâu. Tổng tối đa là 12, con số này không hiện ra. Thẻ bếp ghi số lượt còn lại ở từng món, hết thì ghi số phút chờ.

| Món | Lượt tối đa | Hồi một lượt |
|---|---|---|
| Hạt khô | 3 | 15 phút |
| Hạt trộn cá | 3 | 30 phút |
| Pate gà | 2 | 1 giờ |
| Pate cá ngừ | 2 | 2 giờ |
| Cá nục | 1 | 3 giờ |
| Cá hồi | 1 | 4 giờ |

- Món càng xịn thì càng được nhiều điểm tình cảm, và càng nhiều năng lượng.

## Cân nặng

Cân nặng tính bằng kg, là hiệu của **năng lượng ăn vào** và **năng lượng tiêu ra**.

**Ăn vào:** mỗi món một mức. Ăn lúc đói thì phần lớn dùng để sống, ăn lúc no thì thành mỡ.

**Tiêu ra:**
- Sống: lúc nào cũng tốn một ít. Đói hẳn thì tốn thẳng vào mỡ.
- Vận động: chạy và nhảy tốn nhiều nhất, đi bộ ít, ngủ gần như không.
- Tuổi: mèo con đang lớn tốn nhiều hơn.
- Giống và tính nết: giống to thì cân nặng chuẩn cao hơn. Con ham chơi tự chạy nhiều, con lười thì dễ mập.

| Dáng (mèo ta) | Cân nặng | Thấy gì |
|---|---|---|
| Ốm nhom | 2,9 kg | Thân lép, má hóp, xin ăn nhiều |
| Gầy | 3,6 kg | |
| Vừa | 4,3 kg | |
| Mũm mĩm | 5,4 kg | Bụng tròn, má đầy |
| Mập ú | 7 kg | Bụng xệ gần chạm đất, cằm có ngấn, chân ngắn lại, chạy chậm |

- Nhịp: ăn dư khoảng 3 phần là lên một dáng. Rượt đồ chơi khoảng 20 phút là xuống một dáng, nhưng mèo ăn đủ thì chơi bao nhiêu cũng chỉ về dáng vừa, không gầy. Bỏ đói khoảng 1 giờ là xuống một dáng.
- Mập càng nhiều càng chạy chậm và mau mệt, nên càng khó ốm lại.
- Ăn dư 3 phần liền thì nó ngán 10 phút (hình tô bị gạch chéo), phần đó quay lại tủ.
- **Vẽ lại mèo mập:** thêm khối bụng, cằm hai ngấn, má và chân riêng, thay cho cách phóng to cả thân. Đã vẽ thử bằng đúng máy vẽ của app, hình trong mockup là kết quả đó.

## Nhu cầu

| Nhu cầu | Nhịp | Mèo tỏ ra |
|---|---|---|
| Đói | Đói hẳn sau 100 phút, ngủ thì chậm một nửa. Xin từ khoảng 1 giờ | Nhìn bạn, "Meo~" + hình tô đồ ăn |
| Khát | Khô hẳn sau 2 giờ, một bát nước cho 70 trên 100 | Nhìn bạn, "Meo~" + hình bình nước |
| Lông | Xù hẳn sau 4 giờ, giống lông dài nhanh gấp 1.6 | Lông dựng dần, chải thì mượt lại |

- **Trạng thái ẩn:** đói, khát, buồn ngủ, muốn chơi, muốn gần bạn, lông xù. Mèo cân các thứ này với nhau rồi làm việc cần nhất. No thì không ăn, đang đói thì không ham chơi. Chỉ đói và khát là xem được, ở mặt thông tin, cạnh cột lanh lẹ (xem [Catcoin](2026-12-29-catcoin-design.md)).
- **Đói và khát nhanh hay chậm** tùy giống và tuổi: Sphynx, Maine Coon, Bengal và mèo con mau đói, Ba Tư và Anh lông ngắn lâu đói, mèo già ăn ít mà uống nhiều. Độ no và nước của mỗi món thì cố định cho mọi con, ghi ở cuối thẻ khi rê tới món đó.
- Mỗi lần chỉ xin một thứ, cách nhau ít nhất 8 phút. Xin 3 lần không được thì đi ngủ, 20 phút sau mới xin lại.
- Mọi con số ở phần này, phần Thời gian, Cân nặng và Tình cảm nằm chung một chỗ trong code để dễ chỉnh.

**Có đi ẻ, không có dọn phân** (đổi ngày 2026-12-30). Vài phút sau bữa ăn, mèo chạy ra ngoài màn hình bên trái 20 đến 30 giây rồi quay lại. Trong lúc đó góc màn hình có bong bóng nhỏ hình cục phân, mèo về thì tự mất. Mèo cũng chạy ra đó để tha xu về.

## Mèo ra hiệu

Mèo không bao giờ hiện chữ có nghĩa. Bong bóng chỉ có **tiếng kêu**, **một hình**, hoặc cả hai.

| Khi | Tiếng | Hình |
|---|---|---|
| Đói, khát | Meo~ | Tô đồ ăn, bình nước |
| Thấy bạn cầm đồ ăn | Meo! | Đúng món đó |
| Được vuốt, ăn ngon | Rừ rừ | Trái tim |
| Vui, được chải | Meo! hoặc không kêu | Ngôi sao |
| No quá | | Tô bị gạch chéo |
| Sợ, giận | Khè | Dấu nổi giận |
| Giật mình | | Dấu chấm than |
| Ngủ | Zzz | |

- App không phát âm thanh nào. Tiếng kêu chỉ là chữ trong bong bóng.
- Mọi bong bóng chữ của app cũ (`words.rs`, `cat::bubble`) đổi sang cách này. Chữ chỉ còn trong menu và các thẻ, là lời của app.

## Xách mèo

Thay dáng treo dọc hiện nay (`Act::Dangle`):

- Bấm giữ chỗ nào trên mèo cũng vậy, tay luôn nắm **da gáy**. Con trỏ nằm đúng chỗ da được kéo lên.
- Thân mèo **nằm ngang**, bốn chân và đuôi buông xuống, đung đưa quanh gáy theo tay.
- Thả ra thì rơi, tiếp đất bằng bốn chân. Ném mạnh vẫn lộn vòng như cũ.

## Tình cảm

Một điểm từ **0 đến 100**, thay cho lòng tin ẩn trong app cũ. Chỉ xem được trên **thẻ mèo**. Lúc cộng hay trừ thì không hiện gì trên màn hình.

**Càng cao càng khó.** Điểm thật được cộng = điểm gốc × (1 − điểm hiện tại ÷ 100)², ít nhất bằng 1% điểm gốc để 100 vẫn tới được.

| Chăm | Điểm gốc | | Làm nó buồn | Trừ |
|---|---|---|---|---|
| Cho ăn lúc đói | 2,5 đến 4,5, món xịn thì nhiều hơn | | Bỏ đói hẳn | 1 mỗi giờ |
| Chơi một lượt | 2,5 | | | |
| Chải lúc lông xù | 2 | | | |
| Thay nước lúc khát | 1,5 | | | |
| Vuốt | 1 | | | |

- Mỗi kiểu chăm chỉ tính một lần trong 20 phút, nên bấm liên tục không lên điểm. Cho ăn lúc no cũng không được điểm.
- Chỉ **bỏ bê** mới bị trừ. Ghẹo, dọa, mắng không trừ điểm nào, xem phần Ghẹo mèo.
- Phần trừ không giảm theo điểm, nên giữ ở mức cao cũng khó. Tắt app thì điểm đứng yên.
- Mèo mới đón bắt đầu ở 20. Mèo đang nuôi được đổi từ lòng tin cũ: −1 thành 0, 0 thành 20, 1 thành 100.
- Ước tính khi chăm đều, khoảng 6 điểm gốc mỗi giờ app: lên 40 sau 7 giờ, 60 sau 21 giờ, 80 sau 62 giờ, 90 sau 146 giờ, 100 sau khoảng 310 giờ.

| Điểm | Mức | Mèo làm gì |
|---|---|---|
| 0–19 | Dè chừng | Giữ khoảng cách, né tay |
| 20–39 | Quen mặt | Cho vuốt một lát |
| 40–59 | Tin bạn | Tự lại gần, nằm ngửa |
| 60–79 | Quấn bạn | Đi theo con trỏ, đón khi mở app |
| 80–94 | Mê bạn | Ngủ cạnh con trỏ, rừ rừ khi thấy bạn |
| 95–100 | Ruột thịt | Chớp mắt chậm với bạn, có một tấm ảnh riêng trong album |

## Ghẹo mèo

**Cọc** là tâm trạng nhất thời, **tình cảm** là chuyện lâu dài. Ghẹo chỉ làm nó cọc, không bao giờ trừ điểm tình cảm.

**Cách ghẹo:** chọc liên tục, vuốt ngược lông, xách gáy lắc qua lại, giật đồ chơi lúc nó sắp chụp, thả dưa leo sau lưng.

| Nấc | Mèo làm gì |
|---|---|
| 1. Khó chịu | Liếc ngang, đuôi quất, tai cụp |
| 2. Bực | Grừ kèm dấu nổi giận, tát con trỏ |
| 3. Cọc | Xù lông, Khè, rượt cắn con trỏ |
| 4. Dỗi | Quay mông lại, không nhìn bạn |

- **Tâm trạng là một thang ẩn:** điên tiết, cọc, khó chịu, bình thường, vui. Tụt thì nhanh, đang vui mà bị ghẹo thì tụt càng sâu. Lên thì từng nấc, mỗi nấc ít nhất 12 giây, và 45 giây đầu sau khi bị chọc thì dỗ gì cũng chưa ăn thua.
- Đang cọc thì vuốt, chải, chơi không được cộng điểm, để không ai vừa ghẹo vừa cày điểm. Cho ăn lúc đói vẫn được cộng.
- Tình cảm từ 60 trở lên thì cọc kiểu hài: cắn yêu rồi liếm lại. Dưới 40 thì khè thật rồi bỏ chạy.
- Rượt và cắn con trỏ chỉ là diễn: không giành chuột, không cản bấm. Tắt "Rình con trỏ chuột" thì nó chỉ khè tại chỗ.
- Nằm trong `temper.rs`.

## Biết chán và có thói quen

Tất cả đều ẩn, chỉ thấy qua hành vi. Luật nằm trong `whims.rs`, phần mèo làm gì nằm trong `life/whim.rs`.

| Chuyện | Mèo làm gì | Hết sau |
|---|---|---|
| Chơi mãi một món | Hăng, rồi đi bộ theo và nằm ngó, rồi quay lưng. Khoảng 4 lượt ném liền là chán | Độ mới hồi một nửa sau 14 phút, nhanh gấp 2,5 nếu đang chơi món khác |
| Ngày nào cũng món đó | Mỗi lượt bớt hứng dần | Một nửa sau 2 giờ |
| Chơi quá nhiều, món nào cũng vậy | Chán chơi nói chung | Một nửa sau 8 phút |
| Chán món này mà thèm món khác | Nhìn bạn, bong bóng hiện hình món nó muốn | |
| Đèn laser không bao giờ bắt được | Sau 14 cú vồ hụt thì hơi cọc. Cho vồ trúng món thật là hả dạ | |
| Ăn hoài một món | Chê khi còn no, đói thật thì vẫn ăn | Một nửa sau 90 phút, đổi món thì nhanh hơn |
| Dưa leo | Sau 3 đến 4 lần không giật mình nữa | Một nửa sau 40 phút |
| Khách quen | Ít rình, ít sợ, dễ làm thân hơn | Một nửa sau 15 phút |
| Giờ ăn | Vài bữa cùng giờ là nhớ, tới giờ ra chỗ hay đặt bát ngồi chờ | Quên dần khi giờ đó không còn được ăn |
| Bị lắc, bị ném | Né con trỏ lao tới nhanh, đưa tay chậm thì cho lại gần | Một nửa sau 12 phút, vuốt và cho ăn thì nhanh hơn |
| Rủ chơi mà bị lơ | Lần sau đợi lâu hơn. Tìm bạn mà bị lơ thì đi xô đồ | |

- Mỗi con thích sẵn vài món theo tính cách. Chơi vui thì thích thêm, bị giật đồ thì bớt thích.
- Sáng 5–8 giờ và tối 17–21 giờ mèo hăng hơn, trưa lừ đừ.
- Chơi món đã chán không được điểm tình cảm.
- Mèo ăn đủ mà chạy nhiều chỉ thon lại, không trơ xương. Chỉ bỏ đói mới vậy.

## Nhìn thẳng và nhìn ngang

| Nhìn thẳng vào bạn | Nhìn ngang |
|---|---|
| Xin ăn, xin nước | Đi, chạy, rượt đồ chơi |
| Được vuốt, được chải, được khen | Ăn, uống |
| Con trỏ lại gần | Rình, ngửi, gặp mèo khác |
| Hướng dẫn, thẻ mèo, chụp ảnh ngồi | Ngủ, liếm lông |

Máy vẽ đã xoay được mèo ra trước (`Look.face = 0`), nên chỉ cần chọn đúng lúc và cho nó xoay mượt.

## Đón mèo

**Mới cài:** thẻ chọn mèo nằm giữa màn hình, và chưa chọn thì chưa có mèo. Thu gọn thì thẻ nằm vào nút chân mèo, bấm nút là chọn tiếp. Bấm X thì tắt Catio, lần mở sau hỏi lại. Cả hai đều không tính là đã chọn. Đổi mèo về sau cũng ở giữa màn hình.

Chọn giống, chọn màu, đặt tên. Thẻ nói rõ giống, màu và tính nết theo bé suốt đời.

**Hướng dẫn bằng mũi tên (đã làm).** Mũi tên nhún nhảy chỉ thẳng vào chỗ cần bấm, kèm một câu ngắn. Bấm xong thì nó nhảy sang chỗ kế:
1. Cho ăn: icon chân mèo → Tủ lạnh → một món. Tô đã dính vào chuột thì không cần chỉ nữa.
2. Nấu ăn, khi mèo đủ 6 tháng: icon chân mèo → Nấu ăn → một món.
3. Xem nhanh 3 chỗ trên thẻ: chơi và chăm, tủ đồ và phòng, xu.

Có nút Bỏ qua. Mèo con bị bỏ qua thì tới lúc đủ lớn vẫn được chỉ nấu ăn. Làm việc khác thì mũi tên đứng chờ, mở app ba lần mà chưa xong thì thôi. Trong Cài đặt có *Xem lại hướng dẫn*.

**Đã bỏ ngày 30/12/2026:** đổi giống và màu lông thoải mái, vẫn là con đó, không mất tiến trình. Ý cũ dưới đây không làm nữa.

~~**Không đổi mèo dễ dàng:** bỏ hết chỗ đổi giống và màu. Trong Cài đặt có *Đón mèo khác*, phải gõ tên con đang nuôi để đồng ý. Con cũ về quê: tuổi, cân nặng, tình cảm và ảnh đứng yên, đón lại được. Mỗi con một thư mục lưu riêng. Tủ lạnh là của chủ nên dùng chung.~~

## Trang phục

Tủ đồ có 54 món, chia 3 chỗ mặc, mỗi chỗ 18 món. Mỗi chỗ mặc một món, ba chỗ phối với nhau thoải mái.

| Chỗ | Món |
|---|---|
| Đầu | Nón len, Mũ rơm, Nơ, Vương miện, Mũ phù thủy, Mũ Noel, Nón sinh nhật, Mũ đầu bếp, Mũ cao bồi, Mũ lưỡi trai, Mũ nồi, Mũ ảo thuật, Mũ Viking, Mũ ếch, Mũ cướp biển, Vòng hoa, Tai nghe, Nón lá |
| Cổ | Vòng chuông, Khăn quàng, Nơ cổ, Huy chương, Ngọc trai, Vòng hoa lei, Khăn tam giác, Cà vạt, Cổ bèo, Yếm cá, Dây chuyền tim, Thẻ tên cá, Vòng gai, Máy ảnh, Trăng sao, Lá mùa thu, Khăn lông vũ, Túi bùa |
| Áo | Áo len, Áo sọc, Áo choàng, Áo hoodie, Áo mưa, Áo khoác jean, Áo ca rô, Áo Hawaii, Áo phao, Áo yukata, Áo gấm Tết, Váy ba lê, Áo ong, Cánh thiên thần, Áo khủng long, Ba lô mèo, Áo phi hành gia, Mai rùa |

- **Màu riêng cho từng món:** 9 màu có sẵn, thêm một ô chọn màu tự do. Mỗi món nhớ màu của nó. Viền và chuông giữ màu cố định cho dễ phối.
- Thẻ Trang phục có mèo nhìn thẳng bạn ở bên trái, bấm món nào là mặc ngay, trên taskbar cũng đổi theo.
- Đồ dựng ngay trên thân mèo, nên vừa mọi giống, mọi tuổi, từ ốm nhom tới mập ú, cả khi ngủ, chạy hay bị xách.
- Mua bằng catcoin, vòng chuông được tặng sẵn, đổi màu miễn phí. Xem [Catcoin](2026-12-29-catcoin-design.md). Mặc đồ không ảnh hưởng tình cảm hay cân nặng.
- Lưu theo từng con. Thấy trên taskbar, thẻ mèo, ảnh album chụp hôm đó, và người khác thấy ở công viên.

## Thẻ mèo và album

**Thẻ mèo:** bản thân tấm thẻ là một con mèo, trên mép có hai tai đúng màu lông và kiểu tai của giống. Từ trên xuống:
- Tên, rồi một dòng giống, màu lông, tính nết.
- Mèo ngồi giữa, nhìn thẳng bạn. Bên trái là **cân nặng** kèm dáng và đang lên hay xuống, và **tuổi mèo**, chữ to, không có đường kẻ. Bên phải là ba cột no, nước, lanh lẹ.
- Bong bóng mèo nói đang cần gì. Có xin thì bong bóng ửng đỏ.
- **Điểm tình cảm** là một bàn chân, mỗi đệm thịt 20 điểm, hồng dần từ ngón trái tới đệm lớn. Bên cạnh là tên mức, điểm và **số ngày nuôi trên app**.
- Ảnh không nằm ở đây. Icon ảnh cạnh nút *i* mở thẻ **Ảnh của mèo**: 6 tấm một trang treo trên hai sợi len, tấm mới nhất trước, có nút lật trang và nút quay lại.

**Album:** mỗi **tháng tuổi mèo** app tự chụp một tấm, đúng dáng, đúng cân nặng, đúng việc nó làm hôm đó.
- Chia theo tuổi: Dưới 1 tuổi, 1 tuổi, 2 tuổi, … mỗi năm 12 tấm.
- Mỗi tấm ghi tuổi và cân nặng. Bấm vào thì xem lớn, có một dòng kể hôm đó nó làm gì, bấm Trước và Sau để xem nó lớn lên.
- Không lưu file ảnh, chỉ lưu dáng, tuổi, cân nặng, tư thế, trang phục và món đồ chơi, rồi vẽ lại khi xem. Mỗi tấm chưa tới 100 byte.

## Công viên

Không có khung, không có cảnh. Mèo của người khác **bước thẳng lên taskbar của bạn**, đầu có tên, cùng mèo của bạn ngửi mũi, rượt, vờn, khè, ngủ chung. Một thanh nhỏ phía trên chân mèo có: tên công viên, số mèo, Đổi chỗ, Ném cuộn len, Về nhà.

- Công viên chung tối đa 8 con, hoặc công viên riêng bằng mã mời.
- Vắng người thì có mèo hàng xóm do máy điều khiển, ghi rõ.
- Không có chat. Người lạ chỉ thấy tên mèo, giống, tuổi, dáng, trang phục và nó đang làm gì. Không gửi tên bạn, tên máy hay thứ gì trên màn hình. Tên mèo có lọc từ bậy, có nút ẩn một con.
- Chỉ nối mạng khi đang ở công viên. Mất mạng thì khách ra về.

Cần một máy chủ nhỏ luôn bật. Phần này có **bản thiết kế riêng** trước khi viết code.

## Phòng chơi

Giữ lại và làm mới: nhỏ hơn, có tủ đồ, đổi được kiểu và màu. Bản thiết kế riêng: [Phòng mới](2026-12-29-phong-moi-design.md). Trò làm vỡ đồ trong phòng thì bỏ. Trò xô cốc và chậu cây trên taskbar vẫn còn.

## Trong code

| File | Việc |
|---|---|
| `clock.rs` mới | Thời gian app chạy, tuổi mèo, ngày nuôi |
| `mind.rs` | Thêm tên, ngày đón, số giờ, `hungry`, `shaggy`, `weight`. File cũ vẫn đọc được. Mỗi con một thư mục |
| `whims.rs`, `life/whim.rs` mới | Độ chán đồ chơi và món ăn, giờ ăn, chỗ quen, trí nhớ về tay bạn. Lưu trong `mind.txt` |
| `bond.rs` mới | Điểm tình cảm, thay `trust` trong `mind.rs` |
| `body.rs` mới | Năng lượng vào ra, cân nặng, dáng |
| `cat.rs` | Bụng, cằm, má theo cân nặng; dáng theo tuổi |
| `pantry.rs` mới | Món ăn, tủ lạnh, nước |
| `paw.rs` mới | Icon chân mèo trong thanh |
| `card.rs`, `glyphs.rs` mới | Thẻ của mèo, mặt thông tin, thẻ tủ lạnh và bếp; các icon |
| `kitchen.rs` mới | Tô, bát nước và món đang cầm trên tay |
| `qte.rs`, `arcade.rs` mới | Luật ba trò ở bếp; hình của chúng |
| `temper.rs` | Bốn nấc cọc, tự nguội, dỗ thì nguôi; không đụng tới `bond.rs` |
| `life/care.rs` mới | Xin, ăn, uống, tha xu, nhìn bạn |
| `adopt.rs`, `guide.rs` mới | Đón mèo; mũi tên hướng dẫn |
| `pet.rs`, `diary.rs` mới | Mặt thông tin; tuổi, giờ ở với bạn, hôm nay ăn và chạy, ảnh mỗi tháng |
| `tip.rs` mới | Tooltip |
| `album.rs` mới | Xem lại mọi ảnh |
| `dress.rs` mới | 54 món đồ dựng trên thân mèo, màu từng món, thẻ Trang phục |
| `solid.rs`, `solid/wide.rs` | Đồ mặc là khối riêng, không hòa màu với lông |
| `pose.rs`, `life.rs` | Dáng xách gáy nằm ngang, đung đưa quanh gáy |
| `prefs.rs` mới | Thẻ Cài đặt, tách ra từ `room.rs` |
| `room.rs`, `diorama.rs`, `props.rs`, `decor.rs` mới, `res/room` | Phòng mới, xem bản thiết kế riêng |
| `menu.rs` | Đã xóa, `card.rs` thay cho nó |
| `app.rs`, `config.rs`, `main.rs`, `words.rs`, `README.md` | Nối dây, chữ mới Anh và Việt |

Không thêm thư viện nào.

## Thứ tự làm

**Đợt 1. Nuôi được trên taskbar.** Chân mèo, menu, tủ lạnh, bếp, tô đặt đâu cũng được, QTE đủ 6 món, đói, khát, lông, điểm tình cảm, cân nặng theo ăn và vận động, mèo mập vẽ lại, nhìn thẳng khi tương tác với bạn, ra hiệu bằng tiếng kêu và hình, xách gáy kiểu mới, ghẹo cho cọc. Phòng chơi cũ tạm còn.
Xong khi: đi trọn một vòng đói, nấu, cho ăn; ăn dư 3 phần thì thấy mập ngay trong buổi, rượt len thì ốm lại; tắt app thì mọi thứ đứng yên, mở lại vẫn nhớ.

**Đợt 2. Mỗi con một nhân dạng.** Đón mèo, đặt tên, hướng dẫn bằng mũi tên, trang phục, mèo con lớn dần, album, khóa đổi giống. Đã xong trước: tuổi mèo, thẻ mèo, thẻ Cài đặt.
Xong khi: cài mới thì được đón mèo và có mũi tên chỉ tới lúc cho ăn xong; mặc đủ các món, đổi màu, mở lại vẫn nhớ; người đang dùng giữ nguyên mèo cũ; mỗi tháng tuổi có một ảnh.

**Đợt 3. Phòng mới.** Thay phòng chơi cũ, xem bản thiết kế riêng.

**Đợt 4. Công viên.** Thiết kế riêng trước, rồi mới làm.

## Kiểm tra

- Test tự động: tắt app không làm gì thay đổi, đổi giờ máy không ảnh hưởng, tuổi mèo và ngày nuôi, cân nặng theo từng món và từng kiểu vận động, giới hạn 10 phần, điểm tình cảm luôn trong 0–100 và càng cao cộng càng ít, ghẹo kiểu gì cũng không trừ điểm và cọc luôn tự nguội, luật từng QTE, khoảng cách giữa hai lần xin, đọc file cũ, tên có dấu, hai con mèo không lẫn dữ liệu, mỗi món nhớ màu riêng, không bong bóng nào của mèo có chữ ngoài danh sách tiếng kêu, ảnh chụp đúng tháng.
- Vẽ ra ảnh bằng `--draw`: cả 16 giống ở 5 dáng và 4 mức tuổi, mèo nhìn thẳng, 54 món đồ trên mọi giống và dáng, dáng xách gáy, tủ lạnh, bếp, menu, các thẻ, album.
- Chạy thật trên taskbar Windows: icon canh giữa, canh trái, có Widgets, và với Smooth.
- Bản 8: 237 test đạt, 3 bị bỏ qua. Trong đó có bài thử cả vòng nuôi trên taskbar thật (`a_day_with_the_cat`) và bài sống thử 6 giờ với ba con mèo khác tính (`hours_with_different_cats`), phải gọi riêng.

## Đề xuất thêm, chưa xếp đợt

Dạy trò bằng đồ ăn, quà mèo tha về để sưu tập, cắt móng, tắm.
