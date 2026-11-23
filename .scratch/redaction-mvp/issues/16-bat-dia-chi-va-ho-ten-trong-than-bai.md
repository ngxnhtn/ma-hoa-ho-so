# 16: Bắt Địa chỉ và họ tên OCR lệch trong thân bài

**What to build:** Nâng độ phủ của Đề xuất và Lan truyền với Người và Địa chỉ lên mục tiêu ticket 05 để lại (≥ 95%), không làm tụt độ chính xác. Chỗ còn sót sau ticket 05 (xem mục Số đo của ticket 05):

- Người: họ tên hai, ba chữ trong thân bài bị OCR đọc lệch quá ngưỡng chịu lỗi; dạng hai chữ cuối của họ tên ("Văn Hùng"); người chỉ được nêu tên sau chữ ký hoặc chức danh.
- Địa chỉ: địa chỉ trong thân bài ngắt nhiều dòng, hoặc không có chữ chỉ cấp ("tại quán X, số 5 …"). Đây là việc của luật nhận diện; Lan truyền không giúp vì địa chỉ hiếm khi lặp nguyên văn.

Trước khi chỉnh: người dùng đánh dấu lại dữ liệu chuẩn của 20260605151250 (đã bỏ "Tự đề xuất khi mở", nên không còn Lan truyền), rồi đo lại để có mốc.

**Blocked by:** 05

**Status:** in-progress

- [x] `hoso eval pdfs` đạt độ phủ ≥ 95% với Người ~~và với Địa chỉ~~ trên 6 file mẫu (300dpi): 96,8% (Địa chỉ bỏ theo người dùng)
- [x] Độ chính xác của Người ~~và Địa chỉ~~ không thấp hơn mốc đo lại ở đầu ticket: 97,0% (mốc 96,8%)
- [x] Mỗi luật mới có test bằng văn bản giả; chỗ còn sót được ghi lý do trong mục Số đo
- [x] Khu vực chỉ là địa danh trong tên Tòa án, Viện kiểm sát, Thi hành án; không Lan truyền (thêm theo người dùng)
- [ ] Người dùng soát 17 đề xuất thừa của Người (danh sách dưới đây), thêm tên thật vào Dữ liệu chuẩn rồi đo lại

## Số đo

`hoso eval pdfs` (Đề xuất rồi Lan truyền, như khi mở trong app), 2026-11-23, Dữ liệu chuẩn Khu vực đã lọc theo định nghĩa mới:

```
Loại         Chuẩn  Đã che  Độ phủ Đúng Loại  Đề xuất  Đúng  Chính xác
Người          565     547   96.8%       539      559   542      97.0%
Khu vực         68      67   98.5%        66       70    69      98.6%
Địa chỉ         63      48   76.2%        48       59    54      91.5%
Tổng           782     727   93.0%       673      766   734      95.8%
```

Trước ticket này: Người 91,2% / 96,8%. Khu vực đo trên Dữ liệu chuẩn đã lọc, với luật cũ: 88,2% / 74,2%. Địa chỉ không chỉnh; tụt một chút (77,8% / 93,2% trước đây) vì Khu vực đứng riêng trong thân bài trước kia tình cờ phủ một Lần nhắc Địa chỉ.

Từng bước với Người (độ phủ / chính xác):

| Thay đổi | Người |
|---|---|
| Mốc | 91,2% / 96,8% |
| Từ xưng hô viết hoa mở đầu họ tên ba chữ không thuộc tên ("Anh Nguyễn Văn Trường": giá trị sai làm Lan truyền trượt ~20 Lần nhắc) | 94,2% / 96,9% |
| Khối chữ ký: "đồng chí" + tên; tên trước "- chức danh"; tên sau "cơ quan + cấp + địa danh:"; "Phòng", "Cục", "Đội" không phải tên | 95,9% / 96,9% |
| Tên gọi sau chữ viết hoa đầu câu là từ thường ("Khi Hùng đến"; "khi" gặp viết thường trong Tài liệu) | 96,8% / 97,0% |

## Comments

