use image::RgbImage;
use liteparse::{
    stages::project_for_markdown,
    types::{Page, ProjectedLine},
};
use pdfium::{PageObjectKind, RectF};

/// All bounds use the displayed page, in points from the top left.
pub enum Region {
    Text(ProjectedLine),
    Screenshot(RectF),
}

pub fn viewport(page: &Page) -> RectF {
    RectF {
        left: 0.,
        top: 0.,
        right: page.page_width,
        bottom: page.page_height,
    }
}

fn contains(area: &RectF, x: f32, y: f32) -> bool {
    x >= area.left && x < area.right && y >= area.top && y < area.bottom
}

/// Project only this part of the page. Half-open boundaries assign each
/// native item to one column or band. Screenshots own their text first.
pub fn lines(page: &Page, area: &RectF, shots: &[RectF]) -> Vec<ProjectedLine> {
    let mut local = page.clone();
    local.text_items.retain(|item| {
        let x = item.x + item.width / 2.;
        let y = item.y + item.height / 2.;
        contains(area, x, y) && !shots.iter().any(|shot| contains(shot, x, y))
    });
    project_for_markdown(vec![local]).remove(0).projected_lines
}

/// A column gap recurs across the paper, even on pages dominated by figures.
/// Count native word boxes along the horizontal axis in relative page units.
pub fn gutter(pages: &[Page]) -> Option<f32> {
    let mut profile = [0usize; 601];
    for page in pages {
        let index = |x: f32| ((x * 600. / page.page_width).round() as usize).min(600);
        for item in &page.text_items {
            for n in &mut profile[index(item.x)..=index(item.x + item.width)] {
                *n += 1;
            }
        }
    }
    let flank = |range: std::ops::Range<usize>| profile[range].iter().sum::<usize>() / 60;
    let density = flank(180..240).min(flank(360..420));
    let mut start = 240;
    let mut widest = 0;
    let mut middle = None;
    for (i, &n) in profile.iter().enumerate().take(360).skip(240) {
        if n * 3 >= density {
            start = i + 1;
        } else if i + 1 - start > widest {
            widest = i + 1 - start;
            if widest >= 8 {
                middle = Some((start + i) as f32 / 1200.);
            }
        }
    }
    middle
}

/// Separate bands only across horizontal whitespace. Join neighbouring
/// blocks of the same kind before reading either column.
fn areas(page: &Page, raster: &RgbImage, gutter: Option<f32>) -> Vec<RectF> {
    let view = viewport(page);
    let Some(mid) = gutter else { return vec![view] };
    let x = mid * view.right;
    let scale = raster.height() as f32 / view.bottom;
    let center = (mid * raster.width() as f32) as usize;
    let mut bands: Vec<(RectF, bool)> = vec![];
    let mut end = 0;
    let stride = raster.width() as usize * 3;
    for (y, row) in raster.as_raw().chunks_exact(stride).enumerate() {
        if !row.iter().any(|v| *v < 245) {
            continue;
        }
        if bands.is_empty() || (y - end) as f32 > 9. * scale {
            let top = if let Some((prev, _)) = bands.last_mut() {
                prev.bottom = (y + end) as f32 / (2. * scale);
                prev.bottom
            } else {
                0.
            };
            bands.push((RectF { top, ..view }, false));
        }
        let from = center.saturating_sub(3) * 3;
        let to = ((center + 4) * 3).min(row.len());
        bands.last_mut().unwrap().1 |= row[from..to].iter().any(|v| *v < 245);
        end = y + 1;
    }
    let mut result = vec![];
    let mut it = bands.into_iter().peekable();
    while let Some((mut area, across)) = it.next() {
        while let Some((next, _)) = it.next_if(|(_, kind)| *kind == across) {
            area.bottom = next.bottom;
        }
        if across {
            result.push(area)
        } else {
            result.push(RectF { right: x, ..area });
            result.push(RectF { left: x, ..area });
        }
    }
    result
}

// Extended uninterrupted ink often marks a plot or table. Leave short,
// separated lines (e.g. title and author blocks) to normal text projection.
fn continuous_ink(area: RectF, raster: &RgbImage, height: f32) -> bool {
    let scale = raster.height() as f32 / height;
    let mut run = 0;
    let stride = raster.width() as usize * 3;
    raster
        .as_raw()
        .chunks_exact(stride)
        .take((area.bottom * scale) as usize)
        .skip((area.top * scale) as usize)
        .any(|row| {
            run = if row.iter().any(|v| *v < 245) {
                run + 1
            } else {
                0
            };
            run as f32 > 20. * scale
        })
}

pub fn regions(
    page: &Page,
    source: &pdfium::Page,
    raster: &RgbImage,
    gutter: Option<f32>,
) -> Result<Vec<Region>, Box<dyn std::error::Error>> {
    let view = source.view_box().ok_or("missing PDF page box")?;
    let mut output = vec![];
    for area in areas(page, raster, gutter) {
        if area.right - area.left == page.page_width
            && gutter.is_some()
            && continuous_ink(area, raster, page.page_height)
        {
            output.push(Region::Screenshot(area));
            continue;
        }
        let mut shots = vec![];
        for i in 0..source.object_count() {
            let Some(object) = source.object(i) else {
                continue;
            };
            if object.kind() != PageObjectKind::Image {
                continue;
            }
            let Some(bounds) = object.bounds() else {
                continue;
            };
            let mut rect = source.bounds_to_viewport(&view, &bounds);
            rect.left = rect.left.max(area.left);
            rect.top = rect.top.max(area.top);
            rect.right = rect.right.min(area.right);
            rect.bottom = rect.bottom.min(area.bottom);
            if rect.left < rect.right && rect.top < rect.bottom {
                shots.push(rect)
            }
        }
        let mut ordered: Vec<_> = lines(page, &area, &shots)
            .into_iter()
            .map(Region::Text)
            .chain(shots.into_iter().map(Region::Screenshot))
            .collect();
        let top = |region: &Region| match region {
            Region::Text(line) => line.bbox.y,
            Region::Screenshot(rect) => rect.top,
        };
        ordered.sort_by(|a, b| top(a).total_cmp(&top(b)));
        output.extend(ordered);
    }
    Ok(output)
}
