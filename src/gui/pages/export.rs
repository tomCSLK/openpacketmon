//! The dialog of the export ("Exportieren …"): the format, which packets, the choices of CSV and
//! text. The file is written in the background; the dialog shows how far it is and can stop it.

use std::fs::File;
use std::io::BufWriter;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::Ordering;

use eframe::egui::{self, Context, FontId, Rect, RichText, Sense, Ui, WidgetInfo, pos2, vec2};

use crate::config::export::{CsvSeparator, ExportConf, ExportFormat};
use crate::gui::frame::dialog;
use crate::gui::load::Task;
use crate::gui::theme::{self, palette};
use crate::gui::widgets::{self, Kind};
use crate::gui::{App, icons};
use crate::view::export::{self, Picked, Progress, Which};
use crate::view::format;
use crate::view::i18n::Lang;

/// Above this many packets text with layers is very large; the dialog says so
const LARGE: u64 = 100_000;

/// What the dialog is opened with
pub struct Request {
    /// The filters of the list
    pub display: String,
    pub connections: String,
    /// The packets chosen in the list, or the packet of the packet page
    pub picked: Picked,
    /// How many packets the filters of the list show; `None` without a filter
    pub shown: Option<usize>,
    /// Opened on the packet page: "this packet"
    pub single: bool,
}

/// How an export ended
enum Outcome {
    Saved(String),
    Stopped,
    Failed(String),
    /// The file dialog was closed without a file
    NoFile,
}

pub struct State {
    request: Option<Request>,
    which: Which,
    choice: ExportConf,
    /// Packets kept when the dialog opened
    kept: u64,
    job: Task<Outcome>,
    progress: Arc<Progress>,
    /// A file chosen beforehand instead of the file dialog (tests)
    target: Option<PathBuf>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            request: None,
            which: Which::All,
            choice: ExportConf::default(),
            kept: 0,
            job: Task::default(),
            progress: Arc::default(),
            target: None,
        }
    }
}

#[cfg(test)]
impl State {
    /// The file to write instead of asking for one
    pub fn save_to(&mut self, path: PathBuf) {
        self.target = Some(path);
    }

    pub fn is_open(&self) -> bool {
        self.request.is_some()
    }
}

/// Opens the dialog; the choices are those of the last export
pub fn open(app: &mut App, request: Request) {
    let state = &mut app.pages.export;
    if state.job.busy() {
        return;
    }
    let (choice, kept) = {
        let engine = app.engine.lock();
        (
            engine.conf.export,
            engine.packets.as_ref().map_or(0, |s| s.lock().len() as u64),
        )
    };
    state.choice = choice;
    state.kept = kept;
    state.which = if request.single || request.picked.len() > 1 {
        Which::Picked
    } else if request.shown.is_some() {
        Which::Shown
    } else {
        Which::All
    };
    state.request = Some(request);
}

/// The packets of a choice
fn count(state: &State, request: &Request, which: Which) -> u64 {
    match which {
        Which::All => state.kept,
        Which::Shown => request.shown.map_or(state.kept, |n| n as u64),
        Which::Picked => request.picked.len(),
    }
}

