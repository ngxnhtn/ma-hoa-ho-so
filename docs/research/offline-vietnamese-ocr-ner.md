# Offline OCR, NER and PDF tooling for redacting Vietnamese court documents

Research date: 2026-11-21. Scope: offline, cross-platform (macOS/Windows/Linux) desktop app, Rust engine + Tauri UI, input = **scanned** PDFs of Vietnamese judgments (bản án) and indictments (cáo trạng).

Legend: **[V]** = verified from a primary source or a local check during this research. **[U]** = not verified; treat as a lead.

## Summary table

| Area | Option | Vietnamese fit | Boxes | Size | License | Rust / bundling |
|---|---|---|---|---|---|---|
| OCR | **Tesseract 5.5.4** + `vie` LSTM | Good on clean print; drops some diacritics on degraded scans (local test) | word + symbol | best 12.4 MB, fast 0.53 MB | Apache-2.0 | C++ lib; `leptess` (stale, 2023), `tesseract-rs` 0.4.0 (builds Tesseract+Leptonica itself), `tesseract-static` |
| OCR | **Apple Vision** (`VNRecognizeTextRequest` rev 3, accurate) | `vi-VT` supported; 0 errors in local test | line, plus word/char via `boundingBox(for:)` | built into OS | OS API | macOS only; `objc2-vision` |
| OCR | **Windows.Media.Ocr** | Depends on installed OCR language pack [U for `vi`] | line + word (`OcrWord.BoundingRect`) | built into OS | OS API | Windows only; `windows` crate |
| OCR | PaddleOCR PP-OCRv5 latin / **PP-OCRv6** (ONNX) | **Officially lists Vietnamese, but the shipped dictionaries lack 45 of 67 lowercase Vietnamese vowel forms (ạ ả ố ự …)** | line (word boxes not documented) | v6: det 62 MB, rec 4.5–77 MB | Apache-2.0 | ONNX via `ort`; Rust ports `oar-ocr`, `retto` |
| OCR | VietOCR | Built for Vietnamese (handwritten + printed) | **none**: line recognizer only, needs a separate detector | not stated | Apache-2.0 | PyTorch; community ONNX exports only |
| OCR | `ocrs` 0.14.0 | **Cannot output diacritics**: ASCII-only alphabet | word + line | small | MIT/Apache-2.0 | Pure Rust (`rten`) |
| NER | **PhoBERT** base / large (VinAI) | VLSP-2016 F1 93.6 / 94.7 (gold segmentation) | n/a | 135M / 370M params | **MIT** (base, large); **AGPL-3.0** (base-v2) | ONNX via `ort`; `tokenizer.json` exists; **needs word segmentation** |
| NER | XLM-R base / large | VLSP-2016 F1 92.0 / 92.8 (in PhoBERT paper) | n/a | ~270M / ~550M [U] | MIT | ONNX in HF repo; SentencePiece, no segmenter |
| NER | VnCoreNLP | VLSP-2016 F1 88.6 | n/a | jar 27 MB + models 115 MB | **GPL-3.0+** | Java 1.8+ |
| NER | underthesea 9.3.0 | CRF + transformer NER [F1 U] | n/a | — | Apache-2.0 (Python); **`underthesea_core` Rust crate is GPL-3.0** | Python |
| NER | GLiNER (`gline-rs`) | Zero-shot labels; Vietnamese not evaluated [U] | n/a | 1.2 GB fp32 / 303 MB int8 ONNX (gliner-x-base) | Apache-2.0 | Pure Rust + `ort` |
| Segmenter | RDRsegmenter (standalone) | What PhoBERT was pre-trained with | n/a | small (`Model.RDR` + `VnVocab`) | **Apache-2.0** | Java; small enough to port to Rust |
| PDF render | **pdfium-render 0.9.5** | — | — | PDFium dylib per platform | MIT/Apache-2.0 (crate); PDFium BSD-3 [U]; pdfium-binaries MIT | dynamic or static link; prebuilt binaries |
| PDF render | hayro 0.9.0 | — | — | — | MIT/Apache-2.0 | Pure Rust; has JBIG2/JPX/CCITT decoders; still maturing |
| PDF render | mupdf-rs 0.8.0 | — | — | — | **AGPL-3.0** | Not recommended (see §3) |
| PDF write | lopdf 0.47, printpdf 0.12.14, pdf-writer 0.15 | — | — | — | MIT; MIT; MIT/Apache-2.0 | Pure Rust |
| Law | NQ 03/2017/NQ-HĐTP Art. 7 + Công văn 144/TANDTC-PC | Names → letters (A, B, C; "Nguyễn Văn A"); addresses → "đường M, phường N, quận P"; keep court officials and province names | — | — | — | — |

