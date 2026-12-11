use crate::theme::{self, Mode, Rgb};
use anyhow::{anyhow, Result};
use fontdue::{Font, FontSettings, Metrics};
use std::collections::HashMap;
use std::sync::OnceLock;
use syntect::easy::HighlightLines;
use syntect::parsing::SyntaxSet;
use syntect::util::LinesWithEndings;
use tiny_skia::{Color, FillRule, Paint, Path, PathBuilder, Pixmap, Stroke, Transform};

const FONT: &[u8] = include_bytes!("../assets/JetBrainsMono-Regular.ttf");

#[derive(Clone, Debug)]
pub struct Options {
    pub mode: Mode,
    /// Pixel density multiplier. 2.0 is retina.
    pub scale: f32,
    /// Space between the window and the canvas edge, in logical px.
    pub padding: f32,
    /// File name shown in the title bar; its extension also picks the syntax.
    pub filename: Option<String>,
    /// Explicit language token (`rs`, `python`, ...). Overrides the filename.
    pub lang: Option<String>,
}

impl Default for Options {
    fn default() -> Self {
        Options { mode: Mode::Dark, scale: 2.0, padding: 80.0, filename: None, lang: None }
    }
}

fn color(rgb: Rgb, a: f32) -> Color {
    Color::from_rgba8(rgb.0, rgb.1, rgb.2, (a.clamp(0.0, 1.0) * 255.0).round() as u8)
}

fn paint(rgb: Rgb, a: f32) -> Paint<'static> {
    let mut p = Paint::default();
    p.set_color(color(rgb, a));
    p.anti_alias = true;
    p
}

/// Rounded rect with independent corner radii (tl, tr, br, bl).
fn rrect(x: f32, y: f32, w: f32, h: f32, r: (f32, f32, f32, f32)) -> Path {
    const K: f32 = 0.552_284_75;
    let (tl, tr, br, bl) = r;
    let mut b = PathBuilder::new();
    b.move_to(x + tl, y);
    b.line_to(x + w - tr, y);
    b.cubic_to(x + w - tr + tr * K, y, x + w, y + tr - tr * K, x + w, y + tr);
    b.line_to(x + w, y + h - br);
    b.cubic_to(x + w, y + h - br + br * K, x + w - br + br * K, y + h, x + w - br, y + h);
    b.line_to(x + bl, y + h);
    b.cubic_to(x + bl - bl * K, y + h, x, y + h - bl + bl * K, x, y + h - bl);
    b.line_to(x, y + tl);
    b.cubic_to(x, y + tl - tl * K, x + tl - tl * K, y, x + tl, y);
    b.close();
    b.finish().expect("valid rrect")
}

fn uniform(r: f32) -> (f32, f32, f32, f32) {
    (r, r, r, r)
}

struct Glyphs {
    font: Font,
    cache: HashMap<(char, u32), (Metrics, Vec<u8>)>,
}

impl Glyphs {
    fn new() -> Result<Self> {
        let font = Font::from_bytes(FONT, FontSettings::default()).map_err(|e| anyhow!(e))?;
        Ok(Glyphs { font, cache: HashMap::new() })
    }

    fn advance(&self, size: f32) -> f32 {
        self.font.metrics('M', size).advance_width
    }

    /// Blend one glyph with its origin at (x, baseline).
    #[allow(clippy::too_many_arguments)]
    fn draw(&mut self, pm: &mut Pixmap, ch: char, size: f32, x: f32, baseline: f32, rgb: Rgb, alpha: f32) {
        let font = &self.font;
        let (m, bitmap) = self
            .cache
            .entry((ch, size.to_bits()))
            .or_insert_with(|| font.rasterize(ch, size));
        let gx = (x + m.xmin as f32).round() as i32;
        let gy = (baseline - m.height as f32 - m.ymin as f32).round() as i32;
        let (pw, ph) = (pm.width() as i32, pm.height() as i32);
        let stride = pw as usize * 4;
        let data = pm.data_mut();
        for row in 0..m.height as i32 {
            let py = gy + row;
            if py < 0 || py >= ph {
                continue;
            }
            for col in 0..m.width as i32 {
                let px = gx + col;
                if px < 0 || px >= pw {
                    continue;
                }
                let cov = bitmap[(row as usize) * m.width + col as usize] as f32 / 255.0 * alpha;
                if cov <= 0.0 {
                    continue;
                }
                let i = py as usize * stride + px as usize * 4;
                for (k, s) in [rgb.0, rgb.1, rgb.2].into_iter().enumerate() {
                    data[i + k] = (data[i + k] as f32 * (1.0 - cov) + s as f32 * cov).round() as u8;
                }
            }
        }
    }
}

fn pick_syntax<'a>(ps: &'a SyntaxSet, opts: &Options, first_line: &str) -> &'a syntect::parsing::SyntaxReference {
    let by_ext = |name: &str| {
        let ext = std::path::Path::new(name).extension().and_then(|e| e.to_str()).unwrap_or(name);
        ps.find_syntax_by_token(ext)
    };
    opts.lang
        .as_deref()
        .and_then(|l| ps.find_syntax_by_token(l))
        .or_else(|| opts.filename.as_deref().and_then(by_ext))
        .or_else(|| ps.find_syntax_by_first_line(first_line))
        .unwrap_or_else(|| ps.find_syntax_plain_text())
}

