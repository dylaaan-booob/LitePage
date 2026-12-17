use image::{Rgb, RgbImage};
use liteparse::types::{Page, TextItem};
use pdfium::RectF;
use std::borrow::Cow;

// Compare alignment across the line and the gap along it. A date can be
// several separate items, so follow adjacent fragments in both directions.
fn adjacent(a: &TextItem, b: &TextItem) -> bool {
    if a.rotation != b.rotation {
        return false;
    }
    let axes = |t: &TextItem| {
        if t.rotation.abs() == 180. {
            (t.y, t.height, t.x, t.x + t.width)
        } else {
            (t.x, t.width, t.y, t.y + t.height)
        }
    };
    let (x, w, start, end) = axes(a);
    let (other, width, from, to) = axes(b);
    (x - other).abs() < 1. && (from - end).max(start - to) <= w.max(width)
}

pub fn remove_arxiv(page: &mut Page) -> Vec<RectF> {
    let mut pending: Vec<_> = page
        .text_items
        .extract_if(.., |item| {
            item.rotation != 0. && item.text.contains("arXiv:")
        })
        .collect();
    let mut boxes = Vec::new();
    while let Some(t) = pending.pop() {
        pending.extend(page.text_items.extract_if(.., |item| adjacent(&t, item)));
        boxes.push(RectF {
            left: t.x,
            top: t.y,
            right: t.x + t.width,
            bottom: t.y + t.height,
        });
    }
    boxes
}

// Keep the rendered page intact for cropping. Only analysis sees blank
// pixels at excluded boxes, including a small fringe for antialiasing.
pub fn analysis_raster<'a>(
    page: &Page,
    raster: &'a RgbImage,
    excluded: &[RectF],
) -> Cow<'a, RgbImage> {
    let mut analysis = Cow::Borrowed(raster);
    let (sx, sy) = crate::layout::scale(page, raster);
    for rect in excluded {
        let right = ((rect.right * sx + 1.).ceil() as u32).min(raster.width());
        let bottom = ((rect.bottom * sy + 1.).ceil() as u32).min(raster.height());
        let image = analysis.to_mut();
        for y in (rect.top * sy - 1.) as u32..bottom {
            for x in (rect.left * sx - 1.) as u32..right {
                image.put_pixel(x, y, Rgb([255; 3]));
            }
        }
    }
    analysis
}
