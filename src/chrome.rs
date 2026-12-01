//! Barra superior (menús + herramientas), barra de estado y diálogos.

use crate::plugins::run::Kind;
use crate::actions::Action;
use crate::app::{Modal, State, StatusKind};
use crate::diagnostics;
use crate::layout::{self, Panel, Preset, Tab};
use crate::theme::{self, Palette};
use crate::widgets;
use egui::{Button, Margin, RichText};
use egui_dock::DockState;
use egui_phosphor::regular as icon;

fn menu_item(ui: &mut egui::Ui, ic: &str, text: &str, shortcut: &str) -> bool {
    let b = Button::new(format!("{ic}  {text}")).shortcut_text(RichText::new(shortcut).small());
    let clicked = ui.add(b).clicked();
    if clicked {
        ui.close();
    }
    clicked
}

fn menu_check(ui: &mut egui::Ui, on: bool, text: &str, shortcut: &str) -> bool {
    let ic = if on { icon::CHECK_SQUARE } else { icon::SQUARE };
    menu_item(ui, ic, text, shortcut)
}

/// Entradas de exportación, comunes al menú Archivo y al botón de la barra.
fn export_items(ui: &mut egui::Ui, a: &mut Vec<Action>, plugins: &[PluginExport]) {
    if menu_item(ui, icon::FILE_PDF, "PDF…", "Ctrl+E") {
        a.push(Action::Export("pdf".into()))
    }
    if menu_item(ui, icon::FILE_PDF, "PDF/A-2b (archival)…", "") {
        a.push(Action::Export("pdfa".into()))
    }
    if menu_item(ui, icon::FILE_PNG, "PNG…", "") {
        a.push(Action::Export("png".into()))
    }
    if menu_item(ui, icon::FILE_SVG, "SVG…", "") {
        a.push(Action::Export("svg".into()))
    }
    if !plugins.is_empty() {
        ui.separator();
    }
    for (plugin, id, name) in plugins {
        if menu_item(ui, icon::PUZZLE_PIECE, &format!("{name}…"), "") {
            a.push(Action::PluginRun {
                plugin: plugin.clone(),
                kind: Kind::Export,
                id: id.clone(),
            })
        }
    }
}

/// Exportador de un plugin: (plugin, id, nombre).
type PluginExport = (String, String, String);

