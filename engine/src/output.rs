//! Ghi Bản đã che: PDF mới, mỗi trang đúng một ảnh JPEG phủ kín trang.

use image::{ImageEncoder, RgbImage};
use pdf_writer::{Content, Filter, Finish, Name, Pdf, Rect, Ref};

use crate::{PageInfo, Result};

const JPEG_QUALITY: u8 = 85;

pub(crate) struct Writer {
    pdf: Pdf,
    pages: Vec<Ref>,
    next: i32,
}

const CATALOG: Ref = Ref::new(1);
const PAGE_TREE: Ref = Ref::new(2);

impl Writer {
    pub fn new() -> Self {
        Self { pdf: Pdf::new(), pages: Vec::new(), next: 3 }
    }

    fn alloc(&mut self) -> Ref {
        let r = Ref::new(self.next);
        self.next += 1;
        r
    }

    pub fn add_page(&mut self, info: &PageInfo, img: &RgbImage) -> Result<()> {
        let mut jpeg = Vec::new();
        image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg, JPEG_QUALITY).write_image(
            img.as_raw(),
            img.width(),
            img.height(),
            image::ExtendedColorType::Rgb8,
        )?;

        let (page, content, image) = (self.alloc(), self.alloc(), self.alloc());
        self.pages.push(page);

        let (w, h) = (info.width_pt, info.height_pt);
        let mut p = self.pdf.page(page);
        p.parent(PAGE_TREE).media_box(Rect::new(0.0, 0.0, w, h)).contents(content);
        p.resources().x_objects().pair(Name(b"Im0"), image);
        p.finish();

        let mut x = self.pdf.image_xobject(image, &jpeg);
        x.width(img.width() as i32).height(img.height() as i32);
        x.color_space().device_rgb();
        x.bits_per_component(8);
        x.filter(Filter::DctDecode);
        x.finish();

        let mut c = Content::new();
        c.save_state();
        c.transform([w, 0.0, 0.0, h, 0.0, 0.0]);
        c.x_object(Name(b"Im0"));
        c.restore_state();
        self.pdf.stream(content, &c.finish());
        Ok(())
    }

    pub fn finish(mut self) -> Vec<u8> {
        let count = self.pages.len() as i32;
        self.pdf.pages(PAGE_TREE).kids(self.pages.iter().copied()).count(count);
        self.pdf.catalog(CATALOG).pages(PAGE_TREE);
        self.pdf.finish()
    }
}
