# Ẩn danh hồ sơ (ma-hoa-ho-so)

Phần mềm offline che thông tin cá nhân trên bản án, cáo trạng tiếng Việt dạng PDF scan, thay mỗi thông tin bằng một Tên nhãn nhất quán.

## Language

**Hồ sơ** (`Case`):
Một nhóm **Tài liệu** người dùng tạo và đặt tên, thường là các giấy tờ của cùng một vụ án (cáo trạng, bản án…), cùng công việc Duyệt trên chúng: các Thực thể, Tên nhãn, Vùng che và trạng thái Duyệt. Các Tài liệu trong một Hồ sơ dùng chung Thực thể và Tên nhãn: cùng một người nhắc ở hai Tài liệu là một Thực thể, mang một Tên nhãn. Mỗi Tài liệu thuộc đúng một Hồ sơ. Hồ sơ được lưu trong phần mềm, mở lại làm tiếp được.
_Avoid_: dự án, project, vụ án (vụ án là khái niệm pháp lý, không phải đơn vị làm việc của phần mềm)

**Tài liệu** (`Document`):
Một file PDF scan đầu vào (ví dụ một bản án hoặc một cáo trạng).
_Avoid_: file, văn bản

**Thực thể** (`Entity`):
Một người, địa chỉ hoặc thông tin định danh cụ thể ngoài đời thực, có thể xuất hiện nhiều lần, ở một hay nhiều Tài liệu của Hồ sơ. Mỗi Thực thể có đúng một **Nhãn che** và một **Tên nhãn**.
_Avoid_: đối tượng, tên

**Nhãn che** (`EntityType`):
Phân loại của Thực thể (hoặc của Vùng che không gắn Lần nhắc), quyết định phần chữ của Tên nhãn. Gồm, theo thứ tự: Tên người (phần chữ của Tên nhãn là `Người`), Địa chỉ, Số văn bản, Giấy tờ (CCCD/CMND/hộ chiếu/số giam, số tài khoản, biển số, số điện thoại, email, số khung, số máy, IMEI), Khu vực, Tổ chức, Con dấu, chữ ký, và Khác (người dùng đặt một Nhãn che tự đặt). Ngày sinh không có Nhãn che riêng và mặc định không bị che; cần che thì người dùng tự đánh dấu vào Khác.
_Avoid_: loại thực thể, loại

**Khu vực** (`Jurisdiction`):
Phần địa danh có từ chỉ cấp (xã, phường, thị trấn, huyện, quận, thị xã, thành phố, khu vực…) đứng ngay sau tên một cơ quan nhà nước: Tòa án, Viện kiểm sát, cơ quan thi hành án, Công an, Cơ quan điều tra, Ủy ban nhân dân, Chi cục Thuế… ("Tòa án nhân dân khu vực 10 - Hà Nội", "Công an xã Phú Minh", "Ủy ban nhân dân huyện Gia Lâm"). Tên cơ quan vẫn đọc được; chỉ chỗ đứng ngay sau tên cơ quan mới là Lần nhắc, cùng địa danh nhắc ở chỗ khác thì không. Các cơ quan cùng khu vực là một Thực thể ("Tòa án nhân dân huyện Gia Lâm" và "Ủy ban nhân dân huyện Gia Lâm" cùng là `huyện A`), để người đọc vẫn biết hai cơ quan cùng thẩm quyền. Không có từ chỉ cấp ("Trường THCS Phú Minh") hay đứng riêng trong thân bài ("ở thị xã Sơn Tây") thì không phải Khu vực. Cấp tỉnh, thành phố trực thuộc trung ương đứng riêng ("Tòa án nhân dân thành phố Hà Nội", "Công an tỉnh Bắc Ninh") không phải Thực thể cần che; tên tỉnh đi kèm cấp dưới ("khu vực 10 - Hà Nội", "xã X, tỉnh Y") thuộc về Khu vực đó.
_Avoid_: tòa án (khi nói về Thực thể này), địa hạt

**Số văn bản** (`DocumentNumber`):
Số hiệu của một văn bản tố tụng (bản án, thụ lý, quyết định, cáo trạng, biên bản, kết luận giám định) được nhắc trong Tài liệu. Che vì số này đủ để tra ra vụ án. Văn bản tố tụng ở đây là thứ được nhắc tới, không phải một **Tài liệu**; số của văn bản pháp luật công khai (Nghị quyết, Thông tư…) không phải Số văn bản.