pub fn top_bar(st: &mut State, dock: &DockState<Tab>, ui: &mut egui::Ui) {
    let pal = theme::palette(ui.ctx());
    let exports: Vec<PluginExport> = st
        .plugins
        .tools(Kind::Export)
        .map(|(p, t)| (p.id().to_string(), t.id.clone(), t.name.clone()))
        .collect();
    let a = &mut st.actions;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        ui.label(RichText::new("typst").strong().size(15.0).color(pal.accent));
        ui.add_space(8.0);

        ui.menu_button("File", |ui| {
            ui.set_min_width(240.0);
            if menu_item(ui, icon::FILE_PLUS, "New", "Ctrl+N") {
                a.push(Action::NewDoc)
            }
            if menu_item(ui, icon::FOLDER_PLUS, "New project…", "Ctrl+Shift+N") {
                a.push(Action::NewProject)
            }
            if menu_item(ui, icon::ARTICLE, "New from template…", "Ctrl+Shift+T") {
                a.push(Action::ShowPanel(Panel::Templates))
            }
            if menu_item(ui, icon::FOLDER_OPEN, "Open…", "Ctrl+O") {
                a.push(Action::Open)
            }
            if menu_item(ui, icon::FOLDER, "Open folder…", "") {
                a.push(Action::PickFolder)
            }
            if menu_item(ui, icon::DOWNLOAD_SIMPLE, "Import…", "") {
                a.push(Action::Import)
            }
            ui.separator();
            if menu_item(ui, icon::FLOPPY_DISK, "Save", "Ctrl+S") {
                a.push(Action::Save)
            }
            if menu_item(ui, icon::FLOPPY_DISK_BACK, "Save as…", "Ctrl+Shift+S") {
                a.push(Action::SaveAs)
            }
            ui.separator();
            export_items(ui, a, &exports);
            ui.separator();
            if menu_item(ui, icon::X, "Close tab", "Ctrl+W") {
                a.push(Action::CloseCurrent)
            }
        });
        ui.menu_button("Edit", |ui| {
            ui.set_min_width(240.0);
            if menu_item(ui, icon::MAGNIFYING_GLASS, "Find", "Ctrl+F") {
                a.push(Action::Find)
            }
            if menu_item(ui, icon::ARROW_BEND_DOWN_RIGHT, "Go to line…", "Ctrl+G") {
                a.push(Action::GotoLinePrompt)
            }
            ui.separator();
            if menu_check(ui, st.prefs.wrap, "Word wrap", "Alt+Z") {
                a.push(Action::ToggleWrap)
            }
            if menu_item(ui, icon::TEXT_AA, "Increase font size", "Ctrl+=") {
                a.push(Action::FontDelta(1.0))
            }
            if menu_item(ui, icon::TEXT_AA, "Decrease font size", "Ctrl+-") {
                a.push(Action::FontDelta(-1.0))
            }
            if menu_item(ui, icon::TEXT_AA, "Default font size", "Ctrl+0") {
                a.push(Action::FontReset)
            }
        });
        ui.menu_button("View", |ui| {
            ui.set_min_width(260.0);
            for p in Panel::ALL {
                if menu_check(ui, layout::has_panel(dock, p), p.title(), p.shortcut()) {
                    a.push(Action::TogglePanel(p))
                }
            }
            ui.separator();
            ui.menu_button(format!("{}  Layout", icon::LAYOUT), |ui| {
                ui.set_min_width(280.0);
                for preset in Preset::ALL {
                    if menu_item(ui, preset.icon(), preset.label(), "") {
                        a.push(Action::ApplyPreset(preset))
                    }
                }
            });
            ui.separator();
            if menu_check(ui, st.prefs.format_bar, "Format bar", "") {
                a.push(Action::ToggleFormatBar)
            }
            if menu_check(ui, st.prefs.auto_compile, "Compile while typing", "") {
                a.push(Action::ToggleAuto)
            }
            if menu_check(ui, st.prefs.auto_save, "Autosave", "") {
                a.push(Action::ToggleAutoSave)
            }
            let pinned = st.pinned.is_some();
            if (pinned || st.docs.cur().path.is_some())
                && menu_check(ui, pinned, "Pin preview", "")
            {
                a.push(Action::TogglePin)
            }
            if menu_check(ui, pal.dark, "Dark theme", "") {
                a.push(Action::ToggleTheme)
            }
        });
        ui.menu_button("Help", |ui| {
            ui.set_min_width(200.0);
            if menu_item(ui, icon::INFO, "About", "") {
                a.push(Action::About)
            }
        });

        widgets::vsep(ui, &pal);

        if widgets::icon_button(ui, icon::FILE_PLUS, "New  (Ctrl+N)").clicked() {
            a.push(Action::NewDoc)
        }
        if widgets::icon_button(ui, icon::FOLDER_OPEN, "Open  (Ctrl+O)").clicked() {
            a.push(Action::Open)
        }
        let modified = st.docs.cur().modified();
        ui.add_enabled_ui(modified || st.docs.cur().path.is_none(), |ui| {
            if widgets::icon_button(ui, icon::FLOPPY_DISK, "Save  (Ctrl+S)").clicked() {
                a.push(Action::Save)
            }
        });

        widgets::vsep(ui, &pal);

        if widgets::accent_button(ui, &pal, &format!("{}  Compile", icon::PLAY))
            .on_hover_text("F5")
            .clicked()
        {
            a.push(Action::Compile);
        }
        if widgets::icon_toggle(
            ui,
            st.prefs.auto_compile,
            icon::LIGHTNING,
            "Compile while typing",
        )
        .clicked()
        {
            a.push(Action::ToggleAuto);
        }
        ui.menu_button(RichText::new(format!("{}  Export", icon::EXPORT)), |ui| {
            ui.set_min_width(220.0);
            export_items(ui, a, &exports);
        });

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let theme_icon = if pal.dark { icon::SUN } else { icon::MOON };
            if widgets::icon_button(ui, theme_icon, "Toggle theme").clicked() {
                a.push(Action::ToggleTheme)
            }
            ui.menu_button(RichText::new(icon::LAYOUT).size(16.0), |ui| {
                ui.set_min_width(280.0);
                widgets::section_label(ui, &pal, "Layout");
                for preset in Preset::ALL {
                    if menu_item(ui, preset.icon(), preset.label(), "") {
                        a.push(Action::ApplyPreset(preset))
                    }
                }
            })
            .response
            .on_hover_text("Panel layout");
            widgets::vsep(ui, &pal);
            for p in [
                Panel::Problems,
                Panel::Preview,
                Panel::Snippets,
                Panel::Templates,
                Panel::Files,
                Panel::Scratch,
                Panel::Plugins,
                Panel::Symbols,
                Panel::Outline,
            ] {
                let on = layout::has_panel(dock, p);
                if widgets::icon_toggle(ui, on, p.icon(), p.title()).clicked() {
                    a.push(Action::TogglePanel(p));
                }
            }
            widgets::vsep(ui, &pal);
            if widgets::icon_toggle(ui, st.prefs.format_bar, icon::TEXT_AA, "Format bar")
                .clicked()
            {
                a.push(Action::ToggleFormatBar);
            }
        });
    });
    // Fila de formato fija: tipografía y párrafo (ver `formatbar::docked`).
    if st.prefs.format_bar {
        ui.separator();
        crate::formatbar::docked(st, ui);
    }
}

