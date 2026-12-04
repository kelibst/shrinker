//! Documents: Markdown → Word (.docx), all in Rust (pulldown-cmark reads, docx-rs writes).
//! Headings, bold/italic/strike, code, links, lists (nested, numbered), quotes, tables,
//! task lists, rules and local images come across; raw HTML is dropped.

use docx_rs::*;
use pulldown_cmark::{Event, HeadingLevel, Options, Parser, Tag, TagEnd};
use std::path::{Path, PathBuf};

const BODY_FONT: &str = "Calibri";
const CODE_FONT: &str = "Consolas";
const HEADING_COLOR: &str = "1F3864";
const LINK_COLOR: &str = "0563C1";
// Numbering ids. docx-rs always writes its own decimal list as id 1, so ours start well clear of it.
const BULLETS: usize = 101;
const NUMBERS: usize = 102;
/// Widest an image may be: A4/Letter text width, about 6.3 inches, in EMU.
const MAX_IMAGE_EMU: u32 = 5_760_000;

struct ListCtx {
    num_id: usize,
}

#[derive(Default)]
struct Inline {
    bold: u32,
    italic: u32,
    strike: u32,
    link: Option<(String, Vec<Run>)>,
    image: Option<(String, String)>, // (url, alt text so far)
}

struct Writer<'a> {
    docx: Docx,
    base_dir: Option<&'a Path>,
    para: Option<Paragraph>,
    para_has_content: bool,
    inline: Inline,
    heading: Option<usize>,
    quote_depth: usize,
    lists: Vec<ListCtx>,
    next_num_id: usize,
    code: Option<String>,
    // table being built: rows of cells of paragraphs
    table: Option<Vec<(bool, Vec<Vec<Paragraph>>)>>,
    in_head: bool,
    cell: Option<Vec<Paragraph>>,
}

fn half_points(pt: usize) -> usize {
    pt * 2
}

fn styles(docx: Docx) -> Docx {
    let sizes = [20, 16, 14, 12, 11, 11];
    let mut d = docx
        .default_fonts(RunFonts::new().ascii(BODY_FONT).hi_ansi(BODY_FONT).cs(BODY_FONT).east_asia(BODY_FONT))
        .default_size(half_points(11))
        .default_line_spacing(LineSpacing::new().after(120).line(276).line_rule(LineSpacingType::Auto));
    for (i, pt) in sizes.iter().enumerate() {
        let mut s = Style::new(format!("Heading{}", i + 1), StyleType::Paragraph)
            .name(format!("heading {}", i + 1))
            .based_on("Normal")
            .next("Normal")
            .q_format(true)
            .size(half_points(*pt))
            .color(HEADING_COLOR)
            .bold()
            .outline_lvl(i)
            .line_spacing(LineSpacing::new().before(if i == 0 { 360 } else { 240 }).after(80));
        if i == 5 {
            s = s.italic();
        }
        d = d.add_style(s);
    }
    d.add_style(
        Style::new("Code", StyleType::Paragraph)
            .name("Code")
            .based_on("Normal")
            .fonts(RunFonts::new().ascii(CODE_FONT).hi_ansi(CODE_FONT).cs(CODE_FONT))
            .size(19)
            .line_spacing(LineSpacing::new().before(0).after(0).line(240).line_rule(LineSpacingType::Auto)),
    )
    .add_style(
        Style::new("Quote", StyleType::Paragraph)
            .name("Quote")
            .based_on("Normal")
            .italic()
            .color("404040"),
    )
    .add_style(Style::new("Hyperlink", StyleType::Character).name("Hyperlink").color(LINK_COLOR).underline("single"))
}

fn numbering(docx: Docx) -> Docx {
    let mut bullets = AbstractNumbering::new(BULLETS);
    let mut numbers = AbstractNumbering::new(NUMBERS);
    for lvl in 0..9 {
        let indent = 720 * (lvl as i32 + 1);
        let glyph = ["•", "◦", "▪"][lvl % 3];
        bullets = bullets.add_level(
            Level::new(lvl, Start::new(1), NumberFormat::new("bullet"), LevelText::new(glyph), LevelJc::new("left"))
                .indent(Some(indent), Some(SpecialIndentType::Hanging(360)), None, None),
        );
        let fmt = ["decimal", "lowerLetter", "lowerRoman"][lvl % 3];
        numbers = numbers.add_level(
            Level::new(lvl, Start::new(1), NumberFormat::new(fmt), LevelText::new(format!("%{}.", lvl + 1)), LevelJc::new("left"))
                .indent(Some(indent), Some(SpecialIndentType::Hanging(360)), None, None),
        );
    }
    docx.add_abstract_numbering(bullets).add_abstract_numbering(numbers).add_numbering(Numbering::new(BULLETS, BULLETS))
}

