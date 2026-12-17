use crate::captions::{Caption, Captions, caption_kind};
use crate::layout::{contains, has_ink, scale};
use image::RgbImage;
use liteparse::types::{Page, ProjectedLine};
use pdfium::{Matrix, PageObject, PageObjectKind, RectF};

fn intersect(a: RectF, b: RectF) -> Option<RectF> {
    let r = RectF {
        left: a.left.max(b.left),
        right: a.right.min(b.right),
        top: a.top.max(b.top),
        bottom: a.bottom.min(b.bottom),
    };
    (r.left < r.right && r.top < r.bottom).then_some(r)
}

// PDFium supplies bounds and clip paths in the parent Form's coordinates.
// Use the enclosing box of a clip as a conservative limit, even for curves.
fn bounds(
    source: &pdfium::Page,
    view: &RectF,
    m: Matrix,
    points: impl Iterator<Item = (f32, f32)>,
) -> RectF {
    let mut r = RectF {
        left: f32::INFINITY,
        right: f32::NEG_INFINITY,
        bottom: f32::INFINITY,
        top: f32::NEG_INFINITY,
    };
    for (x, y) in points {
        let (u, v) = (m.a * x + m.c * y + m.e, m.b * x + m.d * y + m.f);
        r.left = r.left.min(u);
        r.right = r.right.max(u);
        r.bottom = r.bottom.min(v);
        r.top = r.top.max(v);
    }
    source.bounds_to_viewport(view, &r)
}

fn collect(
    source: &pdfium::Page,
    view: &RectF,
    obj: PageObject,
    m: Matrix,
    mut clip: RectF,
    out: &mut Vec<RectF>,
) {
    use PageObjectKind::*;
    if !matches!(obj.kind(), Image | Path | Form) {
        return;
    }
    if obj.kind() == Path
        && let Some(mode) = obj.path_draw_mode()
        && (!mode.stroked || obj.stroke_color().is_some_and(|c| c.a == 0))
        && (!mode.filled
            || obj
                .fill_color()
                .is_some_and(|c| c.a == 0 || (c.r, c.g, c.b) == (255, 255, 255)))
    {
        return;
    }
    for path in obj.clip_paths().unwrap_or_default() {
        if path.is_empty() || path.iter().any(|s| s.point.is_none()) {
            continue;
        }
        let limit = bounds(source, view, m, path.iter().filter_map(|s| s.point));
        let Some(r) = intersect(clip, limit) else {
            return;
        };
        clip = r;
    }
    if obj.kind() == Form {
        let Some(c) = obj.matrix() else { return };
        let child = Matrix {
            a: m.a * c.a + m.c * c.b,
            b: m.b * c.a + m.d * c.b,
            c: m.a * c.c + m.c * c.d,
            d: m.b * c.c + m.d * c.d,
            e: m.a * c.e + m.c * c.f + m.e,
            f: m.b * c.e + m.d * c.f + m.f,
        };
        for i in 0..obj.form_object_count().unwrap_or_default() {
            if let Some(o) = obj.form_object(i) {
                collect(source, view, o, child, clip, out)
            }
        }
    } else if let Some(b) = obj.bounds() {
        let points = [
            (b.left, b.top),
            (b.left, b.bottom),
            (b.right, b.top),
            (b.right, b.bottom),
        ];
        if let Some(r) = intersect(clip, bounds(source, view, m, points.into_iter())) {
            out.push(r)
        }
    }
}

pub fn graphics(
    source: &pdfium::Page,
    area: RectF,
) -> Result<Vec<RectF>, Box<dyn std::error::Error>> {
    let view = source.view_box().ok_or("missing PDF page box")?;
    let identity = Matrix {
        a: 1.,
        d: 1.,
        ..Default::default()
    };
    let mut out = vec![];
    for i in 0..source.object_count() {
        if let Some(obj) = source.object(i) {
            collect(source, &view, obj, identity, area, &mut out)
        }
    }
    Ok(out)
}

// Whitespace separates blocks. Use actual ink to keep labels outside
// object bounds and to avoid cutting through the last line of a caption.
fn blocks(page: &Page, area: RectF, raster: &RgbImage) -> Vec<RectF> {
    let (sx, sy) = scale(page, raster);
    let mut blocks: Vec<RectF> = vec![];
    for y in (area.top * sy).round() as u32..(area.bottom * sy).round() as u32 {
        let mut ink = ((area.left * sx).round() as u32..(area.right * sx).round() as u32)
            .filter(|&x| has_ink(&raster.get_pixel(x, y).0));
        let Some(first) = ink.next() else { continue };
        let last = ink.next_back().unwrap_or(first);
        let row = RectF {
            left: first as f32 / sx,
            right: (last + 1) as f32 / sx,
            top: y as f32 / sy,
            bottom: (y + 1) as f32 / sy,
        };
        if let Some(b) = blocks.last_mut().filter(|b| row.top - b.bottom < 7.) {
            b.left = b.left.min(row.left);
            b.right = b.right.max(row.right);
            b.bottom = row.bottom;
        } else {
            blocks.push(row)
        }
    }
    blocks
}