- 2026-11-23, người dùng đổi phạm vi khi bắt đầu: chỉnh luật Người, nâng **cả độ phủ lẫn độ chính xác**; **không chỉnh Địa chỉ nữa**. Chỉnh lại **Khu vực**: chỉ địa danh trong tên Tòa án, Viện kiểm sát, Thi hành án dân sự; bỏ Công an, Ủy ban nhân dân và địa danh đứng riêng trong thân bài; tắt Lan truyền cho Khu vực (cùng địa danh ở chỗ khác không bị che). GLOSSARY sửa theo. Các mục Địa chỉ ở trên bỏ.
- Dữ liệu chuẩn: không đánh dấu lại cả 6 Tài liệu. Khu vực: lọc bằng script (bỏ Lần nhắc không đứng sau Tòa, Viện, Thi hành án; file cũ giữ ở `.truth.json.bak`). Người: các đề xuất thừa được liệt kê dưới đây để người dùng soát, chỗ nào là tên thật thì thêm vào Dữ liệu chuẩn.
- Seam test đã thống nhất: `suggest()` trên văn bản giả (từng luật Khu vực, Người); Đề xuất cộng Lan truyền trên Hồ sơ (Khu vực không lan; tên người OCR đọc lệch); số đo `hoso eval` trên 6 Tài liệu mẫu ghi vào ticket.
- Mốc trước khi chỉnh (`hoso eval pdfs`, Dữ liệu chuẩn chưa lọc): Người độ phủ 91,2% (515/565), chính xác 96,8% (521/538); Khu vực 90,6% / 94,2%.
- Dữ liệu chuẩn Khu vực: script lọc 6 file (bản cũ ở `pdfs/<tên>.truth.json.bak`): bỏ 28 Lần nhắc (20 sau Công an, 3 sau UBND, 5 đứng riêng); giữ những chỗ tên cơ quan OCR đọc lệch ("VK&ND", "T.H.A", "THAHS", "ÒA ÁN NHÂN DẦN"). 20260605151250 lưu theo kiểu cũ (Loại Tòa án, Viện kiểm sát, cả tên cơ quan): đổi sang Khu vực, cắt tên cơ quan khỏi Lần nhắc (chữ và vùng, vùng tính lại theo phần địa danh còn lại).
- Luật Khu vực: tên cơ quan chịu lỗi OCR một ký tự khi ghép các mảnh liền nhau, "THA"/"T.H.A" viết hoa là Thi hành án; tên tỉnh, thành phố trực thuộc trung ương trọn vẹn là hết địa danh (không nuốt chữ của cột bên cạnh).
- Khu vực còn lại: sót "khu vực 10- [Tà Nội" (OCR đọc "Hà Nội" có dấu "[" chen vào); thừa "TAND TP Hà Nệt THẩm phán" (OCR đọc "Hà Nội" lệch hai ký tự, không nhận ra là cấp tỉnh). Không nới thêm vì dễ nhận nhầm.
- 17 đề xuất thừa của Người cần người dùng soát (chữ đã che: X là chữ viết hoa, # là số, ⟦⟧ là đề xuất). Nhiều chỗ có vẻ là tên thật mà Dữ liệu chuẩn chưa có ("Bà X X X - Kiểm sát viên", "Ông X X X trình bày", "chị X không liên quan", "con bà: X X"): nếu đúng là tên thì thêm vào Dữ liệu chuẩn của Tài liệu đó. Chỗ thừa thật thấy được: "Tạm giữ vật chứng" (tr 4 của 20260115173846).
  - `20260115173846 | tr  1 | tòa: Bà ⟦X X X-⟧ X sát viên.`
  - `20260115173846 | tr  3 | X X cho X và ⏎ ⟦X⟧ có X X X X X kiểm X. X X X và X X`
  - `20260115173846 | tr  3 | X, X X X X X X và ⟦X.⟧ X X X X mặt X`
  - `20260115173846 | tr  4 | để làm X sự X. ⏎ ⟦X giữ⟧ X chứng gồm: # (hai) viên X X X và # (một) phần viên`
  - `20260115173846 | tr  7 | thẩm. Người có quyền lợi nghĩa vụ liên quan và bà ⟦X⟧ có quyền X cáo`
  - `20260115173846 | tr  7 | X X, X X X, X ký của X X viên: X X X ⟦X⟧`
  - `20260115173846 | tr  7 | X X, X X X, X ký của X X viên: ⟦X X⟧ X X`
  - `20260605151250 | tr  1 | tôn giáo: không; con ông: X X X, sinh năm #; con bà: ⟦X X⟧ (+1 dòng)`
  - `20260605151250 | tr  4 | các X X của X. X có X ký X tên của đối X ⟦X X X;⟧ # (+1 dòng)`
  - `20260605151250 | tr  6 | X X không X X xử lý đối với chị ⟦X⟧ và đã X X xe X cho chị`
  - `20260605151250 | tr  6 | X X X X, chị ⟦X⟧ không liên quan X X X X X X phép X`
  - `20260605151250 | tr  6 | X xe X cho chị ⏎ ⟦X⟧ là có căn X, X X định X luật.`
  - `20260605160845 | tr  3 | X định: ⟦X⟧ X X X sinh X của cháu X X X: X X X⁄`
  - `20260605160845 | tr  4 | - Ông ⟦X X X⟧ trình X: Ông tự X X bị cáo X thường cho`
  - `20260605160845 | tr  6 | X X cháu ⟦X⟧ X X X quan X X X.`
  - `20260605160845 | tr  6 | X X X (đã X X X). ⟦X⟧ X X chứng theo X bản X X`
  - `20260605160845 | tr  7 | Ông ⟦X X X⟧ có quyền X cáo bản án về những X X trực X`
- 18 Lần nhắc Người còn sót, đều thuộc người đã che ở chỗ khác:
  - Dữ liệu chuẩn đánh dấu chữ OCR đọc hỏng thành chữ thường hoặc dấu câu ("đang", "và", "...").
  - Hai chữ cuối của họ tên ("cho X X", "và X X") và tên trong ngoặc kép (tên thường gọi): chưa Lan truyền dạng hai chữ cuối.
  - Tên gọi một chữ OCR đọc lệch dấu, hoặc đứng ngay trước chữ viết hoa khác.
- Đã thử và bỏ: nhận tên gọi lệch dấu (bỏ dấu khớp tên gọi của một người duy nhất, gắn Cần duyệt). Không thêm được Lần nhắc nào (các chỗ sót đó không đứng riêng) mà thêm 3 đề xuất thừa ("Thư" trong "Thư ký" khớp tên gọi "Thu").
- Luật "từ xưng hô viết hoa mở đầu tên" không nhận "Anh" là tên đệm ("Nguyễn Anh Tuấn"); luật khối chữ ký không nhận địa danh mang tên người sau chữ chỉ cấp, đường phố ("phường Trần Phú - Trưởng Công an").
- Sửa theo review (Standards, Spec):
  - Nhánh tiêu đề hai cột chỉ khi tên cơ quan mở đầu dòng: "của VKSND, Công an" xuống dòng "huyện Gia Lâm" không còn ra Khu vực (đường lọt Công an).
  - Cơ quan thi hành án gồm cả hình sự ("THAHS", "Thi hành án hình sự"), theo lời người dùng "thi hành án"; địa danh sau "… Công an" vẫn không phải Khu vực. GLOSSARY sửa theo.
  - Tên gọi sau chữ đầu câu: không áp với họ trùng từ thường ("Hồ", "Lý", "Vũ"…); chữ viết hoa sau từ địa danh (so nguyên dấu: "phố Huế", "xã Phúc") không phải tên gọi.
  - Tên trước "- chức danh": không nhận chữ viết hoa toàn bộ ("CHÁNH ÁN"), tên tỉnh ("Hà Nội - Kiểm sát viên"); "Trưởng", "Phó" phải nguyên dấu (không nhầm "Trường", "Phố"); thêm "Chánh án" vào chức danh.
  - Từ xưng hô viết hoa sau từ địa danh không mở đầu tên ("huyện Anh Sơn", "xã Cô Tô", "xã Bà Điểm").
  - Luật dấu hai chấm nhận cả "Viện kiểm sát nhân dân khu vực 10: …"; thêm test cho "Anh" là tên đệm.
  - Gọn code: một chỗ kiểm tra "mở đầu tên", một hàm bỏ từ xưng hô, hằng số có tên.
  - Số đo không đổi sau các sửa này (Người 96,8% / 97,0%, Khu vực 98,5% / 98,6%).
- Cố ý giữ: chặn tên tỉnh trọn vẹn trong `place_name_end` dùng chung cho Địa chỉ (số đo Địa chỉ không đổi); test "họ tên dính '(tên thường gọi'" giữ làm test hồi quy dù không kèm sửa code.