/// Read an image's pixel size from its header (PNG, JPEG, GIF), so it can be scaled to the page.
fn image_px(buf: &[u8]) -> Option<(u32, u32)> {
    if buf.starts_with(&[0x89, b'P', b'N', b'G']) && buf.len() > 24 {
        let r = |i: usize| u32::from_be_bytes([buf[i], buf[i + 1], buf[i + 2], buf[i + 3]]);
        return Some((r(16), r(20)));
    }
    if buf.starts_with(b"GIF8") && buf.len() > 10 {
        return Some((u16::from_le_bytes([buf[6], buf[7]]) as u32, u16::from_le_bytes([buf[8], buf[9]]) as u32));
    }
    if buf.starts_with(&[0xFF, 0xD8]) {
        let mut i = 2;
        while i + 9 < buf.len() {
            if buf[i] != 0xFF {
                i += 1;
                continue;
            }
            let marker = buf[i + 1];
            let len = u16::from_be_bytes([buf[i + 2], buf[i + 3]]) as usize;
            // SOF0..SOF15 except DHT (C4), JPG (C8) and DAC (CC) carry the frame size
            if (0xC0..=0xCF).contains(&marker) && !matches!(marker, 0xC4 | 0xC8 | 0xCC) {
                let h = u16::from_be_bytes([buf[i + 5], buf[i + 6]]) as u32;
                let w = u16::from_be_bytes([buf[i + 7], buf[i + 8]]) as u32;
                return Some((w, h));
            }
            i += 2 + len;
        }
    }
    None
}

impl<'a> Writer<'a> {
    fn new(base_dir: Option<&'a Path>) -> Self {
        Writer {
            docx: numbering(styles(Docx::new())),
            base_dir,
            para: None,
            para_has_content: false,
            inline: Inline::default(),
            heading: None,
            quote_depth: 0,
            lists: vec![],
            next_num_id: 110,
            code: None,
            table: None,
            in_head: false,
            cell: None,
        }
    }

    /// A fresh paragraph that fits where we are: in a quote, a list item or a table cell.
    fn begin_para(&mut self) {
        self.flush_para();
        let mut p = Paragraph::new();
        if self.quote_depth > 0 {
            p = p.style("Quote").indent(Some(567 * self.quote_depth as i32), None, None, None);
        }
        if !self.lists.is_empty() {
            // continuation paragraph inside a list item: line up with the item text
            p = p.indent(Some(720 * self.lists.len() as i32), None, None, None);
        }
        self.para = Some(p);
        self.para_has_content = false;
    }

    fn flush_para(&mut self) {
        if let Some(p) = self.para.take() {
            self.push_block(p);
        }
        self.para_has_content = false;
    }

    fn push_block(&mut self, p: Paragraph) {
        if let Some(cell) = self.cell.as_mut() {
            cell.push(p);
        } else {
            self.docx = std::mem::take(&mut self.docx).add_paragraph(p);
        }
    }

    fn run(&self, text: &str) -> Run {
        let mut r = Run::new().add_text(text);
        if self.inline.bold > 0 || self.in_head {
            r = r.bold();
        }
        if self.inline.italic > 0 {
            r = r.italic();
        }
        if self.inline.strike > 0 {
            r = r.strike();
        }
        r
    }

    fn add_run(&mut self, run: Run) {
        if let Some((_, runs)) = self.inline.link.as_mut() {
            runs.push(run.style("Hyperlink"));
            return;
        }
        if self.para.is_none() {
            self.begin_para();
        }
        let p = self.para.take().unwrap();
        self.para = Some(p.add_run(run));
        self.para_has_content = true;
    }