/// The dialog while it is open or an export runs
pub fn dialog_of(app: &mut App, ctx: &Context) {
    let t = app.t;
    let state = &mut app.pages.export;
    if let Some(outcome) = state.job.take() {
        let text = match outcome {
            Outcome::Saved(path) => Some(t.get1("gui-saved", "path", path)),
            Outcome::Stopped => Some(t.get("export-stopped")),
            Outcome::Failed(error) => Some(t.get1("gui-save-failed", "error", error)),
            Outcome::NoFile => None,
        };
        if let Some(text) = text {
            state.request = None;
            app.toast(text);
            return;
        }
    }
    let Some(request) = state.request.as_ref() else {
        return;
    };
    let busy = state.job.busy();
    let p = *palette(ctx);
    let mut choice = state.choice;
    let mut which = state.which;
    let mut save = false;
    let mut cancel = false;
    // the choice of the last frame; a click on a choice shows in the next one
    let none = count(state, request, which) == 0;
    let close = dialog(
        ctx,
        "export-dialog",
        t,
        &t.get("export-title"),
        Some(icons::DOWNLOAD),
        |ui| {
            ui.add_enabled_ui(!busy, |ui| {
                widgets::field_label(ui, &t.get("export-format"));
                let formats = [ExportFormat::Pcap, ExportFormat::Csv, ExportFormat::Text];
                let labels = ["PCAP".to_owned(), "CSV".to_owned(), t.get("export-text")];
                let at = formats
                    .iter()
                    .position(|f| *f == choice.format)
                    .unwrap_or(0);
                if let Some(i) = widgets::segmented(ui, &labels, at) {
                    choice.format = formats[i];
                }
                let hint = match choice.format {
                    ExportFormat::Pcap => "export-hint-pcap",
                    ExportFormat::Csv => "export-hint-csv",
                    ExportFormat::Text => "export-hint-text",
                };
                widgets::field_help(ui, &t.get(hint));
                ui.add_space(theme::SP2);

                widgets::field_label(ui, &t.get("export-packets"));
                let all = format::count(t, u128::from(state.kept));
                if option(ui, &t.get1("export-all", "count", all), which == Which::All) {
                    which = Which::All;
                }
                if let Some(shown) = request.shown {
                    let n = format::count(t, shown as u128);
                    if option(
                        ui,
                        &t.get1("export-shown", "count", n),
                        which == Which::Shown,
                    ) {
                        which = Which::Shown;
                    }
                }
                if !request.picked.is_empty() {
                    let text = match request.picked.numbers().next() {
                        Some(number) if request.single => t.get1("export-this", "number", number),
                        _ => t.get1(
                            "export-picked",
                            "count",
                            format::count(t, u128::from(request.picked.len())),
                        ),
                    };
                    if option(ui, &text, which == Which::Picked) {
                        which = Which::Picked;
                    }
                }
                match choice.format {
                    ExportFormat::Csv => {
                        ui.add_space(theme::SP2);
                        widgets::field_label(ui, &t.get("export-separator"));
                        let separators = [CsvSeparator::Comma, CsvSeparator::Semicolon];
                        let labels = [t.get("export-comma"), t.get("export-semicolon")];
                        let at = separators
                            .iter()
                            .position(|s| *s == choice.separator)
                            .unwrap_or(0);
                        if let Some(i) = widgets::segmented(ui, &labels, at) {
                            choice.separator = separators[i];
                        }
                    }
                    ExportFormat::Text => {
                        ui.add_space(theme::SP2);
                        widgets::check(ui, &mut choice.layers, &t.get("export-layers"));
                        widgets::check(ui, &mut choice.bytes, &t.get("export-bytes"));
                        let n = count(state, request, which);
                        if (choice.layers || choice.bytes) && n > LARGE {
                            let n = format::count(t, u128::from(n));
                            ui.label(
                                RichText::new(t.get1("export-large", "count", n))
                                    .size(theme::FS_SM)
                                    .color(p.warn),
                            );
                        }
                    }
                    ExportFormat::Pcap => {}
                }
            });
            if busy {
                ui.add_space(theme::SP2);
                progress_bar(ui, t, &state.progress);
            }
        },
        |ui| {
            ui.add_enabled_ui(!busy && !none, |ui| {
                save = widgets::icon_text_button(
                    ui,
                    Some(icons::DOWNLOAD),
                    &t.get("export-save"),
                    Kind::Primary,
                    false,
                )
                .clicked();
            });
            cancel = widgets::button(ui, t.get("gui-close-cancel"), Kind::Secondary).clicked();
        },
    );
    state.choice = choice;
    state.which = which;
    if close || cancel {
        if busy {
            // the file written so far is removed when the job sees it
            state.progress.cancel.store(true, Ordering::Relaxed);
        } else {
            state.request = None;
        }
        return;
    }
    if save && !busy {
        start(app, ctx);
    }
}