pub fn status_bar(st: &mut State, ui: &mut egui::Ui) {
    let pal = theme::palette(ui.ctx());
    let doc = st.docs.cur();
    // Estado de compilación: el del documento principal (el fijado si lo hay).
    let main = st.pinned.filter(|&id| st.docs.get(id).is_some()).unwrap_or(doc.id);
    let built = st.compiler.built.get(&main);
    let (errors, warnings) = built
        .map(|b| diagnostics::count(&b.diagnostics))
        .unwrap_or((0, 0));
    let compiling = st.compiler.in_flight.is_some_and(|k| k.doc == main);

    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 10.0;
        // Estado de compilación.
        if compiling {
            ui.add(egui::Spinner::new().size(12.0).color(pal.accent));
            ui.label(RichText::new("Compiling…").small().color(pal.text_dim));
        } else if let Some(b) = built {
            let (ic, color, text) = if errors > 0 {
                (icon::X_CIRCLE, pal.err, "Compilation error".to_string())
            } else {
                let pages = st.preview.page_count();
                let p = if pages == 1 { "page" } else { "pages" };
                (
                    icon::CHECK_CIRCLE,
                    pal.ok,
                    format!("{pages} {p} · {} ms", b.ms),
                )
            };
            ui.label(RichText::new(format!("{ic} {text}")).small().color(color));
        } else {
            ui.label(
                RichText::new(format!("{} Not compiled", icon::CIRCLE_DASHED))
                    .small()
                    .color(pal.text_faint),
            );
        }
        // Contadores → panel Problemas.
        let counts = RichText::new(format!(
            "{} {errors}   {} {warnings}",
            icon::X_CIRCLE,
            icon::WARNING
        ))
        .small()
        .color(if errors > 0 {
            pal.err
        } else if warnings > 0 {
            pal.warn
        } else {
            pal.text_faint
        });
        if ui
            .add(Button::new(counts).frame_when_inactive(false))
            .on_hover_text("Problems")
            .clicked()
        {
            st.actions.push(Action::TogglePanel(Panel::Problems));
        }
        // Mensaje transitorio.
        if let Some((msg, kind)) = st.status.visible() {
            let color = match kind {
                StatusKind::Ok => pal.ok,
                StatusKind::Err => pal.err,
                StatusKind::Info => pal.text_dim,
            };
            ui.label(RichText::new(msg).small().color(color));
        }

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            if let Some(v) = &st.typst_version {
                ui.label(RichText::new(v).small().color(pal.text_faint));
                widgets::vsep(ui, &pal);
            }
            let wrap_txt = if st.prefs.wrap {
                "Wrap: on"
            } else {
                "Wrap: off"
            };
            if ui
                .add(Button::new(RichText::new(wrap_txt).small()).frame_when_inactive(false))
                .on_hover_text("Word wrap (Alt+Z)")
                .clicked()
            {
                st.actions.push(Action::ToggleWrap);
            }
            ui.menu_button(
                RichText::new(format!("{} {:.0}", icon::TEXT_AA, st.prefs.font_size)).small(),
                |ui| {
                    if menu_item(ui, icon::PLUS, "Increase", "Ctrl+=") {
                        st.actions.push(Action::FontDelta(1.0))
                    }
                    if menu_item(ui, icon::MINUS, "Decrease", "Ctrl+-") {
                        st.actions.push(Action::FontDelta(-1.0))
                    }
                    if menu_item(ui, icon::ARROW_COUNTER_CLOCKWISE, "Reset", "Ctrl+0") {
                        st.actions.push(Action::FontReset)
                    }
                },
            );
            widgets::vsep(ui, &pal);
            let (lines, words) = st.stats.get(doc);
            ui.label(
                RichText::new(format!("{lines} lines · {words} words"))
                    .small()
                    .color(pal.text_faint),
            );
            if let Some(c) = st.editor.cursor {
                let (l, col) = st.stats.line_col(doc, c);
                let r = ui.add(
                    Button::new(RichText::new(format!("Ln {l}, Col {col}")).small())
                        .frame_when_inactive(false),
                );
                if r.on_hover_text("Go to line (Ctrl+G)").clicked() {
                    st.actions.push(Action::GotoLinePrompt);
                }
            }
            if doc.modified() {
                ui.label(
                    RichText::new(format!("{} unsaved", icon::DOT_OUTLINE))
                        .small()
                        .color(pal.warn),
                );
            }
        });
    });
}

