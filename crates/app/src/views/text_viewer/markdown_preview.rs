//! The rendered view of a Markdown file in the text viewer.

use std::collections::HashMap;
use std::sync::Arc;

use app_ui_kit::render::{Block, layout_blocks, render_blocks};
use app_ui_kit::spinner::spinner;
use gpui_kit::base::Scrollbar;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{Selectable as _, v_flex};
use gpui_kit::*;
use teams_core::{ImageRef, PreviewPart, markdown_preview, preview_image_url};

use super::{DIALOG_WIDTH, LIST_PAD_Y, Line, Phase, TEXT_VIEWER_PREVIEW_TAG, TextViewer};
use crate::backend::Engine;
use crate::demo::demo_markdown_image;
use crate::i18n::tr;
use crate::runtime;
use crate::theme;

const PREVIEW_PADDING: f32 = 24.;
/// Rough width taken off a picture's room for the scrollbar and spacing; the width is estimated, not measured.
const PREVIEW_SCROLLBAR_ALLOWANCE: f32 = 24.;
const PREVIEW_ROW_GAP: f32 = 8.;
const PICTURE_MAX_SIDE: u32 = 4096;
const PICTURE_MAX_ALLOC: u64 = 64 * 1024 * 1024;
/// A picture another fetch is still downloading is read again this often, this many times.
const PICTURE_WAIT_TRIES: usize = 5;
const PICTURE_WAIT: std::time::Duration = std::time::Duration::from_millis(200);
const PICTURE_RADIUS: f32 = 6.;
const MAX_PICTURES: usize = 10;
/// The preview shows at most ~1100 points wide; twice that.
const PICTURE_MAX_WIDTH: f32 = 2200.;
/// About 16 MB of pixels per picture.
const PICTURE_MAX_PIXELS: f32 = 4_000_000.;
/// A code block, table or list longer than this is not drawn.
const MAX_BLOCK_ROWS: usize = 500;
/// A block whose text, nested blocks included, is longer than this is not drawn.
const MAX_BLOCK_BYTES: usize = 64 * 1024;
/// A table with more cells than this is not drawn.
const MAX_TABLE_CELLS: usize = 10_000;

/// Where a Markdown file's pictures come from.
#[derive(Clone)]
pub(super) enum Source {
    /// Demo mode: the one demo picture stands in for every relative `src`.
    Demo,
    Live {
        file_url: String,
        engine: Option<Arc<Engine>>,
    },
}

impl Source {
    /// The URL to fetch for a picture `src`, `None` when this file cannot show it.
    fn image_url(&self, src: &str) -> Option<String> {
        match self {
            Source::Demo => (!src.contains("://")).then(|| src.to_owned()),
            Source::Live { file_url, .. } => preview_image_url(file_url, src),
        }
    }

    async fn fetch(&self, url: &str) -> Option<Vec<u8>> {
        match self {
            Source::Demo => Some(demo_markdown_image()),
            Source::Live { engine, .. } => fetch_picture(engine.as_deref()?, url).await,
        }
    }
}

/// Source of the Markdown file as the preview reads it.
struct PreviewInput {
    text: String,
    source: Source,
}

/// Stands in for the URL of a picture Teams would block, so `items` can tell it from a failed download.
const BLOCKED_URL: &str = "blocked:";

/// Whether a block, with everything nested in it, is too big to lay out without freezing the window.
fn too_large(block: &Block) -> bool {
    oversize(block, &mut 0)
}

/// Adds the block's text to `bytes`; true once the rows or the bytes pass their caps.
fn oversize(block: &Block, bytes: &mut usize) -> bool {
    let nested = |blocks: &[Block], bytes: &mut usize| blocks.iter().any(|b| oversize(b, bytes));
    let over = match block {
        Block::Paragraph(inline) | Block::Heading { inline, .. } => {
            *bytes += inline.text.len();
            false
        }
        Block::Code { code, .. } | Block::CodeLine { code } => {
            *bytes += code.len();
            code.lines().count() > MAX_BLOCK_ROWS
        }
        Block::Table { rows, .. } => {
            *bytes += rows
                .iter()
                .flatten()
                .map(|cell| cell.inline.text.len())
                .sum::<usize>();
            // Cells too: a wide table of one-letter cells stays under the byte cap.
            rows.len() > MAX_BLOCK_ROWS
                || rows.iter().map(Vec::len).sum::<usize>() > MAX_TABLE_CELLS
        }
        Block::List { items, .. } => {
            items.len() > MAX_BLOCK_ROWS || items.iter().any(|item| nested(item, bytes))
        }
        Block::Quote(children) | Block::Reply { children, .. } | Block::Indent { children, .. } => {
            nested(children, bytes)
        }
        Block::Rule | Block::Image { .. } => false,
    };
    over || *bytes > MAX_BLOCK_BYTES
}

