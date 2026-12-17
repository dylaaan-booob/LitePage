mod equations;
mod layout;
use image::RgbImage;
use layout::{Region, regions};
use liteparse::{
    stages::{ExtractRequest, Library, extract, open},
    types::PdfInput,
};
use pdfium::RectF;
use std::{env, error::Error, fs, path::PathBuf};

fn main() -> Result<(), Box<dyn Error>> {
    let [input, output]: [String; 2] = env::args()
        .skip(1)
        .collect::<Vec<_>>()
        .try_into()
        .map_err(|_| "Usage: litepage PAPER.pdf OUTPUT_DIRECTORY")?;
    let output = PathBuf::from(output);
    let library = Library::init();
    let input = PdfInput::Path(input);
    let document = open(&library, &input, None, &[])?;
    let mut request = ExtractRequest::default();
    request.output.emit_word_boxes = true;
    request.output.split_scripts = true;
    let pages = extract(&document, &request)?.pages;
    fs::create_dir_all(output.join("images"))?;
    let mut md = String::new();
    for page in pages {
        md.push_str(&format!("<!-- Page {} -->\n\n", page.page_number));
        let source = document.page(page.page_number as i32 - 1)?;
        let mut raster = None;
        for (i, region) in regions(&page, &source)?.into_iter().enumerate() {
            match region {
                Region::Text(line) => {
                    md.push_str(line.text.trim());
                    md.push('\n');
                }
                Region::Screenshot(rect) => {
                    if raster.is_none() {
                        let bitmap = source.render(144.)?;
                        raster = Some(
                            RgbImage::from_raw(
                                bitmap.width() as u32,
                                bitmap.height() as u32,
                                bitmap.to_rgb(),
                            )
                            .ok_or("invalid bitmap")?,
                        );
                    }
                    let path = format!("images/{}-{}.png", page.page_number, i + 1);
                    crop(raster.as_ref().unwrap(), &layout::viewport(&page), &rect)
                        .save(output.join(&path))?;
                    md.push_str(&format!("\n![Page {}]({path})\n\n", page.page_number));
                }
            }
        }
        md.push('\n');
    }
    fs::write(output.join("paper.md"), md)?;
    Ok(())
}

fn crop(image: &RgbImage, area: &RectF, rect: &RectF) -> RgbImage {
    let sx = image.width() as f32 / area.right;
    let sy = image.height() as f32 / area.bottom;
    let x = (rect.left * sx).floor() as u32;
    let y = (rect.top * sy).floor() as u32;
    let end_x = ((rect.right * sx).ceil() as u32).min(image.width());
    let end_y = ((rect.bottom * sy).ceil() as u32).min(image.height());
    image::imageops::crop_imm(image, x, y, end_x - x, end_y - y).to_image()
}