**Tổ chức** (`Organization`):
Doanh nghiệp, hợp tác xã, ngân hàng hay tổ chức khác không phải cơ quan nhà nước (cơ quan nhà nước thì địa danh trong tên là **Khu vực**). Cả cụm tên bị che, kể cả chi nhánh; Tên nhãn giữ nguyên loại hình như trong văn bản và thay tên riêng bằng chữ cái đầu của nó, viết hoa không dấu, theo Nghị quyết 03/2017/NQ-HĐTP: "Công ty TNHH Bình Minh" → `Công ty TNHH B`, "Hợp tác xã Tân Tiến" → `Hợp tác xã T`. Trùng chữ cái thì thêm số theo thứ tự xuất hiện (`B1`, `B2`).

**Con dấu, chữ ký**:
Nhãn che của Vùng che không gắn Lần nhắc đặt lên hình con dấu (tròn, dấu giáp lai, dấu treo), dấu tên, dấu chức danh hoặc chữ ký (thường đóng đè lên nhau, một Vùng che cho cả hai), do người dùng vẽ tay hoặc phần mềm tự đặt lên vệt đỏ có hình con dấu. Vùng che mang nhãn này tẩy mực đỏ trong vùng thành màu giấy thay vì tô đặc, nên chữ đen bên dưới vẫn đọc được; không in chữ `Con dấu, chữ ký`, không đánh số; không phải Thực thể nên không có Giá trị gốc và không vào Bảng đối chiếu.

**Nhãn che tự đặt** (`category`):
Tên người dùng tự đặt cho một Thực thể có Nhãn che Khác, dùng làm phần chữ của Tên nhãn: `Trường học #1`, `Ngày sinh #1`.
_Avoid_: tên loại

**Địa chỉ** (`Address`):
Toàn bộ cụm địa chỉ liền nhau, kể cả tỉnh/thành, được coi là một Lần nhắc của một Thực thể. Hai địa chỉ khác nhau ở bất kỳ cấp nào là hai Thực thể khác nhau.

**Lần nhắc** (`Mention`):
Một lần Thực thể xuất hiện trong văn bản của Tài liệu, ví dụ một họ tên đầy đủ hoặc chỉ tên gọi.
_Avoid_: occurrence, match

**Tên gọi**:
Chữ cuối của họ tên một **Người**, dùng để gọi ngắn trong thân bài ("bị cáo Thanh" cho "Khuất Văn Thanh"). Phần mềm xét những Người có họ tên trong cùng Tài liệu với Lần nhắc; Tài liệu đó không có ai mang Tên gọi này thì xét cả Hồ sơ. Đúng một người mang Tên gọi đó thì Lần nhắc thuộc người đó; nhiều người trùng Tên gọi thì Lần nhắc tạm thuộc người được nhắc gần nhất phía trước và **Chưa chắc**.
_Avoid_: tên ngắn, tên riêng

**Che Tên gọi**:
Cách che Người chọn theo Hồ sơ, và là mặc định: mỗi Lần nhắc của Người chỉ bị che phần Tên gọi, họ và tên đệm vẫn đọc được ("Phạm Văn B"). Cách còn lại là **Che cả họ tên** (`Người #1`). Người có Tên nhãn tuỳ chỉnh luôn được Che cả họ tên.
_Avoid_: che một phần, mã hoá tên

**Che đồng loạt** (`propagate`):
Việc tìm mọi Lần nhắc khác của các Thực thể đã có (Đề xuất hoặc người dùng tạo) trong mọi Tài liệu của Hồ sơ rồi che luôn: cùng giá trị, chịu lỗi OCR, và Tên gọi của Người. Chạy mỗi khi có Thực thể mới hay Tài liệu mới thêm vào Hồ sơ, trừ khi đang đánh dấu Dữ liệu chuẩn. Khu vực không Che đồng loạt (chỉ địa danh trong tên cơ quan mới là Khu vực). Lần nhắc người dùng đã xoá thì không bị Che đồng loạt gắn lại, cho tới khi Xoá hết chỗ che.
_Avoid_: Lan truyền

**Vùng che** (`RedactionRegion`):
Hình chữ nhật trên ảnh trang sẽ bị tô đặc trong **Bản đã che**; riêng Vùng che mang Nhãn che Con dấu, chữ ký thì tẩy mực đỏ thành màu giấy thay vì tô đặc. Phần lớn Vùng che sinh ra từ một Lần nhắc; Vùng che vẽ tay và Vùng che con dấu do Đề xuất đặt thì không gắn với Lần nhắc nào. Vùng che vẽ tay mặc định là ô đen không chữ (trừ khi mang Nhãn che Con dấu, chữ ký).
_Avoid_: box, highlight