impl PreviewInput {
    /// The pictures that stand alone as a block, all of them; one inside a table, list or quote is not drawn.
    fn picture_urls(&self) -> Vec<String> {
        let mut urls = Vec::new();
        for part in markdown_preview(&self.text, &|src| self.source.image_url(src)) {
            let PreviewPart::Spans(spans) = part;
            for block in layout_blocks(&spans) {
                if let Block::Image { url } = block
                    && !urls.contains(&url)
                {
                    urls.push(url);
                }
            }
        }
        urls
    }

    /// Lays the file out as rows; a picture that cannot be shown becomes its alt text or an error row.
    fn items(&self, pictures: &HashMap<String, Picture>, urls: &[String]) -> Vec<Item> {
        let mut items = Vec::new();
        // Pictures past the limit were not fetched; they stay as image blocks to show a notice.
        let skipped = urls.get(MAX_PICTURES..).unwrap_or_default();
        let parts = markdown_preview(&self.text, &|src| match self.source.image_url(src) {
            Some(url) => (pictures.contains_key(&url) || skipped.contains(&url)).then_some(url),
            None => Some(BLOCKED_URL.to_owned()),
        });
        for PreviewPart::Spans(spans) in parts {
            for block in layout_blocks(&spans) {
                match block {
                    Block::Image { url } if url == BLOCKED_URL => items.push(Item::ExternalImage),
                    Block::Image { url } => items.push(match pictures.get(&url) {
                        Some(picture) => Item::Picture(picture.clone()),
                        None => Item::OverLimit,
                    }),
                    block if too_large(&block) => items.push(Item::TooLarge),
                    block => items.push(Item::Block(block)),
                }
            }
        }
        items
    }
}

/// A drawn picture, shown as large as the dialog allows but never larger than it is.
#[derive(Clone)]
struct Picture {
    image: Arc<RenderImage>,
    /// The size to draw at, in logical pixels.
    width: f32,
    height: f32,
}

/// The factor that keeps a picture inside the width and pixel limits, never enlarging it.
fn raster_scale(width: f32, height: f32) -> f32 {
    1_f32
        .min(PICTURE_MAX_WIDTH / width)
        .min((PICTURE_MAX_PIXELS / (width * height)).sqrt())
}

/// `None` when the bytes are not an image or exceed the limits, so a crafted file cannot take the memory.
fn decode_picture(bytes: &[u8]) -> Option<Picture> {
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(PICTURE_MAX_SIDE);
    limits.max_image_height = Some(PICTURE_MAX_SIDE);
    limits.max_alloc = Some(PICTURE_MAX_ALLOC);
    let mut reader = image::ImageReader::new(std::io::Cursor::new(bytes))
        .with_guessed_format()
        .ok()?;
    reader.limits(limits);
    let mut decoded = reader.decode().ok()?;
    let scale = raster_scale(decoded.width() as f32, decoded.height() as f32);
    if scale < 1. {
        decoded = decoded.resize(
            (decoded.width() as f32 * scale) as u32,
            u32::MAX,
            image::imageops::FilterType::Triangle,
        );
    }
    let mut pixels = decoded.into_rgba8();
    let (width, height) = pixels.dimensions();
    for pixel in pixels.chunks_exact_mut(4) {
        pixel.swap(0, 2);
    }
    Some(Picture {
        image: Arc::new(RenderImage::new(vec![image::Frame::new(pixels)])),
        width: width as f32,
        height: height as f32,
    })
}

