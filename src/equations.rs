use liteparse::types::{GraphicPrimitive, Page, ProjectedLine};
use pdfium::RectF;

/// Separate displays from flowing text by vertical whitespace. Group the
/// fragments first so that scripts, fraction parts and numbers stay together.
pub fn append(page: &Page, area: &RectF, rows: &mut [ProjectedLine], shots: &mut Vec<RectF>) {
    // A partial figure crop can already contain the algorithm heading.
    rows.sort_by(|a, b| a.bbox.y.total_cmp(&b.bbox.y));
    let mut heights: Vec<_> = rows.iter().map(|r| r.bbox.height).collect();
    if heights.is_empty() {
        return;
    }
    let mid = heights.len() / 2;
    let median_line_height = *heights.select_nth_unstable_by(mid, f32::total_cmp).1;
    let mut rules: Vec<_> = page
        .graphics
        .iter()
        .filter_map(|g| {
            if let GraphicPrimitive::Stroke { x1, x2, y1, y2, .. } = *g
                && (y1 - y2).abs() < 1.
                && x1.min(x2) >= area.left
                && x1.max(x2) <= area.right
                && y1 >= area.top
                && y1 <= area.bottom
            {
                Some((y1, (x1 - x2).abs()))
            } else {
                None
            }
        })
        .collect();
    rules.sort_by(|a, b| a.0.total_cmp(&b.0));
    // A ruled algorithm has a title between the upper rules and a body
    // ending at the next matching rule. Short fraction bars don't delimit it.
    for row in rows.iter() {
        if !row.text.starts_with("Algorithm ") {
            continue;
        }
        let wide: Vec<_> = rules
            .iter()
            .filter(|(_, w)| *w > 0.5 * (area.right - area.left))
            .map(|&(y, _)| y)
            .collect();
        if let Some(frame) = wide.windows(3).find(|ys| {
            ys[0] <= row.bbox.y
                && row.bbox.y - ys[0] < median_line_height
                && ys[1] > row.bbox.y
                && ys[1] - ys[0] < 6. * median_line_height
        }) {
            let mut algorithm = RectF {
                left: area.left,
                right: area.right,
                top: (frame[0] - 0.2 * median_line_height).max(area.top),
                bottom: (frame[2] + 0.2 * median_line_height).min(area.bottom),
            };
            shots.retain(|s| {
                if s.top >= algorithm.bottom || s.bottom <= algorithm.top {
                    return true;
                }
                algorithm.top = algorithm.top.min(s.top);
                algorithm.bottom = algorithm.bottom.max(s.bottom);
                false
            });
            shots.push(algorithm);
        }
    }
    let mut rest = &rows[..];
    let mut displays: Vec<RectF> = vec![];
    while let Some(first) = rest.first() {
        let mut bottom = first.bbox.y + first.bbox.height;
        let mut n = 1;
        while n < rest.len() && rest[n].bbox.y <= bottom + 0.45 * median_line_height {
            bottom = bottom.max(rest[n].bbox.y + rest[n].bbox.height);
            n += 1;
        }
        let block = &rest[..n];
        rest = &rest[n..];
        let bars = rules
            .iter()
            .filter(|&&(y, w)| {
                y >= first.bbox.y && y <= bottom && w < 0.4 * (area.right - area.left)
            })
            .count();
        if !display(block, bars) {
            continue;
        }
        let top = (first.bbox.y - 0.2 * median_line_height).max(area.top);
        let bottom = (bottom + 0.2 * median_line_height).min(area.bottom);
        if shots.iter().any(|s| s.top <= top && s.bottom >= bottom) {
            continue;
        }
        if let Some(prev) = displays.last_mut()
            && top - prev.bottom < median_line_height
            && !shots.iter().any(|s| s.top < top && s.bottom > prev.bottom)
            && !rows
                .iter()
                .any(|r| r.bbox.y >= prev.bottom && r.bbox.y < top)
        {
            prev.bottom = bottom;
        } else {
            displays.push(RectF {
                left: area.left,
                right: area.right,
                top,
                bottom,
            });
        }
    }
    shots.extend(displays);
}

fn display(block: &[ProjectedLine], bars: usize) -> bool {
    let mut words = 0;
    let mut operators = 0;
    for line in block {
        words += line
            .text
            .split(|c: char| !c.is_alphabetic())
            .filter(|s| s.chars().count() >= 4)
            .count();
        operators += line
            .text
            .matches(['=', '+', '∑', '∈', '∼', '≤', '≥', '∇', '∫', '→', '≈'])
            .count();
    }
    (operators > 0 && words <= operators + usize::from(bars > 0)) || (bars >= 3 && operators >= 3)
}