**Tên nhãn** (`Label`):
Chuỗi thay thế hiển thị trên Vùng che, dạng `<phần chữ của Nhãn che> #<số>`, ví dụ `Người #1`, `Địa chỉ #2`. Khu vực đánh chữ cái theo cấp: `khu vực A`, `xã A`, `huyện A`, `tỉnh A`… (che phần địa danh, tên cơ quan vẫn đọc được: "Tòa án nhân dân khu vực A", "Chi cục Thi hành án dân sự huyện A"). Tổ chức giữ loại hình và lấy chữ cái đầu tên riêng: `Công ty TNHH B`. Con dấu, chữ ký không đánh số. Người trong Hồ sơ Che Tên gọi có Tên nhãn là chữ cái đầu của Tên gọi, viết hoa không dấu (`B` cho Bách, `D` cho Đức), thêm số theo thứ tự xuất hiện khi nhiều Người trùng chữ cái (`B1`, `B2`). Thứ tự xuất hiện tính theo thứ tự Tài liệu được thêm vào Hồ sơ (Tài liệu OCR xong muộn vẫn ở đúng chỗ nó được thêm), rồi theo vị trí trong Tài liệu, nên thêm Tài liệu mới không đổi số của Thực thể đã có (trừ khi Tài liệu mới có thêm Người hay Tổ chức trùng chữ cái: `B` thành `B1`). Duy nhất trong một Hồ sơ, giống nhau ở mọi Tài liệu.
_Avoid_: nhãn (dễ lẫn với Nhãn che), tag, bí danh

**Tên nhãn tuỳ chỉnh** (`custom_label`):
Tên nhãn người dùng tự gõ cho một Thực thể, hiện nguyên văn trên Bản đã che, không đánh số và không chiếm số của Nhãn che. Không trùng Tên nhãn tuỳ chỉnh khác trong Hồ sơ.
_Avoid_: nhãn tuỳ chỉnh, nhãn riêng, alias

**Chưa chắc** (`NeedsReview`):
Cờ trên Lần nhắc có thể là của nhiều Thực thể (nhiều người trùng Tên gọi; OCR đọc lệch dấu nên khớp nhiều họ tên), phần mềm tạm gán cho Thực thể được nhắc gần nhất phía trước. Lần nhắc vẫn bị che, nhưng có thể sai Tên nhãn, nên khi Duyệt người dùng phải chọn nó là của Thực thể nào trong số đó, một Thực thể mới, hay không che. Chọn rồi thì cờ mất và Che đồng loạt không gắn lại; tách riêng Lần nhắc đó cũng vậy. Gộp hai Thực thể thì cờ vẫn còn.
_Avoid_: Cần duyệt (dễ lẫn với bước Duyệt), phân vân

**Giữ lại** (`Kept`):
Trạng thái của một Thực thể được người duyệt chọn không che (ví dụ tên thẩm phán). Mặc định mọi Thực thể đều bị che.
_Avoid_: whitelist, bỏ qua

**Vai trò** (`Role`):
Vai trò tố tụng của một Người trong Hồ sơ (bị can, bị hại, nhân chứng…), do người dùng gán; một Người một vai cho cả Hồ sơ. Chỉ để tổ chức và tìm, không đổi cách che hay Tên nhãn, không in lên Bản đã che (có vào Bảng đối chiếu).
_Avoid_: chức danh, thân phận

**Người chờ**:
Họ tên kèm Vai trò do người dùng ghi trước khi Hồ sơ có Tài liệu chứa nó; mỗi lần thêm Tài liệu, phần mềm tìm theo luật Che đồng loạt, trúng thì nở thành Thực thể, chưa trúng thì vẫn nằm chờ. Không phải Thực thể nên luật Thực thể rỗng tự bỏ không áp dụng.
_Avoid_: người định trước, predefined

**Màu che**:
Màu tô của Vùng che thuộc một Thực thể, chọn trong 5 preset, chung cho màn hình và Bản đã che. Mặc định Người vàng chữ đen, các Nhãn che khác đen chữ trắng; chữ Tên nhãn trên nền ô luôn đủ tương phản đọc.
_Avoid_: highlight, màu nhãn

**Duyệt** (`Review`):
Bước bắt buộc trong đó người dùng xem, sửa, gộp, tách, thêm, xoá Thực thể, Lần nhắc và Tên nhãn, và chọn Thực thể cho các Lần nhắc Chưa chắc, trước khi xuất.

**Bản đã che** (`RedactedOutput`):
PDF đầu ra gồm ảnh trang đã tô đặc pixel tại các Vùng che (riêng Vùng che Con dấu, chữ ký thì tẩy mực đỏ thành màu giấy, để lộ chữ đen bên dưới), kèm lớp chữ tìm kiếm được, trong đó thông tin bị che bằng Vùng che tô đặc đã thay bằng Tên nhãn.
_Avoid_: bản mã hoá (phần mềm không mã hoá gì cả)