async fn fetch_picture(engine: &Engine, url: &str) -> Option<Vec<u8>> {
    let image = ImageRef {
        id: url.to_owned(),
        url: url.to_owned(),
        width: None,
        height: None,
        alt: None,
    };
    engine.fetch_image(&image).await.ok()?;
    // shortcut: waits ~1 s for a download another view started, then gives up; upgrade to an event wait if it matters.
    for _ in 0..PICTURE_WAIT_TRIES {
        if let Some(stored) = engine.image(url) {
            return Some(stored.bytes);
        }
        tokio::time::sleep(PICTURE_WAIT).await;
    }
    None
}

enum Item {
    Block(Block),
    Picture(Picture),
    /// A block over `MAX_BLOCK_ROWS` rows or `MAX_BLOCK_BYTES` bytes of text, nested blocks included.
    TooLarge,
    /// A remote picture, which Teams blocks.
    ExternalImage,
    /// A picture past `MAX_PICTURES`.
    OverLimit,
}

enum Content {
    Off,
    Loading,
    Ready(Vec<Item>),
}

/// The viewer's Markdown state: whether it applies, whether it shows, and the rendered rows.
pub(super) struct MarkdownPreview {
    /// A Markdown file, which can also be shown rendered.
    pub(super) enabled: bool,
    pub(super) showing: bool,
    pub(super) source: Source,
    /// Kept when the source is shown again, so switching back does not rebuild it.
    content: Content,
    list: ListState,
    abort: Option<tokio::task::AbortHandle>,
    task: Option<Task<()>>,
}

impl MarkdownPreview {
    pub(super) fn new() -> Self {
        MarkdownPreview {
            enabled: false,
            showing: false,
            source: Source::Live {
                file_url: String::new(),
                engine: None,
            },
            content: Content::Off,
            list: ListState::new(0, ListAlignment::Top, px(400.)),
            abort: None,
            task: None,
        }
    }

    pub(super) fn abort(&self) -> Option<&tokio::task::AbortHandle> {
        self.abort.as_ref()
    }

    /// Shows the rendered file; the render starts on the first call, and keeps it.
    pub(super) fn show(
        &mut self,
        file_text: impl FnOnce() -> String,
        cx: &mut Context<TextViewer>,
    ) {
        self.showing = true;
        if matches!(self.content, Content::Off) {
            if let Some(abort) = self.abort.take() {
                abort.abort();
            }
            let input = PreviewInput {
                text: file_text(),
                source: self.source.clone(),
            };
            self.start(input, cx);
        }
    }

    fn start(&mut self, input: PreviewInput, cx: &mut Context<TextViewer>) {
        self.content = Content::Loading;
        let input = Arc::new(input);
        let wanted = input.clone();
        let (fetched, abort) = runtime::spawn_abortable(async move {
            let mut pictures = HashMap::new();
            let urls = wanted.picture_urls();
            for url in urls.iter().take(MAX_PICTURES) {
                let bytes = wanted.source.fetch(url).await;
                if let Some(picture) = bytes.as_deref().and_then(decode_picture) {
                    pictures.insert(url.clone(), picture);
                }
            }
            (pictures, urls)
        });
        self.abort = Some(abort);
        self.task = Some(cx.spawn(async move |this, cx| {
            let (pictures, urls) = fetched.await.unwrap_or_default();
            let items = cx
                .background_spawn(async move { input.items(&pictures, &urls) })
                .await;
            this.update(cx, |this, cx| {
                this.preview.list.reset(items.len());
                this.preview.content = Content::Ready(items);
                cx.notify();
            })
            .ok();
        }));
    }

    /// The body while the preview shows.
    pub(super) fn body(&self, window: &Window, cx: &mut Context<TextViewer>) -> AnyElement {
        if matches!(self.content, Content::Loading) {
            return v_flex()
                .size_full()
                .items_center()
                .justify_center()
                .child(spinner(24.))
                .into_any_element();
        }
        let available = (f32::from(window.viewport_size().width).min(DIALOG_WIDTH)
            - 2. * PREVIEW_PADDING
            - PREVIEW_SCROLLBAR_ALLOWANCE)
            .max(0.);
        div()
            .relative()
            .size_full()
            .child(
                list(
                    self.list.clone(),
                    cx.processor(
                        move |this, index: usize, _, cx| match &this.preview.content {
                            Content::Ready(items) if index < items.len() => {
                                preview_row(&items[index], index, available, cx)
                            }
                            _ => div().into_any_element(),
                        },
                    ),
                )
                .size_full()
                .py(px(LIST_PAD_Y)),
            )
            .child(Scrollbar::vertical(&self.list))
            .into_any_element()
    }
}