fn ui_enter(ctx: &egui::Context) -> bool {
    ctx.input(|i| i.key_pressed(egui::Key::Enter))
}

pub fn modals(st: &mut State, ctx: &egui::Context) {
    let pal = theme::palette(ctx);
    let Some(modal) = st.modal.as_mut() else {
        return;
    };
    let mut close = false;
    match modal {
        Modal::ConfirmClose(id) => {
            let id = *id;
            let name = st.docs.get(id).map(|d| d.fname()).unwrap_or_default();
            widgets::modal(ctx, "confirm-close", 400.0, |ui| {
                widgets::modal_header_tinted(
                    ui,
                    &pal,
                    icon::WARNING,
                    pal.warn,
                    &format!("Save changes to “{name}”?"),
                    Some("If you don't save them, they will be lost."),
                );
                widgets::modal_footer(ui, |ui| {
                    if widgets::primary_button(ui, &pal, "Save", true).clicked() {
                        st.actions.push(Action::SaveAndClose(id));
                        close = true;
                    }
                    if widgets::secondary_button(ui, &pal, "Don't save").clicked() {
                        st.actions.push(Action::Discard(id));
                        close = true;
                    }
                    if widgets::secondary_button(ui, &pal, "Cancel").clicked()
                        || ui.input(|i| i.key_pressed(egui::Key::Escape))
                    {
                        close = true;
                    }
                });
            });
        }
        Modal::ConfirmDelete(path) => {
            let path = path.clone();
            let name = path
                .file_name()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_else(|| path.display().to_string());
            widgets::modal(ctx, "confirm-delete", 400.0, |ui| {
                widgets::modal_header_tinted(
                    ui,
                    &pal,
                    icon::TRASH,
                    pal.err,
                    &format!("Delete “{name}”?"),
                    Some("It is deleted from disk and cannot be undone."),
                );
                widgets::modal_footer(ui, |ui| {
                    if widgets::danger_button(ui, &pal, "Delete").clicked() {
                        crate::files::delete_path(st, &path);
                        close = true;
                    }
                    if widgets::secondary_button(ui, &pal, "Cancel").clicked()
                        || ui.input(|i| i.key_pressed(egui::Key::Escape))
                    {
                        close = true;
                    }
                });
            });
        }
        Modal::GotoLine(input) => {
            widgets::modal(ctx, "goto-line", 320.0, |ui| {
                widgets::modal_header(
                    ui,
                    &pal,
                    icon::ARROW_BEND_DOWN_RIGHT,
                    "Go to line",
                    Some("Line and, optionally, column: 42 or 42:7."),
                );
                let r = ui.add(
                    egui::TextEdit::singleline(input)
                        .hint_text("line[:column]")
                        .margin(widgets::FIELD_MARGIN)
                        .desired_width(f32::INFINITY),
                );
                r.request_focus();
                let go = widgets::modal_footer(ui, |ui| {
                    let go = widgets::primary_button(ui, &pal, "Go", true).clicked();
                    if widgets::secondary_button(ui, &pal, "Cancel").clicked() {
                        close = true;
                    }
                    go
                });
                if go || ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    let mut it = input
                        .split([':', ','])
                        .map(|s| s.trim().parse::<usize>().ok());
                    if let Some(Some(line)) = it.next() {
                        let col = it.next().flatten().unwrap_or(1);
                        st.actions.push(Action::JumpTo {
                            line: line.max(1),
                            col: col.max(1),
                        });
                    }
                    close = true;
                }
                if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                    close = true;
                }
            });
        }
        Modal::NewProject(np) => {
            close = crate::project::show(ctx, &pal, np, &mut st.actions);
        }
        Modal::Export(d) => {
            let (title, what) = match d.fmt.as_str() {
                "pdf" => ("Export PDF", "a PDF"),
                "pdfa" => ("Export PDF/A-2b", "a PDF/A-2b, for archiving"),
                "png" => ("Export PNG", "one PNG image per page"),
                _ => ("Export SVG", "one SVG per page"),
            };
            let parsed = crate::engine::parse_pages(&d.pages, d.total);
            let png = d.fmt == "png";
            let go = widgets::modal(ctx, "export", 380.0, |ui| {
                widgets::modal_header(
                    ui,
                    &pal,
                    icon::EXPORT,
                    title,
                    Some(&format!("Saves {what}.")),
                );
                ui.label(RichText::new("Pages").small().color(pal.text_dim));
                let r = ui.add(
                    egui::TextEdit::singleline(&mut d.pages)
                        .hint_text("all · e.g. 1-3, 5, 8-")
                        .margin(widgets::FIELD_MARGIN)
                        .desired_width(f32::INFINITY),
                );
                r.request_focus();
                match &parsed {
                    Err(e) => {
                        ui.label(RichText::new(e).small().color(pal.err));
                    }
                    Ok(v) => {
                        let msg = match (v.len(), d.total) {
                            (0, 0) => "All pages".to_string(),
                            (0, n) => format!("All pages ({n})"),
                            (1, _) => "1 page".to_string(),
                            (k, _) => format!("{k} pages"),
                        };
                        ui.label(RichText::new(msg).small().color(pal.text_dim));
                        if !v.is_empty() && !png && d.fmt != "svg" {
                            ui.label(
                                RichText::new(
                                    "With a page range, the PDF has no accessibility tags.",
                                )
                                .small()
                                .color(pal.text_faint),
                            );
                        }
                    }
                }
                if png {
                    ui.add_space(4.0);
                    ui.label(RichText::new("Resolution").small().color(pal.text_dim));
                    ui.horizontal(|ui| {
                        for ppi in [144, 300, 600] {
                            if ui
                                .selectable_label(d.ppi == ppi, format!("{ppi} ppi"))
                                .clicked()
                            {
                                d.ppi = ppi;
                            }
                        }
                    });
                }
                widgets::modal_footer(ui, |ui| {
                    let go =
                        widgets::primary_button(ui, &pal, "Exportar…", parsed.is_ok()).clicked();
                    if widgets::secondary_button(ui, &pal, "Cancel").clicked() {
                        close = true;
                    }
                    go
                })
            })
            .inner;
            let enter = ui_enter(ctx);
            if let Ok(pages) = &parsed
                && (go || enter)
            {
                st.actions.push(Action::ExportRun {
                    fmt: d.fmt.clone(),
                    ppi: png.then_some(d.ppi),
                    pages: pages.clone(),
                });
                close = true;
            }
            if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
                close = true;
            }
        }
        Modal::About => {
            let r = widgets::modal(ctx, "about", 420.0, |ui| {
                widgets::modal_header(
                    ui,
                    &pal,
                    icon::INFO,
                    "Grammata",
                    Some("Typst editor in Rust + egui, with a preview of the real PDF."),
                );
                let v = st
                    .typst_version
                    .as_deref()
                    .unwrap_or("typst not found in PATH");
                ui.label(
                    RichText::new(format!("Compiler: {v}"))
                        .small()
                        .color(pal.text_dim),
                );
                ui.label(
                    RichText::new("PDF rendering: hayro · Icons: Phosphor")
                        .small()
                        .color(pal.text_dim),
                );
                ui.add_space(10.0);
                widgets::section_label(ui, &pal, "Shortcuts");
                egui::Grid::new("shortcuts")
                    .num_columns(2)
                    .spacing([16.0, 3.0])
                    .show(ui, |ui| {
                        for (k, d) in SHORTCUTS {
                            ui.label(RichText::new(*k).monospace().small().color(pal.text));
                            ui.label(RichText::new(*d).small().color(pal.text_dim));
                            ui.end_row();
                        }
                    });
                widgets::modal_footer(ui, |ui| {
                    widgets::secondary_button(ui, &pal, "Close").clicked()
                })
            });
            if r.inner || r.should_close() {
                close = true;
            }
        }
        // Lo dibuja `snippets::edit_modal` desde `App::ui`.
        Modal::EditSnippet(_) => {}
    }
    if close {
        st.modal = None;
    }
}