---

## 1. Offline OCR for printed Vietnamese with word-level boxes

### 1.1 Tesseract

- **Version:** latest release 5.5.4 (2026-10-28) [V: GitHub releases API]. License Apache-2.0.
- **Vietnamese models** (measured download sizes, 2026-11-21) [V]:

  | Repo | `vie.traineddata` | `script/Vietnamese.traineddata` |
  |---|---|---|
  | `tessdata_best` (float LSTM, most accurate) | 12,435,550 B | 12,435,419 B |
  | `tessdata_fast` (int8 LSTM, fastest) | 531,275 B | 1,667,794 B |
  | `tessdata` (legacy + LSTM; Homebrew's `tesseract-lang` ships this) | 7,763,728 B | 1,667,794 B |

  tessdata_best: "Best (most accurate) trained LSTM models", Apache-2.0, works only with the LSTM engine of Tesseract 4+ ([repo](https://github.com/tesseract-ocr/tessdata_best)).
- **Boxes:** Tesseract's iterator API returns words and symbols (characters) with bounding boxes and confidences. hOCR, TSV and ALTO outputs also give word boxes. This is standard Tesseract behavior and was not re-checked here.
- **Accuracy:** No published head-to-head CER benchmark for modern printed Vietnamese was found. A 2025 survey ([arXiv 2506.05061](https://arxiv.org/abs/2506.05061)) says Tesseract's Vietnamese accuracy "remains limited due to diacritic handling and document noise".
- **Local check (anecdotal, 1 synthetic page; not a benchmark):** a court-style paragraph set in Times New Roman, rendered at 300 dpi then degraded (blur, 0.7° skew, downscale to about 150 dpi, noise, JPEG q40).
  - Clean image: CER 0.4% for all three model sets.
  - Degraded image: CER 0.7%, WER 3.4% for best, fast and standard alike.
  - Errors were dropped diacritics in names and addresses: "Trần" became "Trân", and "số" became "sô" (best) or "phố" became "phó" (fast).

  This error class matters for redaction. A name read as "Trân" no longer string-matches "Trần" elsewhere, so matching must be diacritic-insensitive or fuzzy.
- **Rust bindings** (crates.io, 2026-11-21):
  - `leptess` 0.14.0, MIT. Last published 2023-02, last pushed 2024-01. Needs system Tesseract and Leptonica.
  - `tesseract` 0.15.2, MIT (2025-04).
  - `tesseract-rs` 0.4.0, MIT (2026-07). "Rust binding for Tesseract OCR with built-in compilation of Tesseract and Leptonica libraries."
  - `tesseract-static` 0.2.1, Apache-2.0. Statically links Tesseract and Leptonica.
  - `kreuzberg-tesseract` 4.10.4, MIT.

  Bundling means building C++ Tesseract plus Leptonica for 3 OSes (static linking is easiest to ship) and shipping the `.traineddata` file.

### 1.2 Apple Vision (macOS)

- Ran `VNRecognizeTextRequest.supportedRecognitionLanguages` on macOS 26.6.2 [V, local]. Vietnamese (`vi-VT`, Apple's identifier) is available only in **revision 3, `.accurate` level**. The `.fast` level supports only en/fr/it/de/es/pt.
- **Local check:** on the same degraded image, Vision (accurate, `vi-VT`) got **CER 0.0%** with and without language correction. That is a single sample.
- **Boxes:** `VNRecognizedTextObservation` is line-level. `VNRecognizedText.boundingBox(for: Range)` gives a box for any substring, so you can get word or character boxes by enumerating ranges [V via Apple docs signature; behavior U].
- **Unverified:** the earliest macOS version with Vietnamese. Revision 3 dates from macOS 13; Vietnamese was likely added in macOS 14. Check at runtime.
- **From Rust:** `objc2-vision` 0.3.2 (Zlib/Apache-2.0/MIT), or a small Swift shim.
- **Licensing and bundling:** no model to ship. macOS only.

### 1.3 Windows.Media.Ocr (Windows 10/11)

- Results are split into `OcrLine` and then `OcrWord`, and each word carries text, size and position ([docs](https://learn.microsoft.com/en-us/uwp/api/windows.media.ocr.ocrengine)) [V].
- Languages come from what is installed on the device (`AvailableRecognizerLanguages`, `TryCreateFromLanguage`). The `MaxImageDimension` property limits input size.
- **[U]** Whether a Vietnamese OCR language component exists and how good it is. Microsoft's docs don't list per-language support; test on a real machine. Users may need to install the language capability, which can conflict with the "no network" requirement.
- **From Rust:** the `windows` crate (0.62.x).

### 1.4 PaddleOCR (PP-OCRv5 / PP-OCRv6) via ONNX

- **Versions:** PaddleOCR 3.7.0 (2026-06-11) introduced **PP-OCRv6**: tiny/small/medium tiers, 1.5M–34.5M params, "50 languages with a single unified model (Chinese, English, Japanese, and 46 Latin-script languages)" ([README](https://github.com/PaddlePaddle/PaddleOCR)). Apache-2.0.
- **Official ONNX models** on Hugging Face (`PaddlePaddle/PP-OCRv6_*_onnx`, Apache-2.0, 2026-06-09) [V sizes]:
  - detection medium: 62.0 MB
  - recognition medium: 76.6 MB
  - recognition small: 21.2 MB
  - recognition tiny: 4.5 MB
- PP-OCRv5's `latin_PP-OCRv5_mobile_rec` lists Vietnamese among its languages, with 84.7% accuracy on a 3,111-image Latin set ([docs](https://www.paddleocr.ai/main/en/version3.x/algorithm/PP-OCRv5/PP-OCRv5_multi_languages.html)).
- **Critical finding [V, local inspection of the shipped `inference.yml` dictionaries and `ppocrv5_latin_dict.txt`]:** neither the PP-OCRv6 unified dictionary nor the PP-OCRv5 latin dictionary contains the Vietnamese tone-marked vowels with dot-below, hook-above or stacked marks (ạ ả ấ ầ ẩ ẫ ậ ắ ằ … ố ổ ỗ ộ ớ ờ ở ỡ ợ ụ ủ ứ ừ ử ữ ự ỳ ỷ ỹ ỵ, and their capitals). They also have no combining marks.
  - The PP-OCRv5 latin dictionary misses 45 of 67 lowercase Vietnamese vowel forms.
  - These CTC models therefore **cannot emit correct Vietnamese** for many syllables (e.g. "Nguyễn", "Trần", "Hồng", "Lợi") despite the "Vietnamese" label.
  - PaddleOCR's repo does contain a full `ppocr/utils/dict/vi_dict.txt` (last touched 2024-08). No current official Vietnamese recognition model was found; you would need a fine-tuned or community model.
- **Boxes:** the pipeline returns line polygons (`rec_polys`/`rec_boxes`). Word-level boxes are not documented for v5/v6 [U]. CTC character positions can be used to approximate word splits.
- **Rust:** `ort`-based ports exist: [`oar-ocr`](https://github.com/GreatV/oar-ocr) and [`retto`](https://github.com/NekoImageLand/retto), both listed in the ort README.
- **Use case:** the PP-OCRv6 detection model is still useful as a text-line detector feeding a Vietnamese recognizer (see VietOCR).

### 1.5 VietOCR

- [pbcquoc/vietocr](https://github.com/pbcquoc/vietocr): Apache-2.0, last pushed 2025-01-19.
- Architecture: VGG19-bn plus Transformer or Seq2Seq.
- It is **line recognition only**: no detector, no word or character boxes.
- Reported full-sequence accuracy on its 10M-image set: 0.880 (Transformer), 0.870 (Seq2Seq). Speed: 86 ms vs 12 ms per line on a 1080 Ti.
- Model size and official ONNX export are not stated.
- Community ONNX exports exist, unaudited:
  - `txdat/vietocr_onnx` (MIT, 2023)
  - `duchoa1297/vietocr-onnx` (Apache-2.0, 2026-10), which pairs vgg_seq2seq with PP-OCRv6 detection
- **Implication:** to get word boxes, you must split each line yourself (e.g. by column projection or CTC/attention alignment). The recognizer's attention decoder gives no positions.

### 1.6 `ocrs` (pure Rust)

- `ocrs` 0.14.0 (2026-11-08), MIT/Apache-2.0, built on the `rten` runtime.
- Outputs word and line positions.
- The README says "Latin alphabet only". The source's `DEFAULT_ALPHABET` is **ASCII only** [V, `ocrs/src/lib.rs`], so it **cannot recognize Vietnamese diacritics**.
- Its detection model could still be reused. Recognition would need retraining with a Vietnamese alphabet.

### OCR takeaways

- Tesseract `vie` is the only cross-platform, bundleable, word-box-native, permissively licensed option that outputs Vietnamese today.
- Apple Vision is clearly stronger on macOS in the quick test.
- Neither PaddleOCR v5/v6 nor `ocrs` can emit full Vietnamese out of the box.
- No rigorous public benchmark exists. **Build a small in-house eval set** of real scanned bản án pages with ground truth, and measure CER with a focus on name and address tokens.

---

## 2. Vietnamese NER (PERSON / LOCATION / ORG), offline

### 2.1 PhoBERT (VinAI)

- **Models** ([repo](https://github.com/VinAIResearch/PhoBERT); HF tags checked 2026-11-21) [V]:
  - `phobert-base`: 135M params, **MIT**
  - `phobert-large`: 370M params, **MIT**
  - `phobert-base-v2`: 135M params, **AGPL-3.0**. Avoid it for a closed-source desktop app.
  - Max sequence length 256 tokens.
- **F1 on VLSP-2016 NER** (Table 3, [Nguyen & Nguyen, Findings of EMNLP 2020](https://arxiv.org/abs/2003.00744)) [V]:
  - PhoBERT-base 93.6, PhoBERT-large 94.7
  - XLM-R-base 92.0, XLM-R-large 92.8
  - VnCoreNLP-NER 88.6, BiLSTM-CNN-CRF 88.3
  - **These scores use the dataset's gold word segmentation.** Real pipelines with automatic segmentation, plus OCR noise, will score lower.
- **PhoNER_COVID19** ([NAACL 2021](https://arxiv.org/abs/2104.03879)): PhoBERT-large reaches micro-F1 0.945 vs 0.938 for XLM-R-large. Automatic word segmentation improved NER over syllable level (e.g. BiLSTM-CNN-CRF 0.906 → 0.910).
  - Entity types include PERSON_NAME, LOCATION, ORGANIZATION, AGE, GENDER, JOB, and others.
  - **Dataset terms: "research or educational purposes only", no redistribution** ([repo](https://github.com/VinAIResearch/PhoNER_COVID19)). The commercial-use status of models trained on it is unclear.
- **Ready-made NER checkpoints:** VinAI doesn't publish a standalone PhoBERT NER head. [PhoNLP](https://github.com/VinAIResearch/PhoNLP) (BSD-3-Clause code, NAACL 2021) is a joint POS/NER/dependency-parsing model on PhoBERT. The license of its pretrained weights and training data is [U]. You will most likely fine-tune your own model.
- **VLSP data licensing [U]:** VLSP datasets are normally distributed under a signed research agreement. Check before training a shipped model on them.
- **Tokenizer:** `vinai/phobert-*` on HF now include a `tokenizer.json` [V]. It is a BPE model with `</w>` end-of-word suffix, a `WhitespaceSplit` pre-tokenizer, about 64k vocab, and no normalizer, so the Rust `tokenizers` crate (0.23.2, Apache-2.0) can load it. Whether it matches the original fastBPE `@@` slow tokenizer token-for-token is **[U]**; diff on a corpus before relying on it. The PhoBERT README still says the fast tokenizer was not merged into `transformers` main.
- **Word segmentation requirement and what it implies:**
  - The README says: "INPUT TEXT MUST BE ALREADY WORD-SEGMENTED!" Use RDRSegmenter (as in VnCoreNLP), since the pre-training data was segmented with it. Example: `Nguyễn_Văn_An sinh_năm 1985`.
  - Rust has no segmenter. Options:
    - (a) Port [RDRsegmenter](https://github.com/datquocnguyen/RDRsegmenter). It is **Apache-2.0** (standalone repo, ~10 small Java files plus `Model.RDR` and `VnVocab`), so a Rust port is feasible and license-clean. **Don't** take it from VnCoreNLP, which is GPL-3.0.
    - (b) Use `underthesea_core`. It is Rust, but GPL-3.0.
    - (c) Avoid segmentation by choosing a syllable-level model (XLM-R, or ELECTRA-style Vietnamese models).
  - OCR errors (missing diacritics) also degrade dictionary-based segmentation, which compounds NER errors.
  - Segmented words span several space-separated syllables, and each syllable is one OCR "word". Map entity spans back to OCR boxes as the **union of syllable boxes**, and keep a syllable↔token offset table.
- **ONNX:** standard RoBERTa token classification exports cleanly with Optimum or `torch.onnx` (not verified for PhoBERT specifically). Model size is about 540 MB fp32 for base, roughly 135–180 MB int8 [U, estimate from parameter count].

### 2.2 VnCoreNLP

- [vncorenlp/VnCoreNLP](https://github.com/vncorenlp/VnCoreNLP): **GPL-3.0-or-later** [V, LICENSE.md].
- Java 1.8+. `VnCoreNLP-1.2.jar` is about 27 MB, with models of about 115 MB.
- VLSP-2016 NER F1 88.6 (as reported in the PhoBERT paper).
- Bundling a JVM plus GPL code into a desktop app is heavy and has license consequences. Use it as a reference only.

### 2.3 underthesea

- [undertheseanlp/underthesea](https://github.com/undertheseanlp/underthesea): v9.3.0, Apache-2.0, active (pushed 2026-11-21).
- NER is in `underthesea/pipeline/ner/` with a CRF model (`ner_crf_2017_10_12.bin`) and a transformers model. Published F1 was not found [U].
- **Its Rust extension `extensions/underthesea_core` (v3.3.2) declares `license = "GPL-3.0"`** in Cargo.toml [V], unlike the Apache-2.0 Python package. Be careful when reusing it.

### 2.4 Multilingual / other models

- **XLM-R** (`FacebookAI/xlm-roberta-base`, MIT): the HF repo includes `model.onnx` and `tokenizer.json` (SentencePiece). It needs no word segmentation. VLSP-2016 F1 92.0 (base) and 92.8 (large), about 2 points behind PhoBERT-large.
- **NlpHUST/ner-vietnamese-electra-base:** VLSP-2018 overall F1 0.921, PERSON 0.966, LOCATION 0.937, ORG 0.883 (model card). **No license declared** [V absence], so you can't assume it is usable commercially.
- **GLiNER:**
  - `urchade/gliner_multi-v2.1` and `gliner_multi_pii-v1` are Apache-2.0.
  - `knowledgator/gliner-x-base` is Apache-2.0 with official ONNX (1.21 GB fp32, 303 MB quantized). Its listed languages **don't include Vietnamese**.
  - Rust runtime: [`gline-rs`](https://github.com/fbilhaut/gline-rs) 1.1.0 (Apache-2.0, on `ort`).
  - Zero-shot labels ("person", "address", "national ID number") are attractive, but Vietnamese accuracy is unmeasured [U]. Evaluate before adopting.
- **ONNX Runtime from Rust:** `ort` 2.0.0-rc.15 (2026-10-19, MIT/Apache-2.0) targets ONNX Runtime 1.31.0 (README badge). It is still a release candidate.
  - Its docs describe a default build-time download of prebuilt ORT binaries, or a `load-dynamic` mode that loads a shipped dylib at runtime. The docs page returned 403 here [U on exact feature names].
  - Shipping one ORT dylib per platform with the Tauri bundle is the usual approach.

### 2.5 Existing anonymization projects

- No mature open-source Vietnamese **court-document** anonymizer was found (GitHub searches, 2026-11-21).
- Small, very new Vietnamese PII repos exist, unaudited and with near-zero stars:
  - `ntrieuvi97/vipii` (MIT, "Presidio-style, offline")
  - `hmtrii/vipii` (MIT)
  - `iL3sor/Presidio-Vietnamese`
  - `PhucTang2005/Vietnamese-PII-NER`
- A dataset of Vietnamese judgments/precedents exists on HF: `tmquan/anle-toaan-gov-vn` (license and annotations [U]). Published judgments on congbobanan.toaan.gov.vn are already anonymized per NQ 03/2017, which makes them a possible source of weak supervision for "what gets masked" [idea, not verified].

### NER takeaways

Court documents are highly formulaic: "Bị cáo:", "sinh năm", "nơi cư trú:", "ông/bà", "CCCD số", 12-digit ID numbers, "thôn/xã/huyện/tỉnh" address chains. For high-recall redaction, combine:

1. Deterministic rules and regexes for IDs, phone numbers, dates of birth and address chains.
2. A fine-tuned PhoBERT-base (MIT) or XLM-R NER model.
3. Propagation of every detected name throughout the document, with diacritic-insensitive and fuzzy matching to absorb OCR errors.
4. Human review in the UI.

---

## 3. Rust PDF tooling

### 3.1 Rendering scanned pages to images

- **pdfium-render 0.9.5** (2026-11-01, MIT/Apache-2.0) ([repo](https://github.com/ajrcarey/pdfium-render)):
  - It doesn't include PDFium. It binds dynamically at runtime by default, or statically with the `static` feature.
  - Prebuilt PDFium comes from [bblanchon/pdfium-binaries](https://github.com/bblanchon/pdfium-binaries) (MIT packaging; latest `chromium/8165`, 2026-11-16). PDFium itself is BSD-3-Clause [U, check PDFium's LICENSE].
  - Renders pages to `image::DynamicImage`, and can also create PDFs and add image objects.
  - PDFium is **not thread-safe**. The crate serializes calls behind a mutex by default, so use multiple processes for parallelism.
- **hayro 0.9.0** (2026-11-02, MIT/Apache-2.0) ([repo](https://github.com/LaurenzV/hayro)):
  - Pure-Rust parsing and rendering, with dedicated JBIG2, JPEG2000 and CCITT G3/G4 decoders. Those codecs are typical in scanned PDFs.
  - It is still in development: the author lists robustness on untrusted input (timeouts, OOM), performance and API as open items.
  - Attractive for zero native dependencies; test it on real court scans first.
- **mupdf-rs 0.8.0** (`mupdf`, `mupdf-sys`): **AGPL-3.0**.
  - Distributing a desktop app that links MuPDF requires releasing the whole app's source under AGPL-compatible terms (AGPL §13's network clause is moot offline, but the GPL copyleft on distribution still applies).
  - The alternative is a commercial license from Artifex.
  - Avoid it unless the app will be open source.
- **`pdfium` crate (newinnovations/pdfium-rs):** **GPL-3.0**. Don't confuse it with `pdfium-render`.
- **Shortcut for scans:** most scanned PDFs embed one image per page (JPEG, JBIG2 or CCITT). Extracting the embedded image at native resolution, e.g. via `lopdf` plus `image`/`tiff` decoders, avoids resampling, but JBIG2/CCITT decoding then becomes your problem. Rendering through PDFium is simpler.

### 3.2 Writing the redacted PDF from images

- **lopdf** 0.47.0, MIT: low-level object model. Can also read and edit.
- **printpdf** 0.12.14, MIT: high-level, embeds images.
- **pdf-writer** 0.15.0, MIT/Apache-2.0 (Typst): fast, low-level, write-only. You do image encoding yourself (`jpeg-encoder`, or `image` for Flate/PNG).

**Safety note for a redaction tool:** write **new** PDFs that contain only the burned-in redacted raster images. Don't copy the source's objects (metadata, XMP, thumbnails, attachments, hidden text layers, incremental-update history). If you add a searchable text layer, generate it from the **redacted** text only.

---

## 4. Legal rule: Nghị quyết 03/2017/NQ-HĐTP

- **Status:** adopted 17/02/2017, issued 16/03/2017, effective 01/07/2017 ([text](https://dulieuphapluat.vn/van-ban/buu-chinh-vien-thong/nghi-quyet-032017nq-hdtp-cong-bo-ban-an-quyet-dinh-tren-cong-thong-tin-dien-tu-cua-toa-an-do-hoi-dong-tham-phan-toa-an-nhan-dan-toi-cao-ban-hanh-108006.html)).
  - No replacing resolution was found. NQ 02/2025/NQ-HĐTP amends five other HĐTP resolutions, apparently not this one [U: full text of 02/2025 not checked].
  - Check current status on vbpl.vn, especially given the 2024 Law on Organization of People's Courts.
- **Art. 4:** judgments **not** published on the portal include:
  - closed-session (xét xử kín) cases
  - state secrets; trade secrets requested to be kept confidential
  - cases with a participant under 18
  - judgments not yet legally effective
- **Art. 7 – Mã hóa thông tin** [V]:
  - **7.1** Encoding must be accurate, must not duplicate, and must "không làm thay đổi nội dung của bản án, quyết định".
  - **7.2** Encode "các thông tin về tên, địa chỉ của cá nhân, cơ quan, tổ chức" and other information about personal or family privacy, wherever publishing it would breach Art. 2's principles.
    - Example: "ông Nguyễn Văn Huy" → "ông A".
    - Company names → a letter, e.g. "Công ty trách nhiệm hữu hạn B".
    - Addresses → "đường M, phường N, quận P, thành phố Hà Nội".
  - **7.3** **Don't encode** the names of persons conducting proceedings (người tiến hành tố tụng: judges, clerks, prosecutors) or procedural bodies, nor names of provinces and centrally-run cities.
- **Công văn 144/TANDTC-PC (04/07/2017)**, implementing guidance ([text](https://dulieuphapluat.vn/van-ban/buu-chinh-vien-thong/cong-van-144tandtc-pc-nam-2017-thi-hanh-nghi-quyet-032017nq-hdtp-do-toa-an-nhan-dan-toi-cao-ban-hanh-101111.html)) [V]:
  - Use letters of the **Vietnamese alphabet (A, B, C …)**, optionally combined with numbers (1, 2, 3 …).
  - For bị cáo, bị hại, nguyên đơn, bị đơn, người khởi kiện and người bị kiện, use the **first letter of the given name**: "Nguyễn Văn An" → **"Nguyễn Văn A"**.
  - When given-name initials collide across different surnames, keep surname, middle name and initial: "Nguyễn Văn T", "Trần Văn T".
  - When surname, middle name and initial all collide, add numbers: "Nguyễn Văn H1", "Nguyễn Văn H2", "Nguyễn Văn H3".
  - For other participants of the same procedural role, use the role abbreviation plus a number: **NLQ1, NLQ2…** (người có quyền lợi, nghĩa vụ liên quan) and **NLC1, NLC2…** (người làm chứng).
  - The output must not duplicate or confuse readers, and must not change the judgment's content.
  - It doesn't enumerate other identifiers (dates of birth, ID numbers, plates, accounts). Those fall under 7.2's general "privacy" clause, which is a judgment call.
- **Design implications:**
  - (a) Keep a per-document **consistent mapping** (same person → same code), generated by the convention above, with collision handling.
  - (b) Maintain an allow-list for court officials, procedural bodies and province names.
  - (c) Because the source is scanned, "replacement" means drawing a box and optionally printing the code inside it. Text substitution isn't available.
- Also relevant, not researched in depth [U]: Vietnam's personal-data rules (Nghị định 13/2023/NĐ-CP, and the 2025 Personal Data Protection Law).

---

## Sources

- Tesseract releases: https://github.com/tesseract-ocr/tesseract/releases · tessdata_best: https://github.com/tesseract-ocr/tessdata_best · tessdata_fast: https://github.com/tesseract-ocr/tessdata_fast
- Rust crates (crates.io API, 2026-11-21): leptess, tesseract, tesseract-rs, tesseract-static, ocrs, rten, ort, tokenizers, gline-rs, pdfium-render, pdfium, mupdf, hayro, lopdf, printpdf, pdf-writer, objc2-vision, windows
- Apple Vision: https://developer.apple.com/documentation/vision/vnrecognizetextrequest (language list from a local runtime query, macOS 26.6.2)
- Windows OCR: https://learn.microsoft.com/en-us/uwp/api/windows.media.ocr.ocrengine
- PaddleOCR: https://github.com/PaddlePaddle/PaddleOCR · PP-OCRv5 multilingual: https://www.paddleocr.ai/main/en/version3.x/algorithm/PP-OCRv5/PP-OCRv5_multi_languages.html · PP-OCRv6 models: https://huggingface.co/PaddlePaddle/PP-OCRv6_medium_rec_onnx
- VietOCR: https://github.com/pbcquoc/vietocr · ocrs: https://github.com/robertknight/ocrs
- Vietnamese DAR survey: https://arxiv.org/abs/2506.05061
- PhoBERT: https://github.com/VinAIResearch/PhoBERT · paper https://arxiv.org/abs/2003.00744 · PhoNER_COVID19: https://github.com/VinAIResearch/PhoNER_COVID19, https://arxiv.org/abs/2104.03879 · PhoNLP: https://github.com/VinAIResearch/PhoNLP
- RDRsegmenter: https://github.com/datquocnguyen/RDRsegmenter · VnCoreNLP: https://github.com/vncorenlp/VnCoreNLP · underthesea: https://github.com/undertheseanlp/underthesea
- HF models: https://huggingface.co/vinai/phobert-base · https://huggingface.co/FacebookAI/xlm-roberta-base · https://huggingface.co/NlpHUST/ner-vietnamese-electra-base · https://huggingface.co/urchade/gliner_multi-v2.1 · https://huggingface.co/knowledgator/gliner-x-base
- ort: https://github.com/pykeio/ort · gline-rs: https://github.com/fbilhaut/gline-rs · oar-ocr: https://github.com/GreatV/oar-ocr
- pdfium-render: https://github.com/ajrcarey/pdfium-render · pdfium-binaries: https://github.com/bblanchon/pdfium-binaries · hayro: https://github.com/LaurenzV/hayro · mupdf-rs: https://github.com/messense/mupdf-rs
- NQ 03/2017/NQ-HĐTP and Công văn 144/TANDTC-PC: links in §4. Commentary: https://tapchitoaan.vn/vuong-mac-trong-cong-bo-ban-an-quyet-dinh-tren-cong-thong-tin-dien-tu-cua-toa-an
