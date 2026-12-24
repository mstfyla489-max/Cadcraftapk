//! WordCraft on Android: the same `WordApp` as the desktop and web builds, in a NativeActivity.
#![cfg(target_os = "android")]

use std::sync::Arc;

use craft::host::Host;
use craft::ui::InstallSpec;
use craft::ui::shell::embed;
use craft::window::system::NoWindows;
use winit::platform::android::activity::AndroidApp;
use wordcraft_engine::Session;
use wordcraft_ui_egui::{Services, WordApp};

struct Shell(WordApp);

impl eframe::App for Shell {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.0.logic(ctx);
    }
    fn raw_input_hook(&mut self, ctx: &egui::Context, _raw: &mut egui::RawInput) {
        embed::before_input(ctx, |out| self.0.frame_input(out));
    }
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.0.ui(ui);
    }
}

#[unsafe(no_mangle)]
fn android_main(android: AndroidApp) {
    android_logger::init_once(android_logger::Config::default().with_max_level(log::LevelFilter::Info).with_tag("WordCraft"));
    let mut options = eframe::NativeOptions::default();
    options.android_app = Some(android);
    let result = eframe::run_native(
        "WordCraft",
        options,
        Box::new(|cc| {
            let lang = wordcraft_ui_egui::i18n::Lang::from_pref("");
            let spec = InstallSpec::new(craft::host::target::ShellInfo::current(), Arc::new(NoWindows)).app_id("wordcraft");
            if let Err(e) = embed::install(&cc.egui_ctx, spec, &wordcraft_ui_egui::ui_fonts(lang)) {
                log::error!("the UI runtime did not install: {e:?}");
            }
            let host = Arc::new(Host::builder(wordcraft_ui_egui::APP).i18n(wordcraft_ui_egui::i18n::catalogs()).lang(lang.craft_lang()).build());
            let mut session = Session::new(wordcraft_engine::doc::Document::new());
            session.system_region = wordcraft_ui_egui::i18n::system_region();
            let mut app = WordApp::new(session, Services::default()).with_host(host);
            app.autosave = false;
            let doc = app.session.normal_document();
            app.session.set_document(doc);
            Ok(Box::new(Shell(app)))
        }),
    );
    if let Err(e) = result {
        log::error!("WordCraft failed to start: {e}");
    }
}
