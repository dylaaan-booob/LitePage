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

pub fn regions(
    page: &Page,
    source: &pdfium::Page,
) -> Result<Vec<Region>, Box<dyn std::error::Error>> {
    let view = source.view_box().ok_or("missing PDF page box")?;
    let area = viewport(page);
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
    crate::equations::append(page, &area, &mut shots);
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