    fn text(&mut self, t: &str) {
        if let Some(code) = self.code.as_mut() {
            code.push_str(t);
            return;
        }
        if let Some((_, alt)) = self.inline.image.as_mut() {
            alt.push_str(t);
            return;
        }
        let r = self.run(t);
        self.add_run(r);
    }

    fn image(&mut self, url: &str, alt: &str) {
        let local = !url.contains("://");
        let path = match self.base_dir {
            Some(d) if local => d.join(url.replace("%20", " ")),
            _ => PathBuf::from(url),
        };
        let pic = local
            .then(|| std::fs::read(&path).ok())
            .flatten()
            .and_then(|buf| {
                let (w, h) = image_px(&buf)?;
                // docx-rs panics on images it can't decode; treat that as "couldn't embed"
                let pic = std::panic::catch_unwind(|| Pic::new(&buf)).ok()?;
                let (mut ew, mut eh) = (w.saturating_mul(9525), h.saturating_mul(9525));
                if ew > MAX_IMAGE_EMU {
                    eh = (eh as u64 * MAX_IMAGE_EMU as u64 / ew as u64) as u32;
                    ew = MAX_IMAGE_EMU;
                }
                Some(pic.size(ew, eh))
            });
        match pic {
            Some(pic) => self.add_run(Run::new().add_image(pic)),
            None => {
                let label = if alt.is_empty() { url.to_string() } else { format!("[{alt}]") };
                let r = self.run(&label).italic().color("7F7F7F");
                self.add_run(r)
            }
        }
    }

    fn start(&mut self, tag: Tag) {
        match tag {
            Tag::Paragraph => {
                // a list item's first paragraph is the item paragraph itself
                if !(self.para.is_some() && !self.para_has_content) {
                    self.begin_para();
                }
            }
            Tag::Heading { level, .. } => {
                let n = match level {
                    HeadingLevel::H1 => 1,
                    HeadingLevel::H2 => 2,
                    HeadingLevel::H3 => 3,
                    HeadingLevel::H4 => 4,
                    HeadingLevel::H5 => 5,
                    HeadingLevel::H6 => 6,
                };
                self.flush_para();
                self.heading = Some(n);
                self.para = Some(Paragraph::new().style(&format!("Heading{n}")).keep_next(true));
            }
            Tag::BlockQuote(_) => {
                self.flush_para();
                self.quote_depth += 1;
            }
            Tag::CodeBlock(_) => {
                self.flush_para();
                self.code = Some(String::new());
            }
            Tag::List(start) => {
                self.flush_para();
                let num_id = if start.is_some() {
                    // every numbered list restarts at its own first number
                    let id = self.next_num_id;
                    self.next_num_id += 1;
                    let start = start.unwrap_or(1) as usize;
                    self.docx = std::mem::take(&mut self.docx).add_numbering(
                        Numbering::new(id, NUMBERS).add_override(LevelOverride::new(self.lists.len()).start(start)),
                    );
                    id
                } else {
                    BULLETS
                };
                self.lists.push(ListCtx { num_id });
            }
            Tag::Item => {
                self.flush_para();
                let depth = self.lists.len().saturating_sub(1);
                let num = self.lists.last().map_or(BULLETS, |l| l.num_id);
                self.para = Some(
                    Paragraph::new()
                        .numbering(NumberingId::new(num), IndentLevel::new(depth))
                        .line_spacing(LineSpacing::new().after(40)),
                );
                self.para_has_content = false;
            }
            Tag::Table(_) => {
                self.flush_para();
                self.table = Some(vec![]);
            }
            Tag::TableHead => {
                self.in_head = true;
                if let Some(t) = self.table.as_mut() {
                    t.push((true, vec![]));
                }
            }
            Tag::TableRow => {
                if let Some(t) = self.table.as_mut() {
                    t.push((false, vec![]));
                }
            }
            Tag::TableCell => {
                self.cell = Some(vec![]);
                self.para = Some(Paragraph::new().line_spacing(LineSpacing::new().before(40).after(40)));
            }
            Tag::Emphasis => self.inline.italic += 1,
            Tag::Strong => self.inline.bold += 1,
            Tag::Strikethrough => self.inline.strike += 1,
            Tag::Link { dest_url, .. } => self.inline.link = Some((dest_url.to_string(), vec![])),
            Tag::Image { dest_url, .. } => self.inline.image = Some((dest_url.to_string(), String::new())),
            _ => {}
        }
    }