pub fn shots(
    page: &Page,
    area: RectF,
    graphics: &[RectF],
    raster: &RgbImage,
    lines: &[ProjectedLine],
    captions: &Captions,
) -> Vec<RectF> {
    let mut blocks: Vec<RectF> = vec![];
    let first = |b: &RectF| {
        lines
            .iter()
            .find(|l| l.bbox.y >= b.top - 5. && l.bbox.y < b.top + 5.)
    };
    for b in self::blocks(page, area, raster) {
        if let Some(prev) = blocks.last_mut()
            && let Some(label) = first(prev)
            && label.text.split_whitespace().count() == 2
            && caption_kind(&label.text).is_some()
            && b.top - prev.bottom < 1.5 * label.dominant_font_size
            && (b.left + b.right - prev.left - prev.right).abs() < 3. * label.dominant_font_size
            && first(&b).is_some()
        {
            *prev = union(*prev, b);
        } else {
            blocks.push(b)
        }
    }
    let mut shots: Vec<RectF> = vec![];
    let mut table_title = None;
    let mut captioned = false;
    let mut panel_start = None;
    for (i, &b) in blocks.iter().enumerate() {
        let marks: Vec<_> = graphics.iter().filter_map(|r| intersect(*r, b)).collect();
        let rules = marks
            .iter()
            .filter(|r| r.bottom - r.top < 3. && r.right - r.left > (b.right - b.left) * 0.45)
            .count();
        let visual = marks
            .iter()
            .any(|r| r.bottom - r.top > 15. && r.right - r.left > 15.)
            || marks.len() >= 12
            || rules >= 2;
        let caption_at = |b: &RectF, visual: &RectF| {
            let line = lines
                .iter()
                .filter(|l| l.bbox.y >= b.top - 5. && l.bbox.y < b.bottom && l.bbox.y < b.top + 28.)
                .find(|l| caption_kind(&l.text).is_some())?;
            // A wrapped sentence can put a punctuated reference at the
            // left margin. Panel names above a caption may differ in style.
            if let Some(start) = first(b)
                && start.bbox.y < line.bbox.y
                && (start.bbox.x - line.bbox.x).abs() < line.dominant_font_size
                && (start.dominant_font_size - line.dominant_font_size).abs() < 0.5
                && !start.text.starts_with('(')
            {
                return None;
            }
            captions.classify(line, b, visual)
        };
        let adjacent = shots.last().filter(|p| b.top - p.bottom < 42.);
        let caption = caption_at(&b, adjacent.or_else(|| blocks.get(i + 1)).unwrap_or(&b));
        // Some publishers put a table caption below the last row.
        let below = blocks.get(i + 1).is_some_and(|next| {
            next.top - b.bottom < 42. && caption_at(next, &b) == Some(Caption::Table)
        });
        let title = table_title
            .take()
            .filter(|t: &RectF| b.top - t.bottom < 42.);
        // For a borderless table, require a title and repeated gaps between cells.
        let tabular = (below || title.is_some() || caption == Some(Caption::Table))
            && lines
                .iter()
                .filter(|line| {
                    line.bbox.y >= b.top - 5.
                        && line.bbox.y < b.bottom
                        && line.spans.windows(2).any(|pair| {
                            pair[1].x - pair[0].x - pair[0].width > line.dominant_font_size
                        })
                })
                .count()
                >= 2;
        let previous = panel_start.take();
        if let Some(prev) = shots.last_mut().filter(|prev| {
            b.top - prev.bottom < 42.
                && (caption.is_some() && (!captioned || visual || tabular)
                    || b.bottom - b.top < 10.
                        && !first(&b).is_some_and(|l| caption_kind(&l.text).is_some())
                        && (b.top - prev.bottom < 12.
                            || lines
                                .iter()
                                .any(|l| (l.bbox.y - b.top).abs() < 6. && l.text.starts_with('('))))
        }) {
            *prev = union(*prev, b);
            captioned |= caption.is_some();
            if caption == Some(Caption::Figure)
                && let Some(start) = previous
            {
                let plate = shots.drain(start..).reduce(union).unwrap();
                shots.push(plate);
            }
        } else if visual
            || tabular
            || !page.text_items.iter().any(|item| {
                contains(
                    &RectF {
                        top: b.top,
                        bottom: b.bottom,
                        ..area
                    },
                    item,
                )
            })
        {
            if visual && title.is_none() && caption.is_none() {
                panel_start = Some(
                    previous
                        .filter(|_| {
                            shots.last().is_some_and(|prev| {
                                b.top - prev.bottom < 42.
                                    && (b.left + b.right - prev.left - prev.right).abs()
                                        < 0.1 * (b.right - b.left)
                            })
                        })
                        .unwrap_or(shots.len()),
                );
            }
            captioned = title.is_some() || caption.is_some();
            shots.push(title.map_or(b, |t| union(t, b)));
        } else if caption == Some(Caption::Table) {
            table_title = Some(b);
        }
    }
    for r in &mut shots {
        r.left = (r.left - 2.).max(area.left);
        r.right = (r.right + 2.).min(area.right);
        r.top = (r.top - 2.).max(area.top);
        r.bottom = (r.bottom + 2.).min(area.bottom);
    }
    shots
}

pub fn union(a: RectF, b: RectF) -> RectF {
    RectF {
        left: a.left.min(b.left),
        right: a.right.max(b.right),
        top: a.top.min(b.top),
        bottom: a.bottom.max(b.bottom),
    }
}