impl Line {
    /// The file as it was, joined from its lines. Uses `raw` when present: `text` has tabs
    /// expanded and bidi controls replaced.
    pub(super) fn file_text(lines: &[Line]) -> String {
        lines
            .iter()
            .map(|line| line.raw.as_ref().unwrap_or(&line.text).as_ref())
            .collect::<Vec<_>>()
            .join("\n")
    }
}

/// The header button that switches a Markdown file between source and preview.
pub(super) struct PreviewToggle {
    pub(super) viewer: Entity<TextViewer>,
}

impl Render for PreviewToggle {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let viewer = self.viewer.clone();
        let (ready, active) = {
            let state = viewer.read(cx);
            (
                matches!(state.phase, Phase::Ready(_)),
                state.preview.showing,
            )
        };
        div().children(ready.then(|| {
            Button::new("text-viewer-preview")
                .debug_selector(|| TEXT_VIEWER_PREVIEW_TAG.into())
                .ghost()
                .selected(active)
                .label(tr("text_viewer.preview"))
                .on_click(move |_, _, cx| viewer.update(cx, |viewer, cx| viewer.toggle_preview(cx)))
        }))
    }
}

/// `shown` at its natural size, shrunk to `available` wide when it is wider; never enlarged.
fn draw_picture(shown: &Picture, available: f32, id: String) -> AnyElement {
    let scale = (available / shown.width).min(1.);
    img(ImageSource::Render(shown.image.clone()))
        .id(ElementId::Name(id.into()))
        .flex_none()
        .w(px(shown.width * scale))
        .h(px(shown.height * scale))
        .rounded(px(PICTURE_RADIUS))
        .into_any_element()
}

/// A grey box in place of a row that cannot be shown, with an optional second line.
fn notice(text: String, detail: Option<&String>) -> AnyElement {
    v_flex()
        .w_full()
        .gap(px(4.))
        .p(px(12.))
        .rounded(px(6.))
        .bg(theme::surface_raised())
        .child(
            div()
                .text_size(px(13.))
                .text_color(theme::text_soft())
                .child(text),
        )
        .children(detail.map(|detail| {
            div()
                .text_size(px(12.))
                .text_color(theme::text_muted())
                .child(detail.clone())
        }))
        .into_any_element()
}

fn preview_row(item: &Item, index: usize, available: f32, cx: &App) -> AnyElement {
    let id = format!("text-viewer-preview-{index}");
    let content = match item {
        Item::Block(block) => render_blocks(std::slice::from_ref(block), &id, false, cx),
        Item::Picture(shown) => draw_picture(shown, available, id),
        Item::TooLarge => notice(tr("text_viewer.block_too_large"), None),
        Item::ExternalImage => notice(tr("text_viewer.external_image_blocked"), None),
        Item::OverLimit => notice(tr("text_viewer.over_limit"), None),
    };
    div()
        .w_full()
        .px(px(PREVIEW_PADDING))
        .pb(px(PREVIEW_ROW_GAP))
        .text_size(px(14.))
        .text_color(theme::text())
        .child(content)
        .into_any_element()
}

#[cfg(test)]
mod tests {

    use super::{
        Item, MAX_BLOCK_BYTES, MAX_BLOCK_ROWS, MAX_PICTURES, PICTURE_MAX_SIDE, PreviewInput,
        Source, decode_picture,
    };

    fn png(width: u32, height: u32) -> Vec<u8> {
        let mut png = Vec::new();
        image::RgbaImage::new(width, height)
            .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
            .unwrap();
        png
    }

    #[test]
    fn pictures_are_refused_over_the_limit_and_shrunk_to_the_shared_limits() {
        assert!(decode_picture(b"not an image").is_none());
        assert!(decode_picture(&png(PICTURE_MAX_SIDE + 1, 1)).is_none());
        let size = |w, h| {
            let picture = decode_picture(&png(w, h)).unwrap();
            (picture.width, picture.height)
        };
        assert_eq!(size(3000, 300), (2200., 220.));
        assert_eq!(size(50, 20), (50., 20.));
        assert_eq!(size(500, 3000), (500., 3000.));
        let (w, h) = size(2200, 3000);
        assert!(w < 2200. && w * h <= 4e6, "{w} x {h}");
    }

