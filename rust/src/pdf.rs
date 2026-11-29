use crate::item::{Item, Kind, Status};
use crate::render::{due_note, Overview, TIME_HEADING};
use printpdf::{IndirectFontRef, Line, Mm, PdfDocument, PdfLayerReference, Point};
use std::fs::{self, File};
use std::io::{BufWriter, Cursor};
use std::path::{Path, PathBuf};

const MM_PER_PT: f32 = 0.352_778;
const LINE_SPACING: f32 = 1.45;
const MARGIN: f32 = 14.0;
const TITLE_SIZE: f32 = 17.0;
const HEADING_SIZE: f32 = 13.5;
const BODY_SIZE: f32 = 11.0;
const MARK_INDENT: f32 = 6.0;
const MARK_SIDE: f32 = 2.9;
const FALLBACK_FONTS: [&str; 4] = [
    "/System/Library/Fonts/Supplemental/Georgia.ttf",
    "/System/Library/Fonts/Supplemental/Arial.ttf",
    "/Library/Fonts/Arial Unicode.ttf",
    "/usr/share/fonts/truetype/dejavu/DejaVuSerif.ttf",
];

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Page {
    pub width: f32,
    pub height: f32,
}

pub fn page_named(name: &str) -> Page {
    match name.trim().to_lowercase().as_str() {
        "a4" => Page { width: 210.0, height: 297.0 },
        _ => Page { width: 148.0, height: 210.0 },
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Mark {
    Task,
    Done,
    Idea,
    Project,
}

fn mark_of(item: &Item) -> Mark {
    match (item.kind, item.status) {
        (Kind::Idea, _) => Mark::Idea,
        (_, Status::Open) if item.kind == Kind::Project => Mark::Project,
        (_, Status::Open) => Mark::Task,
        _ => Mark::Done,
    }
}

struct Block {
    text: String,
    size: f32,
    mark: Option<Mark>,
    space_before: f32,
}

fn entry(item: &Item) -> Block {
    let text = due_note(item).map_or(item.text.clone(), |note| format!("{}  ·  {note}", item.text));
    Block { text, size: BODY_SIZE, mark: Some(mark_of(item)), space_before: 1.2 }
}

fn blocks(overview: &Overview) -> Vec<Block> {
    let mut blocks = vec![Block { text: overview.title.clone(), size: TITLE_SIZE, mark: None, space_before: 0.0 }];
    for (area, items) in &overview.sections {
        blocks.push(Block { text: area.clone(), size: HEADING_SIZE, mark: None, space_before: 7.0 });
        blocks.extend(items.iter().map(|item| entry(item)));
    }
    if !overview.time.is_empty() {
        blocks.push(Block { text: TIME_HEADING.to_string(), size: HEADING_SIZE, mark: None, space_before: 7.0 });
        blocks.extend(overview.time.iter().map(|(area, span)| Block { text: format!("#{area}  ·  {span}"), size: BODY_SIZE, mark: None, space_before: 1.2 }));
    }
    blocks
}

#[derive(Debug, PartialEq)]
pub struct Placed {
    pub page: usize,
    pub x: f32,
    pub y: f32,
    pub size: f32,
    pub text: String,
    pub mark: Option<Mark>,
}

fn line_height(size: f32) -> f32 {
    size * MM_PER_PT * LINE_SPACING
}

pub fn wrap(text: &str, width: f32, measure: &dyn Fn(&str) -> f32) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for word in text.split_whitespace() {
        match lines.last_mut() {
            Some(line) if measure(&format!("{line} {word}")) <= width => {
                line.push(' ');
                line.push_str(word);
            }
            _ => lines.push(word.to_string()),
        }
    }
    lines
}

struct Pen {
    page: usize,
    y: f32,
}

impl Pen {
    fn advance(&mut self, height: f32, page: Page) {
        self.y -= height;
        if self.y < MARGIN {
            self.page += 1;
            self.y = page.height - MARGIN - height;
        }
    }
}

fn place(block: &Block, page: Page, cursor: &mut Pen, measure: &dyn Fn(&str, f32) -> f32) -> Vec<Placed> {
    let indent = if block.mark.is_some() { MARK_INDENT } else { 0.0 };
    let width = page.width - 2.0 * MARGIN - indent;
    let lines = wrap(&block.text, width, &|text| measure(text, block.size));
    cursor.y -= block.space_before;
    let mut placed = Vec::new();
    for (index, text) in lines.into_iter().enumerate() {
        cursor.advance(line_height(block.size), page);
        let mark = block.mark.filter(|_| index == 0);
        placed.push(Placed { page: cursor.page, x: MARGIN + indent, y: cursor.y, size: block.size, text, mark });
    }
    placed
}

fn layout(blocks: &[Block], page: Page, measure: &dyn Fn(&str, f32) -> f32) -> Vec<Placed> {
    let mut cursor = Pen { page: 0, y: page.height - MARGIN };
    blocks.iter().flat_map(|block| place(block, page, &mut cursor, measure)).collect()
}

pub fn font_path(configured: &str) -> Result<PathBuf, String> {
    let candidates = std::iter::once(configured.trim()).chain(FALLBACK_FONTS).filter(|path| !path.is_empty());
    candidates
        .map(crate::store::expand_home)
        .find(|path| path.is_file())
        .ok_or_else(|| format!("no usable .ttf font; set the PDF font in the workflow configuration (tried {configured:?})"))
}

fn text_width(face: &ttf_parser::Face, text: &str, size: f32) -> f32 {
    let units: u32 = text.chars().map(|c| glyph_advance(face, c)).sum();
    units as f32 / face.units_per_em() as f32 * size * MM_PER_PT
}

fn glyph_advance(face: &ttf_parser::Face, c: char) -> u32 {
    let advance = face.glyph_index(c).and_then(|glyph| face.glyph_hor_advance(glyph));
    u32::from(advance.unwrap_or(face.units_per_em() / 2))
}

fn stroke(layer: &PdfLayerReference, points: &[(f32, f32)], closed: bool) {
    let points = points.iter().map(|&(x, y)| (Point::new(Mm(x), Mm(y)), false)).collect();
    layer.add_line(Line { points, is_closed: closed });
}

fn draw_mark(layer: &PdfLayerReference, mark: Mark, x: f32, y: f32) {
    let (left, right, top) = (x - MARK_INDENT + 0.6, x - MARK_INDENT + 0.6 + MARK_SIDE, y + MARK_SIDE);
    let square = [(left, y), (right, y), (right, top), (left, top)];
    match mark {
        Mark::Task => stroke(layer, &square, true),
        Mark::Done => {
            stroke(layer, &square, true);
            stroke(layer, &[(left, y), (right, top)], false);
            stroke(layer, &[(left, top), (right, y)], false);
        }
        Mark::Idea => stroke(layer, &[(left, y + MARK_SIDE / 2.0), (right, y + MARK_SIDE / 2.0)], false),
        Mark::Project => stroke(layer, &[(left, y), (right, y + MARK_SIDE / 2.0), (left, top)], true),
    }
}

fn draw(layer: &PdfLayerReference, placed: &Placed, font: &IndirectFontRef) {
    layer.use_text(placed.text.as_str(), placed.size, Mm(placed.x), Mm(placed.y), font);
    if let Some(mark) = placed.mark {
        draw_mark(layer, mark, placed.x, placed.y);
    }
}

pub fn write(overview: &Overview, page: Page, font: &Path, target: &Path) -> Result<(), String> {
    let describe = |error: String| format!("{}: {error}", target.display());
    let bytes = fs::read(font).map_err(|error| format!("{}: {error}", font.display()))?;
    let face = ttf_parser::Face::parse(&bytes, 0).map_err(|error| format!("{}: {error}", font.display()))?;
    let placed = layout(&blocks(overview), page, &|text, size| text_width(&face, text, size));
    let (doc, first_page, first_layer) = PdfDocument::new(overview.title.as_str(), Mm(page.width), Mm(page.height), "text");
    let font = doc.add_external_font(Cursor::new(&bytes)).map_err(|error| describe(error.to_string()))?;
    let mut layers = vec![doc.get_page(first_page).get_layer(first_layer)];
    for line in &placed {
        while layers.len() <= line.page {
            let (index, layer) = doc.add_page(Mm(page.width), Mm(page.height), "text");
            layers.push(doc.get_page(index).get_layer(layer));
        }
        layers[line.page].set_outline_thickness(0.7);
        draw(&layers[line.page], line, &font);
    }
    let file = File::create(target).map_err(|error| describe(error.to_string()))?;
    doc.save(&mut BufWriter::new(file)).map_err(|error| describe(error.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn by_chars(text: &str) -> f32 {
        text.chars().count() as f32
    }

    fn body(text: &str, mark: Option<Mark>) -> Block {
        Block { text: text.into(), size: BODY_SIZE, mark, space_before: 0.0 }
    }

    #[test]
    fn wraps_words_greedily() {
        for (text, width, expected) in [
            ("aa bb cc", 5.0, vec!["aa bb", "cc"]),
            ("aa bb cc", 20.0, vec!["aa bb cc"]),
            ("toolongword x", 3.0, vec!["toolongword", "x"]),
            ("", 3.0, vec![]),
        ] {
            assert_eq!(wrap(text, width, &by_chars), expected, "wrap should break {text:?} at width {width}");
        }
    }

    #[test]
    fn picks_page_sizes() {
        assert_eq!(page_named("A4"), Page { width: 210.0, height: 297.0 }, "page_named should know A4");
        assert_eq!(page_named(""), Page { width: 148.0, height: 210.0 }, "page_named should default to A5");
    }

    #[test]
    fn marks_only_the_first_line_and_indents_entries() {
        let page = page_named("a5");
        let long = vec!["word"; 60].join(" ");
        let placed = layout(&[body(&long, Some(Mark::Task))], page, &|text, _| by_chars(text));
        let marks: Vec<bool> = placed.iter().map(|line| line.mark.is_some()).collect();
        assert_eq!(marks, [true, false, false], "layout should mark only an entry's first line");
        assert!(placed.iter().all(|line| line.x == MARGIN + MARK_INDENT), "layout should indent every entry line");
    }

    #[test]
    fn flows_onto_new_pages_inside_the_margins() {
        let page = page_named("a5");
        let blocks: Vec<Block> = (0..80).map(|_| body("line", None)).collect();
        let placed = layout(&blocks, page, &|text, _| by_chars(text));
        let last = placed.last().unwrap();
        assert_eq!(last.page, 2, "layout should spill 80 lines onto a third A5 page");
        assert!(placed.iter().all(|line| line.y >= MARGIN && line.y <= page.height - MARGIN), "layout should keep lines inside the margins");
    }

    #[test]
    fn maps_items_to_marks() {
        use crate::item::fixtures::{day, task};
        let mut item = task("a", &["home"], "2026-11-01");
        assert_eq!(mark_of(&item), Mark::Task, "an open task should get a box");
        item.kind = Kind::Project;
        assert_eq!(mark_of(&item), Mark::Project, "an open project should get a triangle");
        item.toggle_done(day("2026-11-29"));
        assert_eq!(mark_of(&item), Mark::Done, "a done item should get a crossed box");
        item.kind = Kind::Idea;
        assert_eq!(mark_of(&item), Mark::Idea, "an idea should get a dash");
    }
}