pub fn render(code: &str, opts: &Options) -> Result<Pixmap> {
    let p = theme::palette(opts.mode);
    let s = opts.scale;
    let mut g = Glyphs::new()?;

    let code = code.replace('\t', "    ");
    let code = code.trim_end();
    let lines: Vec<&str> = if code.is_empty() { vec![""] } else { code.lines().collect() };

    let font_size = 14.0 * s;
    let (cw, lh) = (g.advance(font_size), 21.0 * s);
    let cols = lines.iter().map(|l| l.trim_end_matches('\r').chars().count()).max().unwrap_or(0);
    let (pad_x, pad_top, pad_bottom, bar) = (22.0 * s, 18.0 * s, 22.0 * s, 42.0 * s);

    let win_w = (cols as f32 * cw + 2.0 * pad_x).max(360.0 * s).round();
    let win_h = (bar + pad_top + lines.len() as f32 * lh + pad_bottom).round();
    let margin = (opts.padding * s).round();
    let (cw_px, ch_px) = ((win_w + 2.0 * margin) as u32, (win_h + 2.0 * margin) as u32);

    let mut pm = Pixmap::new(cw_px, ch_px).ok_or_else(|| anyhow!("canvas too large: {cw_px}x{ch_px}"))?;
    pm.fill(color(p.canvas, 1.0));

    let (wx, wy) = (margin, margin);
    let radius = 12.0 * s;
    let id = Transform::identity();

    let shadow_k = if opts.mode == Mode::Dark { 1.0 } else { 0.22 };
    // Soft shadow: stacked translucent rects, widest first.
    for i in (1..=28).rev() {
        let grow = i as f32 * 1.1 * s;
        let path = rrect(
            wx - grow,
            wy - grow + 18.0 * s,
            win_w + 2.0 * grow,
            win_h + 2.0 * grow,
            uniform(radius + grow),
        );
        pm.fill_path(&path, &paint((0, 0, 0), shadow_k * (0.012 + 0.0006 * (28 - i) as f32)), FillRule::Winding, id, None);
    }

    // Window: one surface, title bar included.
    pm.fill_path(&rrect(wx, wy, win_w, win_h, uniform(radius)), &paint(p.bg, 1.0), FillRule::Winding, id, None);
    let hair = if opts.mode == Mode::Dark { (255, 255, 255) } else { (0, 0, 0) };
    let stroke = Stroke { width: s, ..Default::default() };
    pm.stroke_path(
        &rrect(wx + s * 0.5, wy + s * 0.5, win_w - s, win_h - s, uniform(radius)),
        &paint(hair, 0.12),
        &stroke,
        id,
        None,
    );

    // Traffic lights.
    for (i, rgb) in [(0xFF, 0x5F, 0x57), (0xFE, 0xBC, 0x2E), (0x28, 0xC8, 0x40)].into_iter().enumerate() {
        let mut b = PathBuilder::new();
        b.push_circle(wx + (20.0 + 20.0 * i as f32) * s, wy + bar / 2.0, 6.0 * s);
        pm.fill_path(&b.finish().unwrap(), &paint(rgb, 1.0), FillRule::Winding, id, None);
    }

    // Title.
    if let Some(name) = opts.filename.as_deref().map(|f| f.rsplit('/').next().unwrap_or(f)) {
        let ts = 13.0 * s;
        let tw = name.chars().count() as f32 * g.advance(ts);
        let mut x = wx + (win_w - tw) / 2.0;
        for ch in name.chars() {
            g.draw(&mut pm, ch, ts, x, wy + bar / 2.0 + ts * 0.35, p.comment, 1.0);
            x += g.advance(ts);
        }
    }

    // Code.
    static SYNTAXES: OnceLock<SyntaxSet> = OnceLock::new();
    let ps = SYNTAXES.get_or_init(SyntaxSet::load_defaults_newlines);
    let syntax = pick_syntax(ps, opts, lines[0]);
    let th = theme::syntect_theme(p);
    let mut hl = HighlightLines::new(syntax, &th);
    let text = if code.is_empty() { String::from("\n") } else { format!("{code}\n") };
    for (n, line) in LinesWithEndings::from(&text).enumerate() {
        let baseline = wy + bar + pad_top + n as f32 * lh + lh * 0.72;
        let mut x = wx + pad_x;
        for (style, seg) in hl.highlight_line(line, ps).map_err(|e| anyhow!(e))? {
            let fg = (style.foreground.r, style.foreground.g, style.foreground.b);
            for ch in seg.chars().filter(|c| *c != '\n' && *c != '\r') {
                if ch != ' ' {
                    g.draw(&mut pm, ch, font_size, x, baseline, fg, 1.0);
                }
                x += cw;
            }
        }
    }
    Ok(pm)
}
