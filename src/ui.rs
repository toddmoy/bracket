//! bracket-ui: a gpui shell around the same renderer the CLI uses.
//!
//! No chrome, just the preview. Keys: t toggle dark/light, c copy PNG, s save PNG to ~/Desktop, r reload file.

use bracket::{render, Mode, Options};
use gpui::{
    div, img, prelude::*, px, rgb, size, App, Bounds, ClipboardItem, Context, FocusHandle,
    Image, ImageFormat, ImageSource, KeyDownEvent, ObjectFit, SharedString, Window, WindowBounds,
    WindowOptions,
};
use gpui_platform::application;
use std::{path::PathBuf, sync::Arc};

struct Bracket {
    code: String,
    path: Option<PathBuf>,
    mode: Mode,
    image: Option<Arc<Image>>,
    status: SharedString,
    focus: FocusHandle,
}

impl Bracket {
    fn new(code: String, path: Option<PathBuf>, cx: &mut Context<Self>) -> Self {
        let mut this = Bracket {
            code,
            path,
            mode: Mode::Dark,
            image: None,
            status: "t theme · c copy · s save · r reload".into(),
            focus: cx.focus_handle(),
        };
        this.refresh();
        this
    }

    fn refresh(&mut self) {
        let opts = Options {
            mode: self.mode,
            filename: self.path.as_ref().map(|p| p.to_string_lossy().into_owned()),
            ..Default::default()
        };
        let result = render(&self.code, &opts)
            .and_then(|pm| pm.encode_png().map_err(|e| anyhow::anyhow!(e)));
        match result {
            Ok(bytes) => self.image = Some(Arc::new(Image::from_bytes(ImageFormat::Png, bytes))),
            Err(e) => self.status = format!("render failed: {e}").into(),
        }
    }

    fn toggle(&mut self, cx: &mut Context<Self>) {
        self.mode = self.mode.toggled();
        self.refresh();
        cx.notify();
    }

    fn copy(&mut self, cx: &mut Context<Self>) {
        if let Some(image) = &self.image {
            cx.write_to_clipboard(ClipboardItem::new_image(image));
            self.status = "copied to clipboard".into();
            cx.notify();
        }
    }

    fn save(&mut self, cx: &mut Context<Self>) {
        let Some(image) = &self.image else { return };
        let stem = self
            .path
            .as_ref()
            .and_then(|p| p.file_stem())
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| "bracket".into());
        let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
        let out = PathBuf::from(home).join("Desktop").join(format!("{stem}.png"));
        self.status = match std::fs::write(&out, &image.bytes) {
            Ok(()) => format!("saved {}", out.display()).into(),
            Err(e) => format!("save failed: {e}").into(),
        };
        cx.notify();
    }

    fn reload(&mut self, cx: &mut Context<Self>) {
        if let Some(path) = &self.path {
            match std::fs::read_to_string(path) {
                Ok(code) => {
                    self.code = code;
                    self.refresh();
                    self.status = "reloaded".into();
                }
                Err(e) => self.status = format!("reload failed: {e}").into(),
            }
            cx.notify();
        }
    }

}

impl Render for Bracket {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let dark = self.mode == Mode::Dark;
        let (bg, fg) = if dark {
            (rgb(0x1c1917), rgb(0xf8f8f2))
        } else {
            (rgb(0xf5f5f4), rgb(0x1f1f1f))
        };
        let preview = match &self.image {
            Some(image) => div().size_full().child(
                img(ImageSource::Image(image.clone())).object_fit(ObjectFit::Contain).size_full(),
            ),
            None => div().size_full(),
        };

        div()
            .id("root")
            .key_context("Bracket")
            .track_focus(&self.focus)
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, _, cx| {
                match ev.keystroke.key.as_str() {
                    "t" => this.toggle(cx),
                    "c" => this.copy(cx),
                    "s" => this.save(cx),
                    "r" => this.reload(cx),
                    _ => {}
                }
            }))
            .size_full()
            .flex()
            .flex_col()
            .bg(bg)
            .font_family("JetBrains Mono")
            .text_color(fg)
            .child(div().flex_1().min_h_0().child(preview))
    }
}

fn main() {
    let path = std::env::args().nth(1).map(PathBuf::from);
    application().run(move |cx: &mut App| {
        cx.text_system()
            .add_fonts(vec![std::borrow::Cow::Borrowed(include_bytes!("../assets/JetBrainsMono-Regular.ttf").as_slice())])
            .expect("load font");
        let code = match &path {
            Some(p) => std::fs::read_to_string(p).unwrap_or_else(|e| format!("// {e}")),
            None => cx
                .read_from_clipboard()
                .and_then(|c| c.text())
                .unwrap_or_else(|| "// bracket-ui <file>, or copy some code first".into()),
        };
        let bounds = Bounds::centered(None, size(px(1100.), px(760.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            move |window, cx| {
                let view = cx.new(|cx| Bracket::new(code, path, cx));
                window.focus(&view.read(cx).focus.clone(), cx);
                view
            },
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