    fn end(&mut self, tag: TagEnd) {
        match tag {
            TagEnd::Paragraph => {
                if self.lists.is_empty() || self.cell.is_some() {
                    self.flush_para();
                }
            }
            TagEnd::Heading(_) => {
                self.heading = None;
                self.flush_para();
            }
            TagEnd::BlockQuote(_) => {
                self.flush_para();
                self.quote_depth = self.quote_depth.saturating_sub(1);
            }
            TagEnd::CodeBlock => {
                let code = self.code.take().unwrap_or_default();
                let lines: Vec<&str> = code.trim_end_matches('\n').split('\n').collect();
                let last = lines.len().saturating_sub(1);
                for (i, line) in lines.iter().enumerate() {
                    let mut p = Paragraph::new().style("Code").add_run(Run::new().add_text(*line));
                    if i == last {
                        p = p.line_spacing(LineSpacing::new().after(160));
                    }
                    p.property = p.property.shading(Shading::new().shd_type(ShdType::Clear).fill("F2F2F2"));
                    self.push_block(p);
                }
            }
            TagEnd::List(_) => {
                self.flush_para();
                self.lists.pop();
            }
            TagEnd::Item => self.flush_para(),
            TagEnd::TableHead => {
                self.in_head = false;
            }
            TagEnd::TableCell => {
                self.flush_para();
                let paras = self.cell.take().unwrap_or_default();
                if let Some((_, cells)) = self.table.as_mut().and_then(|t| t.last_mut()) {
                    cells.push(paras);
                }
            }
            TagEnd::Table => {
                let rows = self.table.take().unwrap_or_default();
                let rows: Vec<TableRow> = rows
                    .into_iter()
                    .filter(|(_, cells)| !cells.is_empty())
                    .map(|(head, cells)| {
                        TableRow::new(
                            cells
                                .into_iter()
                                .map(|paras| {
                                    let mut c = TableCell::new();
                                    for p in paras {
                                        c = c.add_paragraph(p);
                                    }
                                    if head {
                                        c = c.shading(Shading::new().shd_type(ShdType::Clear).fill("D9E2F3"));
                                    }
                                    c
                                })
                                .collect(),
                        )
                    })
                    .collect();
                if !rows.is_empty() {
                    self.docx = std::mem::take(&mut self.docx).add_table(Table::new(rows).width(5000, WidthType::Pct));
                    // Word needs a paragraph between two tables, and it reads better anyway
                    self.push_block(Paragraph::new());
                }
            }
            TagEnd::Emphasis => self.inline.italic = self.inline.italic.saturating_sub(1),
            TagEnd::Strong => self.inline.bold = self.inline.bold.saturating_sub(1),
            TagEnd::Strikethrough => self.inline.strike = self.inline.strike.saturating_sub(1),
            TagEnd::Link => {
                if let Some((url, runs)) = self.inline.link.take() {
                    let mut link = Hyperlink::new(url, HyperlinkType::External);
                    for r in runs {
                        link = link.add_run(r);
                    }
                    if self.para.is_none() {
                        self.begin_para();
                    }
                    let p = self.para.take().unwrap();
                    self.para = Some(p.add_hyperlink(link));
                    self.para_has_content = true;
                }
            }
            TagEnd::Image => {
                if let Some((url, alt)) = self.inline.image.take() {
                    self.image(&url, &alt);
                }
            }
            _ => {}
        }
    }

    fn event(&mut self, ev: Event) {
        match ev {
            Event::Start(t) => self.start(t),
            Event::End(t) => self.end(t),
            Event::Text(t) => self.text(&t),
            Event::Code(t) => {
                let r = self.run(&t).fonts(RunFonts::new().ascii(CODE_FONT).hi_ansi(CODE_FONT)).shading(
                    Shading::new().shd_type(ShdType::Clear).fill("F2F2F2"),
                );
                self.add_run(r)
            }
            Event::SoftBreak => self.text(" "),
            Event::HardBreak => self.add_run(Run::new().add_break(BreakType::TextWrapping)),
            Event::Rule => {
                self.flush_para();
                let mut p = Paragraph::new();
                p.property = p.property.set_borders(ParagraphBorders::with_empty().set(
                    ParagraphBorder::new(ParagraphBorderPosition::Bottom).val(BorderType::Single).size(6).color("A6A6A6"),
                ));
                self.push_block(p);
            }
            Event::TaskListMarker(done) => self.text(if done { "☑ " } else { "☐ " }),
            Event::InlineHtml(h) if h.trim().eq_ignore_ascii_case("<br>") || h.trim().eq_ignore_ascii_case("<br/>") => {
                self.add_run(Run::new().add_break(BreakType::TextWrapping))
            }
            Event::FootnoteReference(n) => self.text(&format!("[{n}]")),
            _ => {} // raw HTML and other rarities are dropped
        }
    }

