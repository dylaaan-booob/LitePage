mod captions;
mod equations;
mod figures;
mod layout;
mod margins;
use image::RgbImage;
use layout::{Region, regions};
use liteparse::{
    stages::{ExtractRequest, Library, extract, open},
    types::{Page, PdfInput},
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
    let mut pages = extract(&document, &request)?.pages;
    fs::create_dir_all(output.join("images"))?;
    let mut md = String::new();
    let excluded = pages
        .iter_mut()
        .map(margins::remove_arxiv)
        .collect::<Vec<_>>();
    let gutter = layout::gutter(&pages);
    let captions = captions::Captions::new(&pages);
    for (page, excluded) in pages.iter().zip(excluded) {
        md.push_str(&format!("<!-- Page {} -->\n\n", page.page_number));
        let source = document.page(page.page_number as i32 - 1)?;
        let bitmap = source.render(144.)?;
        let raster = RgbImage::from_raw(
            bitmap.width() as u32,
            bitmap.height() as u32,
            bitmap.to_rgb(),
        )
        .ok_or("invalid bitmap")?;
        let analysis = margins::analysis_raster(page, &raster, &excluded);
        for (i, region) in regions(page, &source, &analysis, gutter, &captions)?
            .into_iter()
            .enumerate()
        {
            match region {
                Region::Text(line) => {
                    md.push_str(line.text.trim());
                    md.push('\n');
                }
                Region::Screenshot(rect) => {
                    let path = format!("images/{}-{}.png", page.page_number, i + 1);
                    crop(&raster, page, &rect).save(output.join(&path))?;
                    md.push_str(&format!("\n![Page {}]({path})\n\n", page.page_number));
                }
            }
        }
        md.push('\n');
    }
    fs::write(output.join("paper.md"), md)?;
    Ok(())
}

fn crop(image: &RgbImage, page: &Page, rect: &RectF) -> RgbImage {
    let (sx, sy) = layout::scale(page, image);
    let x = (rect.left * sx).floor() as u32;
    let y = (rect.top * sy).floor() as u32;
    let end_x = ((rect.right * sx).ceil() as u32).min(image.width());
    let end_y = ((rect.bottom * sy).ceil() as u32).min(image.height());
    image::imageops::crop_imm(image, x, y, end_x - x, end_y - y).to_image()
}