**Mẫu xuất** (`ExportChoice`; engine nhận `ExportOptions`):
Cách ghi ảnh trang của Bản đã che: kiểu màu (Màu, Xám, Đen trắng 1-bit), độ phân giải tối đa (không bao giờ nét hơn bản scan) và chất lượng JPEG. Có sẵn Giữ nguyên (mặc định: màu, độ phân giải gốc), Cân bằng (xám, 200dpi), Nhẹ nhất (đen trắng, 300dpi), hoặc Tuỳ chỉnh. Chọn trong Cài đặt, áp cho mọi lần xuất. Vùng che tô đặc ở mọi Mẫu xuất; Vùng che Con dấu, chữ ký cũng tẩy mực đỏ ở mọi Mẫu xuất.
_Avoid_: nén mạnh, chế độ nén

**Bảng đối chiếu** (`ReferenceTable`):
Danh sách Tên nhãn và Giá trị gốc của mọi Thực thể trong một Hồ sơ (cả Thực thể Giữ lại, không có Tên nhãn), kèm các Tài liệu nhắc tới Thực thể đó, để người dùng tra một Tên nhãn trên Bản đã che là ai. Xuất riêng ra file XLSX, CSV hoặc TXT; không bao giờ nằm trong Bản đã che. Chứa Giá trị gốc dạng chữ, phải giữ kín như hồ sơ gốc.
_Avoid_: bảng mã, khoá giải mã, bảng tra

**Giá trị gốc** (`value`):
Chữ thật của một Thực thể trước khi bị che, ví dụ họ tên đầy đủ. Được ghi trong Dữ liệu chuẩn, không bao giờ xuất hiện trong Bản đã che.
_Avoid_: giá trị thật, tên thật

**Đề xuất** (`Suggestion`):
Thứ phần mềm tự nhận diện để che: một Lần nhắc kèm Nhãn che dự đoán, hoặc một Vùng che Con dấu, chữ ký đặt lên con dấu đỏ trên ảnh trang (Đề xuất con dấu). Phần mềm chỉ nhận diện khi người dùng yêu cầu, trên một Tài liệu, cho các Nhãn che người dùng chọn; Đề xuất bị che ngay (Lần nhắc thành Thực thể; Vùng che con dấu dùng như Vùng che vẽ tay); khi Duyệt, người dùng Giữ lại, sửa hoặc xoá những gì không cần che. Chỗ người dùng đã xoá thì Đề xuất lại không đặt lại, cho tới khi Xoá hết chỗ che.
_Avoid_: dự đoán, prediction

**Xoá hết chỗ che** (`clear`):
Đưa cả Hồ sơ, mọi Tài liệu của nó, về như lúc vừa OCR xong: bỏ mọi Thực thể (kể cả Giữ lại), mọi Vùng che vẽ tay và Vùng che con dấu, bỏ danh sách Người chờ, và quên các chỗ người dùng đã xoá, nên Đề xuất và Che đồng loạt lại che được ở đó. Giữ nguyên Cách che Người và chế độ đánh dấu Dữ liệu chuẩn. Là một bước Hoàn tác.
_Avoid_: làm lại (là Redo), reset

**Dữ liệu chuẩn** (`GroundTruth`):
Danh sách đầy đủ mọi Thực thể và Lần nhắc cần che của một Tài liệu, do người dùng tự đánh dấu, dùng làm thước đo cho Đề xuất. Chỉ đánh dấu được trong Hồ sơ có đúng một Tài liệu. Khi đánh dấu Dữ liệu chuẩn, phần mềm không Đề xuất và không Che đồng loạt, để mọi Lần nhắc đều do người đánh dấu chọn.
_Avoid_: ground truth, đáp án

**Gỡ Tài liệu**:
Bỏ một Tài liệu khỏi Hồ sơ cùng mọi Lần nhắc và Vùng che của nó; Thực thể không còn Lần nhắc ở Tài liệu nào thì mất theo, nên Tên nhãn có thể đánh số lại. File PDF gốc trên máy không bị đụng tới. Không Hoàn tác được.
_Avoid_: đóng Tài liệu, xoá Tài liệu

**Rò rỉ** (`Leak`):
Chỗ Giá trị gốc hoặc chữ của một Lần nhắc bị che vẫn còn nhìn thấy trên ảnh, hoặc copy được từ lớp chữ, của Bản đã che.
_Avoid_: lộ lọt
