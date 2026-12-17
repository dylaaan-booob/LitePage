use liteparse::types::{Page, ProjectedLine, TextItem};
use pdfium::RectF;
use std::{cell::OnceCell, collections::HashMap};

#[derive(PartialEq, Eq, Hash, Clone, Copy)]
pub enum Caption {
    Figure,
    Table,
}

struct Label<'a> {
    kind: Caption,
    prefix: &'a str,
    number: &'a str,
    punctuation: &'a str,
    standalone: bool,
}

fn parse(text: &str) -> Option<Label<'_>> {
    let mut words = text.split_whitespace();
    let prefix = words.next()?;
    let kind = match prefix.to_ascii_lowercase().as_str() {
        "figure" | "fig." | "fig" => Caption::Figure,
        "table" => Caption::Table,
        _ => return None,
    };
    let token = words.next()?;
    let number = token.strip_suffix([':', '.']).unwrap_or(token);
    if number.is_empty()
        || !(number.bytes().all(|c| c.is_ascii_digit())
            || number
                .chars()
                .all(|c| "IVXLCDM".contains(c.to_ascii_uppercase())))
    {
        return None;
    }
    Some(Label {
        kind,
        prefix,
        number,
        punctuation: &token[number.len()..],
        standalone: words.next().is_none(),
    })
}

pub fn caption_kind(text: &str) -> Option<Caption> {
    Some(parse(text)?.kind)
}

#[derive(PartialEq, Clone, Copy)]
struct Style<'a> {
    prefix: &'a str,
    punctuation: &'a str,
    size: Option<i32>,
    bold: bool,
}

fn style<'a>(label: &Label<'a>, item: &TextItem) -> Style<'a> {
    let prefix = item.style_pieces.first().unwrap_or(item);
    Style {
        prefix: label.prefix,
        punctuation: label.punctuation,
        size: prefix
            .font_height
            .or(prefix.font_size)
            .map(|size| (10. * size).round() as i32),
        bold: prefix.font_weight.is_some_and(|w| w >= 700)
            || prefix
                .font_name
                .as_ref()
                .is_some_and(|f| f.to_ascii_lowercase().contains("bold")),
    }
}

type Groups<'a> = HashMap<&'a str, Vec<Style<'a>>>;

// A feature discriminates only when exactly one of its values occurs in
// every numbered group. Mixed formats otherwise retain the local decision.
fn narrow<'a, T: Eq>(groups: &mut Groups<'a>, feature: impl Fn(&Style<'a>) -> T) {
    let Some(first) = groups.values().min_by_key(|g| g.len()) else {
        return;
    };
    let mut common = None;
    for value in first.iter().map(&feature) {
        if groups
            .values()
            .all(|g| g.iter().any(|s| feature(s) == value))
        {
            if common.as_ref().is_some_and(|other| *other != value) {
                return;
            }
            common = Some(value);
        }
    }
    if let Some(value) = common
        && groups.values().flatten().any(|s| feature(s) != value)
    {
        for group in groups.values_mut() {
            group.retain(|s| feature(s) == value);
        }
    }
}

pub struct Captions<'a> {
    pages: &'a [Page],
    figures: OnceCell<Groups<'a>>,
    tables: OnceCell<Groups<'a>>,
}

impl<'a> Captions<'a> {
    pub fn new(pages: &'a [Page]) -> Self {
        Self {
            pages,
            figures: OnceCell::new(),
            tables: OnceCell::new(),
        }
    }
    fn resolve(&self, label: &Label, item: &TextItem) -> bool {
        let cell = match label.kind {
            Caption::Figure => &self.figures,
            Caption::Table => &self.tables,
        };
        let groups = cell.get_or_init(|| {
            let mut groups = Groups::new();
            for item in self.pages.iter().flat_map(|p| &p.text_items) {
                if let Some(other) = parse(&item.text)
                    && other.kind == label.kind
                {
                    groups
                        .entry(other.number)
                        .or_default()
                        .push(style(&other, item));
                }
            }
            if groups.len() < 2 {
                return Groups::new();
            }
            let ambiguous: Vec<_> = groups
                .iter()
                .filter(|(_, g)| g.len() > 1)
                .map(|(&k, _)| k)
                .collect();
            narrow(&mut groups, |s| s.prefix);
            narrow(&mut groups, |s| s.punctuation);
            narrow(&mut groups, |s| s.size);
            narrow(&mut groups, |s| s.bold);
            groups.retain(|k, g| ambiguous.contains(k) && g.len() == 1);
            groups
        });
        groups
            .get(label.number)
            .is_some_and(|group| group[0] == style(label, item))
    }

    // Labels above the caption (e.g. panel names) may share its ink block.
    // A bare number on a continuation line is instead a prose reference.
    pub fn classify(&self, line: &ProjectedLine, block: &RectF, visual: &RectF) -> Option<Caption> {
        let label = parse(&line.text)?;
        let em = line.dominant_font_size;
        let starts_block = (line.bbox.y - block.top).abs() < 5.;
        if label.standalone {
            return (starts_block && block.bottom - block.top > em).then_some(label.kind);
        }
        let centered = (block.left + block.right - visual.left - visual.right).abs() < 2. * em
            && block.right - block.left < visual.right - visual.left - em;
        let aligned = (block.left - visual.left).abs() < em;
        if !label.punctuation.is_empty()
            || starts_block && (centered || aligned && self.resolve(&label, line.spans.first()?))
        {
            Some(label.kind)
        } else {
            None
        }
    }
}