    fn input(text: impl Into<String>) -> PreviewInput {
        PreviewInput {
            text: text.into(),
            source: Source::Demo,
        }
    }

    #[test]
    fn pictures_past_the_limit_become_a_notice() {
        let text = (0..MAX_PICTURES + 1)
            .map(|n| format!("![a](p{n}.png)\n\n"))
            .collect::<String>();
        let pictures = input(text);
        let items = pictures.items(&Default::default(), &pictures.picture_urls());
        // The pictures within the limit were not fetched, so they stand as alt text; only the last is over.
        assert!(matches!(items[0], Item::Block(_)));
        assert!(matches!(items[1..], [Item::OverLimit]));
    }

    #[test]
    fn only_standalone_pictures_are_listed() {
        let text =
            "![a](a.png)\n\n| h |\n|---|\n| ![b](b.png) |\n\n- ![c](c.png)\n\n> ![d](d.png)\n";
        assert_eq!(input(text).picture_urls(), ["a.png"]);
    }

    #[test]
    fn a_remote_picture_becomes_a_notice_and_a_missing_one_its_alt_text() {
        let input = input("# T\n\n![alt one](a.png)\n\n![alt two](https://x.example/b.png)\n");
        assert_eq!(input.picture_urls(), ["a.png"]);
        // Nothing fetched: the local picture turns into its alt text, the remote one is blocked.
        let items = input.items(&Default::default(), &[]);
        assert_eq!(items.len(), 3);
        assert!(matches!(items[1], Item::Block(_)));
        assert!(matches!(items[2], Item::ExternalImage));
    }

    #[test]
    fn a_block_over_the_limit_becomes_a_notice() {
        let list = |n| (0..n).map(|i| format!("- item {i}\n")).collect::<String>();
        let table = |n| format!("| h |\n|---|\n{}", "| c |\n".repeat(n));
        let code_text = |text: &str| format!("```\n{text}\n```\n");
        let code = |n| format!("```\n{}```\n", "line\n".repeat(n));
        for (over, at) in [
            (list(MAX_BLOCK_ROWS + 1), list(MAX_BLOCK_ROWS)),
            (table(MAX_BLOCK_ROWS), table(MAX_BLOCK_ROWS - 1)),
            (code(MAX_BLOCK_ROWS + 1), code(MAX_BLOCK_ROWS)),
            // One huge line, a wide table, a huge paragraph, a big list inside a quote.
            (code_text(&"x".repeat(MAX_BLOCK_BYTES + 1)), code_text("x")),
            // Many one-letter cells: under the byte cap, over the cell cap.
            (
                format!("{}|\n{}|\n", "|h".repeat(101), "|-".repeat(101))
                    + &format!("{}|\n", "|a".repeat(101)).repeat(100),
                format!("{}|\n{}|\n", "|h".repeat(99), "|-".repeat(99))
                    + &format!("{}|\n", "|a".repeat(99)).repeat(100),
            ),
            ("p ".repeat(MAX_BLOCK_BYTES), "p".into()),
            (
                list(MAX_BLOCK_ROWS + 1)
                    .lines()
                    .map(|l| format!("> {l}\n"))
                    .collect(),
                "> - a\n".into(),
            ),
        ] {
            let head = &over[..over.len().min(30)];
            assert!(
                matches!(
                    input(over.clone()).items(&Default::default(), &[])[..],
                    [Item::TooLarge]
                ),
                "{head}"
            );
            assert!(
                matches!(
                    input(at).items(&Default::default(), &[])[..],
                    [Item::Block(_)]
                ),
                "{head}"
            );
        }
    }

    #[test]
    fn thousands_of_nested_levels_do_not_overflow_the_stack() {
        // Lists take the Markdown parser quadratic time (10 000 levels: a minute in a debug build), so fewer.
        for (opener, levels) in [
            ("> ", 10_000),
            ("<div>", 10_000),
            ("- ", 2_000),
            ("1. ", 2_000),
        ] {
            input(format!("{}x", opener.repeat(levels))).items(&Default::default(), &[]);
        }
    }
}