    fn finish(mut self) -> Result<Vec<u8>, String> {
        self.flush_para();
        let mut out = std::io::Cursor::new(Vec::new());
        self.docx.build().pack(&mut out).map_err(|e| format!("Couldn't write the Word file: {e}"))?;
        Ok(out.into_inner())
    }
}

/// Markdown text → the bytes of a .docx. `base_dir` resolves relative image paths.
pub fn markdown_to_docx(md: &str, base_dir: Option<&Path>) -> Result<Vec<u8>, String> {
    let opts = Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TASKLISTS;
    let mut w = Writer::new(base_dir);
    for ev in Parser::new_ext(md, opts) {
        w.event(ev);
    }
    w.finish()
}

/// `name.docx` next to `src`, or `name (2).docx`… so an existing Word file is never overwritten.
pub fn free_output_path(src: &Path, ext: &str) -> PathBuf {
    let dir = src.parent().unwrap_or(Path::new("."));
    let stem = src.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "document".into());
    let mut p = dir.join(format!("{stem}.{ext}"));
    let mut n = 2;
    while p.exists() {
        p = dir.join(format!("{stem} ({n}).{ext}"));
        n += 1;
    }
    p
}

/// Convert one Markdown file to Word next to it. The original is never changed.
pub fn convert_md_file(src: &Path) -> Result<PathBuf, String> {
    let md = std::fs::read_to_string(src).map_err(|e| format!("Couldn't read {}: {e}", src.display()))?;
    let bytes = markdown_to_docx(&md, src.parent())?;
    let out = free_output_path(src, "docx");
    std::fs::write(&out, bytes).map_err(|e| format!("Couldn't save {}: {e}", out.display()))?;
    Ok(out)
}

pub const MD_EXTS: &[&str] = &["md", "markdown", "mdown", "mkd", "txt"];

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "# Title\n\nSome **bold**, *italic*, ~~gone~~ and `code` with a [link](https://example.com).\n\n\
        - one\n- two\n  1. nested\n  2. again\n\n3. three\n4. four\n\n> quoted line\n\n```\nfn main() {}\n```\n\n\
        | A | B |\n|---|---|\n| 1 | 2 |\n\n---\n\n- [x] done\n- [ ] todo\n\n![missing](nope.png)\n";

    #[test]
    fn converts_everything_without_panicking() {
        let bytes = markdown_to_docx(SAMPLE, None).unwrap();
        assert!(bytes.starts_with(b"PK"), "a .docx is a zip file");
        assert!(bytes.len() > 2000);
    }

    #[test]
    fn reads_image_sizes() {
        let mut png = vec![0x89, b'P', b'N', b'G', 13, 10, 26, 10, 0, 0, 0, 13, b'I', b'H', b'D', b'R'];
        png.extend_from_slice(&640u32.to_be_bytes());
        png.extend_from_slice(&480u32.to_be_bytes());
        png.extend_from_slice(&[0; 8]);
        assert_eq!(image_px(&png), Some((640, 480)));
        let gif = b"GIF89a\x20\x00\x10\x00rest";
        assert_eq!(image_px(gif), Some((32, 16)));
    }

    #[test]
    fn never_overwrites() {
        let dir = std::env::temp_dir().join(format!("kelitools-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let src = dir.join("notes.md");
        std::fs::write(&src, "# Hi").unwrap();
        let a = convert_md_file(&src).unwrap();
        let b = convert_md_file(&src).unwrap();
        assert_eq!(a.file_name().unwrap(), "notes.docx");
        assert_eq!(b.file_name().unwrap(), "notes (2).docx");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
