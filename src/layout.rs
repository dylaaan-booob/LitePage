use liteparse::{
    stages::project_for_markdown,
    types::{Page, ProjectedLine},
};
use pdfium::RectF;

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

pub fn regions(
    page: &Page,
    source: &pdfium::Page,
    raster: &image::RgbImage,
) -> Result<Vec<Region>, Box<dyn std::error::Error>> {
    let area = viewport(page);
    let graphics = crate::figures::graphics(source, area)?;
    let shots = crate::figures::shots(page, area, &graphics, raster);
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
    Ok(ordered)
}