const SHORTCUTS: &[(&str, &str)] = &[
    ("Ctrl+N / O / S", "new · open · save"),
    ("Ctrl+Shift+N", "new project"),
    ("Ctrl+W", "close tab"),
    ("Ctrl+Tab / Ctrl+PgUp", "switch tab"),
    ("Ctrl+1…9", "go to tab n"),
    ("F5", "compile"),
    ("Ctrl+E", "export PDF"),
    ("Ctrl+B / I / U", "bold · italic · underline"),
    ("Ctrl+F · F3", "find · next"),
    ("Ctrl+G", "go to line"),
    ("Ctrl+Space", "autocomplete"),
    ("Ctrl+Shift+O / V / M", "outline · preview · problems"),
    (
        "Ctrl+Shift+Y / I / T / F / B",
        "symbols · snippets · templates · files · scratchpad",
    ),
    ("Ctrl+= / - / 0", "font size"),
    ("Ctrl+wheel", "preview zoom"),
];

/// Marco de la barra superior.
pub fn top_frame(pal: &Palette) -> egui::Frame {
    egui::Frame::new().fill(pal.chrome).inner_margin(Margin {
        left: 10,
        right: 8,
        top: 5,
        bottom: 5,
    })
}

pub fn status_frame(pal: &Palette) -> egui::Frame {
    egui::Frame::new().fill(pal.chrome).inner_margin(Margin {
        left: 10,
        right: 10,
        top: 3,
        bottom: 3,
    })
}
