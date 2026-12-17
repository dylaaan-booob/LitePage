use crate::layout::{self, contains, lines, viewport};
use image::{Rgb, RgbImage};
use liteparse::types::{Page, ProjectedLine, TextItem};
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

// Scan inward to the first clear separation from body text or figures.
// Include nearby rules and logos in the same band as the text.
fn outer_band(page: &Page, image: &RgbImage, footer: bool) -> Option<RectF> {
    let (_, sy) = layout::scale(page, image);
    let h = image.height() as usize;
    let mut last = None;
    let stride = image.width() as usize * 3;
    for i in 0..h / 8 {
        let y = if footer { h - 1 - i } else { i };
        if layout::has_ink(&image.as_raw()[y * stride..(y + 1) * stride]) {
            last = Some(i);
        } else if let Some(end) = last
            && (i - end) as f32 >= 11. * sy
        {
            let depth = (i + end) as f32 / (2. * sy);
            let mut area = viewport(page);
            if footer {
                area.top = area.bottom - depth;
            } else {
                area.bottom = depth;
            }
            return Some(area);
        }
    }
    None
}

fn number(text: &str) -> Option<usize> {
    let text = text.trim();
    let digits = text.strip_prefix("Page ").unwrap_or(text).trim();
    digits
        .bytes()
        .all(|b| b.is_ascii_digit())
        .then(|| digits.parse().ok())
        .flatten()
}

fn page_number(page: &Page, line: &ProjectedLine) -> bool {
    let x = (line.bbox.x + line.bbox.width / 2.) / page.page_width;
    (x < 0.20 || x > 0.80 || (x - 0.5).abs() < 0.06) && number(&line.text) == Some(page.page_number)
}

struct Band {
    area: RectF,
    lines: Vec<ProjectedLine>,
    marks: Vec<(u32, u32, Rgb<u8>)>,
    omit: bool,
}
impl Band {
    fn new(page: &Page, image: &RgbImage, footer: bool) -> Option<Self> {
        let area = outer_band(page, image, footer)?;
        let items = page.text_items.iter().filter(|t| contains(&area, t));
        if items.clone().any(|t| t.rotation != 0.) || items.count() == 0 {
            return None;
        }
        let lines = lines(page, &area, &[]);
        if lines.is_empty() {
            return None;
        }
        // Matching text alone cannot distinguish a running footer from
        // successive plots with identical labels. Compare the remaining ink.
        let (sx, sy) = layout::scale(page, image);
        let mut marks = Vec::new();
        for (_, row) in image
            .enumerate_rows()
            .take((area.bottom * sy) as usize)
            .skip((area.top * sy) as usize)
        {
            for (x, y, p) in row {
                if layout::has_ink(&p.0)
                    && !lines.iter().flat_map(|l| &l.spans).any(|t| {
                        (t.x - 2. ..=t.x + t.width + 2.).contains(&(x as f32 / sx))
                            && (t.y - 2. ..=t.y + t.height + 2.).contains(&(y as f32 / sy))
                    })
                {
                    marks.push((x, y, *p));
                }
            }
        }
        let mut omit = false;
        if let [line] = lines.as_slice()
            && number(&line.text).is_some()
        {
            if !marks.is_empty() {
                return None;
            }
            omit = footer && page_number(page, line);
        }
        Some(Self {
            area,
            lines,
            marks,
            omit,
        })
    }

    fn repeats(&self, other: &Self, distance: usize) -> bool {
        let mut changed = false;
        if self.lines.len() != other.lines.len() || self.marks != other.marks {
            return false;
        }
        for (a, b) in self.lines.iter().zip(&other.lines) {
            if (a.bbox.y - b.bbox.y).abs() > 2.
                || (a.bbox.x - b.bbox.x).abs() > 8.
                || (a.dominant_font_size - b.dominant_font_size).abs() > 0.5
            {
                return false;
            }
            if a.text == b.text {
                continue;
            }
            if changed || a.spans.len() != b.spans.len() {
                return false;
            }
            for (s, t) in a.spans.iter().zip(&b.spans) {
                if s.text == t.text {
                    continue;
                }
                if changed
                    || (s.x - t.x).abs() > 8.
                    || !matches!((number(&s.text), number(&t.text)), (Some(i), Some(j)) if j.checked_sub(i) == Some(distance))
                {
                    return false;
                }
                changed = true;
            }
            if !changed {
                return false;
            }
        }
        changed || !matches!(self.lines.as_slice(), [line] if number(&line.text).is_some())
    }
}

pub struct Prepared {
    pub raster: RgbImage,
    excluded: Vec<RectF>,
    bands: [Option<Band>; 2],
}
impl Prepared {
    pub fn new(page: &Page, raster: RgbImage, excluded: Vec<RectF>) -> Self {
        let image = analysis_raster(page, &raster, &excluded);
        let bands = [false, true].map(|footer| Band::new(page, &image, footer));
        Self {
            raster,
            excluded,
            bands,
        }
    }

    pub fn compare(&mut self, next: &mut Self, distance: usize) {
        for (a, b) in self.bands.iter_mut().zip(&mut next.bands) {
            if let (Some(a), Some(b)) = (a, b)
                && a.repeats(b, distance)
            {
                a.omit = true;
                b.omit = true;
            }
        }
    }

    pub fn apply<'a>(&'a self, page: &'a Page) -> (Cow<'a, Page>, Cow<'a, RgbImage>) {
        let mut page = Cow::Borrowed(page);
        let mut excluded = self.excluded.clone();
        for band in self.bands.iter().flatten().filter(|b| b.omit) {
            page.to_mut()
                .text_items
                .retain(|t| !contains(&band.area, t));
            excluded.push(band.area);
        }
        let image = analysis_raster(&page, &self.raster, &excluded);
        (page, image)
    }
}
