//! WordCraft on Android: the same `WordApp` as the desktop and web builds, in a NativeActivity.
#![cfg(target_os = "android")]

use std::sync::Arc;

use craft::dialogs::service::{FilePanels, FileService};
use craft::host::{Host, Wake};
use craft::platform::clipboard::{Clipboard, ClipboardError, EventClipboard, Flavor, TEXT};
use craft::ui::InstallSpec;
use craft::ui::shell::embed;
use craft::window::system::NoWindows;
use winit::platform::android::activity::AndroidApp;
use wordcraft_engine::Session;
use wordcraft_ui_egui::{Services, WordApp};

mod permissions;

/// Where the chosen interface language is kept between launches.
const LANGUAGE_KEY: &str = "ui.language";

struct Shell {
    app: WordApp,
    /// The file dialogs: WordCraft's own built-in file browser.
    panels: FilePanels,
}

impl eframe::App for Shell {
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        let current = self.app.run("ui.language", serde_json::json!({}));
        if let Ok(value) = current
            && let Some(code) = value["language"].as_str()
        {
            storage.set_string(LANGUAGE_KEY, code.to_string());
        }
    }
    fn logic(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        self.app.logic(ctx);
        self.panels.pump_with(self.app.dialog_host_mut(), Some(&*frame));
    }
    fn raw_input_hook(&mut self, ctx: &egui::Context, _raw: &mut egui::RawInput) {
        embed::before_input(ctx, |out| self.app.frame_input(out));
    }
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        self.app.ui(ui);
        self.panels.pump_with(self.app.dialog_host_mut(), Some(&*frame));
    }
}

#[unsafe(no_mangle)]
fn android_main(android: AndroidApp) {
    android_logger::init_once(android_logger::Config::default().with_max_level(log::LevelFilter::Info).with_tag("WordCraft"));
    permissions::request(&android);
    let mut options = eframe::NativeOptions::default();
    options.persistence_path = android.internal_data_path().map(|dir| dir.join("app.ron"));
    options.android_app = Some(android);
    let result = eframe::run_native(
        "WordCraft",
        options,
        Box::new(|cc| {
            // Arabic unless the user has picked another language in File > Options.
            let chosen = cc.storage.and_then(|s| s.get_string(LANGUAGE_KEY)).unwrap_or_else(|| "ar".into());
            let lang = wordcraft_ui_egui::i18n::Lang::from_pref(&chosen);
            let frames = cc.egui_ctx.clone();
            let copies = cc.egui_ctx.clone();
            let clipboard = EventClipboard::new(move || frames.cumulative_frame_nr(), move |flavors: &[Flavor]| {
                let (index, text) = flavors.iter().enumerate().find(|(_, f)| f.mime == TEXT).ok_or(ClipboardError::NoFormat)?;
                copies.copy_text(String::from_utf8_lossy(&text.data).into_owned());
                Ok(index)
            });
            let spec = InstallSpec::new(craft::host::target::ShellInfo::current(), Arc::new(NoWindows))
                .app_id("wordcraft")
                .clipboard(Clipboard::new(clipboard));
            if let Err(e) = embed::install(&cc.egui_ctx, spec, &wordcraft_ui_egui::ui_fonts(lang)) {
                log::error!("the UI runtime did not install: {e:?}");
            }
            let ctx = cc.egui_ctx.clone();
            let (files, panels) = FileService::new(Wake::new(move || ctx.request_repaint()));
            let host = Arc::new(Host::builder(wordcraft_ui_egui::APP).files(Arc::new(files)).i18n(wordcraft_ui_egui::i18n::catalogs()).lang(lang.craft_lang()).build());
            let mut session = Session::new(wordcraft_engine::doc::Document::new());
            session.system_region = wordcraft_ui_egui::i18n::system_region();
            // Open and Save start in the tablet's Documents folder.
            session.prefs.default_file_location = Some("/storage/emulated/0/Documents".into());
            let mut app = WordApp::new(session, Services::default()).with_host(host).with_fallback_chooser(true);
            app.autosave = false;
            if let Err(e) = app.run("ui.language", serde_json::json!({ "value": chosen })) {
                log::warn!("interface language: {e}");
            }
            let doc = app.session.normal_document();
            app.session.set_document(doc);
            Ok(Box::new(Shell { app, panels }))
        }),
    );
    if let Err(e) = result {
        log::error!("WordCraft failed to start: {e}");
    }
}