/// The progress of a running export (`.bar`): a line filling with the accent color
fn progress_bar(ui: &mut Ui, t: Lang, progress: &Progress) {
    let p = palette(ui.ctx());
    let done = progress.fraction();
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let percent = done.map_or(0, |d| (d * 100.0).round() as u32);
    ui.label(RichText::new(t.get1("export-running", "percent", percent)).size(theme::FS_SM));
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 6.0), Sense::hover());
    let radius = egui::CornerRadius::same(3);
    ui.painter().rect_filled(rect, radius, p.surface_2);
    let filled = Rect::from_min_size(rect.min, vec2(rect.width() * done.unwrap_or(0.0), 6.0));
    ui.painter().rect_filled(filled, radius, p.accent);
    ui.ctx()
        .request_repaint_after(std::time::Duration::from_millis(100));
}

/// A choice of a group (`.radio`): the mark and its text; returns whether it was clicked
fn option(ui: &mut Ui, text: &str, on: bool) -> bool {
    let p = palette(ui.ctx());
    let galley = ui.painter().layout_no_wrap(
        text.to_owned(),
        FontId::proportional(theme::FS_BASE),
        p.text,
    );
    let height = (theme::FS_BASE * 1.45).max(galley.size().y) + 6.0;
    let (rect, response) = ui.allocate_exact_size(
        vec2(16.0 + theme::SP2 + galley.size().x, height),
        Sense::click(),
    );
    response.widget_info(|| WidgetInfo::selected(egui::Role::RadioButton, true, on, text));
    let middle = rect.center().y;
    widgets::radio_mark(
        ui,
        pos2(rect.left() + 8.0, middle),
        on,
        true,
        response.hovered(),
    );
    let at = pos2(
        rect.left() + 16.0 + theme::SP2,
        middle - galley.size().y / 2.0,
    );
    ui.painter().galley(at, galley, p.text);
    widgets::focus_ring(ui, &response, theme::RADIUS_SM);
    response.clicked()
}

/// Keeps the choices for the next time, asks for the file and writes it in the background
fn start(app: &mut App, ctx: &Context) {
    let t = app.t;
    let state = &mut app.pages.export;
    let Some(request) = state.request.as_ref() else {
        return;
    };
    let choice = state.choice;
    app.engine.lock().conf.export = choice;
    app.engine.store_conf();
    let (engine, index) = (app.engine.clone(), app.index.clone());
    let (display, connections) = (request.display.clone(), request.connections.clone());
    let (which, picked) = (state.which, request.picked.clone());
    let progress = Arc::new(Progress::default());
    state.progress = progress.clone();
    let target = state.target.clone();
    state.job.start(ctx, move || {
        let name = export::file_name(choice.format);
        let extension = export::extension(choice.format);
        let path = target.or_else(|| {
            rfd::FileDialog::new()
                .set_file_name(&name)
                .add_filter(extension.to_uppercase(), &[extension])
                .save_file()
        });
        let Some(path) = path else {
            return Outcome::NoFile;
        };
        let numbers = export::numbers(t, &engine, &index, &display, &connections, which, &picked);
        let (Some(numbers), Some(store)) = (numbers, engine.lock().packets.clone()) else {
            return Outcome::Failed(t.get("export-none"));
        };
        let written = File::create(&path).and_then(|file| {
            let mut out = BufWriter::new(file);
            export::write(t, &store, &numbers, choice, &progress, &mut out)
        });
        match written {
            Ok(true) => Outcome::Saved(path.display().to_string()),
            Ok(false) => {
                let _ = std::fs::remove_file(&path);
                Outcome::Stopped
            }
            Err(e) => {
                let _ = std::fs::remove_file(&path);
                Outcome::Failed(e.to_string())
            }
        }
    });
}
