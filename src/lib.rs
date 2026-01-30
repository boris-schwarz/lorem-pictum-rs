use std::{borrow::Cow, io::Cursor};

use ab_glyph::{FontRef, PxScale};
use hex_color::HexColor;
use image::{ImageBuffer, ImageError, Rgb, RgbImage};
use imageproc::drawing::{draw_text_mut, text_size};

pub struct Pictum {
    pub buffer: ImageBuffer<Rgb<u8>, Vec<u8>>,
    pub width: u32,
    pub height: u32,
}
impl Pictum {
    pub fn new(width: u32, height: u32) -> Pictum {
        Pictum {
            buffer: RgbImage::new(width, height),
            width,
            height,
        }
    }
    pub fn add_background(&mut self, color: Rgb<u8>) {
        for x in 0..self.width {
            for y in 0..self.height {
                self.buffer.put_pixel(x, y, color);
            }
        }
    }
    pub fn add_text(&mut self, text: &str, color: Rgb<u8>) {
        let font = FontRef::try_from_slice(include_bytes!("OpenSans-Regular.ttf")).unwrap();
        let scale = PxScale::from(self.height as f32 / 6.0);
        let (w, h) = text_size(scale, &font, text);
        let x: i32 = ((self.width / 2) - (w / 2)).try_into().unwrap_or(0);
        let y: i32 = ((self.height / 2) - h).try_into().unwrap_or(0);
        draw_text_mut(&mut self.buffer, color, x, y, scale, &font, text);
    }
    pub fn into_bytes(&self) -> Result<Vec<u8>, ImageError> {
        let mut bytes: Vec<u8> = Vec::new();
        let result = self
            .buffer
            .write_to(&mut Cursor::new(&mut bytes), image::ImageFormat::Png);
        match result {
            Ok(_) => Ok(bytes),
            Err(error) => Err(error),
        }
    }
    pub fn save(&self, path: &str) {
        match self.buffer.save(path) {
            Ok(_) => {}
            Err(error) => println!("Error when saving image: {:?}", error),
        }
    }
}

pub fn rgb_from_user_input(input: String) -> Rgb<u8> {
    let cow: Cow<str> = if input.starts_with('#') {
        Cow::Borrowed(&input)
    } else {
        Cow::Owned(format!("#{}", input))
    };
    let str: &str = &cow;
    let hex: HexColor = HexColor::parse(str).unwrap_or(HexColor::rgb(0, 0, 0));
    Rgb([hex.r, hex.g, hex.b])
}
