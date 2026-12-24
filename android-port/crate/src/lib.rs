//! CADCraft on Android: the same `CadApp` as the desktop and web builds, in a NativeActivity.
#![cfg(target_os = "android")]

use cadcraft_engine::Session;
use cadcraft_ui_egui::{CadApp, Services};
use winit::platform::android::activity::AndroidApp;

struct Shell(CadApp);

impl eframe::App for Shell {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.0.logic(ctx);
        self.0.close_path(ctx);
    }
    fn raw_input_hook(&mut self, ctx: &egui::Context, raw: &mut egui::RawInput) {
        self.0.raw_input_hook(ctx, raw);
        self.0.before_input(ctx);
    }
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        storage.set_string(cadcraft_ui_egui::PREFS_KEY, self.0.prefs_json());
    }
    fn persist_egui_memory(&self) -> bool {
        false
    }
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.0.ui(ui);
    }
}

fn hooks() {
        cadcraft_engine::cmd::file::set_io(cadcraft_engine::cmd::file::IoHooks {
            read: |b, name| cadcraft_io::read(b, name).map_err(|e| e.to_string()),
            write: |d, name| cadcraft_io::write(d, name).map_err(|e| e.to_string()),
            plot: Some(|d, space, opts| cadcraft_io::plotter::plot(d, space, opts).map_err(|e| e.to_string())),
        });
        // The same writers, with what an image draws short of the drawing (dashed lines past the
        // dash limit), so EXPORT, SAVEAS and PLOT can say so.
        cadcraft_engine::cmd::file::set_noted_io(cadcraft_engine::cmd::file::NotedIo {
            write: |d, name, background| {
                let background = match background {
                    cadcraft_engine::cmd::file::ImageBackground::Transparent => cadcraft_io::svg::SvgBackground::Transparent,
                    cadcraft_engine::cmd::file::ImageBackground::White => cadcraft_io::svg::SvgBackground::White,
                };
                cadcraft_io::write_framed_noted_with_background(d, name, None, background).map_err(|e| e.to_string())
            },
            plot: |d, space, opts| cadcraft_io::plotter::plot_noted(d, space, opts).map_err(|e| e.to_string()),
        });
        cadcraft_engine::cmd::file::set_image_decoder(|b| cadcraft_io::raster::decode(b).map_err(|e| e.to_string()));
        cadcraft_engine::cmd::file::set_write_as(|d, name, o| {
            cadcraft_io::write_with(d, name, &cadcraft_io::SaveOptions { version: o.version, binary: o.binary }).map_err(|e| e.to_string())
        });
        cadcraft_engine::cmd::exchange::set_pdf_import(|bytes, options| cadcraft_io::pdf_read::read_json(bytes, options).map_err(|e| e.to_string()));
        // AutoLISP's entget, entmake and entmod see entities as DXF groups.
        cadcraft_engine::cmd::file::set_entity_codec(cadcraft_engine::cmd::file::EntityCodec {
            groups: cadcraft_io::entity_groups,
            entity: cadcraft_io::entity_from_groups,
        });
        // ... and one record after an entity's own (an INSERT's ATTRIBs and SEQEND) for `entnext`.
        cadcraft_engine::cmd::file::set_entity_sub_record(cadcraft_io::entity_sub_record);
        // ... and non-graphic objects (tables, dictionaries, layouts) as DXF records.
        cadcraft_engine::cmd::file::set_object_records(cadcraft_io::object_records);
        // What a DXF before 2007 leaves out for its proxies' string streams (#3229).
        cadcraft_engine::cmd::file::set_proxies_lost(cadcraft_io::proxies_lost);
        cadcraft_engine::cmd::file::set_dwg_compat_lost(cadcraft_io::dwg_compat_lost);
        cadcraft_engine::cmd::file::set_dwg_notes(cadcraft_io::dwg_notes);
}

#[unsafe(no_mangle)]
fn android_main(android: AndroidApp) {
    android_logger::init_once(android_logger::Config::default().with_max_level(log::LevelFilter::Info).with_tag("CADCraft"));
    hooks();
    // Drawings are saved in the app's own folder: Android/data/<package>/files.
    let dir = android.external_data_path().or_else(|| android.internal_data_path()).unwrap_or_default();
    let mut options = eframe::NativeOptions::default();
    options.persistence_path = Some(dir.join("app.ron"));
    options.android_app = Some(android);
    let result = eframe::run_native(
        "CADCraft",
        options,
        Box::new(move |cc| {
            cadcraft_ui_egui::framework::install_headless(&cc.egui_ctx);
            let services = Services { pick_save: Some(Box::new(move |name: &str| Some(dir.join(name).display().to_string()))), ..Services::default() };
            let mut app = CadApp::new(Session::new(), services);
            if let Some(prefs) = cc.storage.and_then(|s| s.get_string(cadcraft_ui_egui::PREFS_KEY)) {
                app.load_prefs(&prefs);
            }
            if let Some(rs) = &cc.wgpu_render_state {
                app.set_wgpu(rs, None);
            }
            Ok(Box::new(Shell(app)))
        }),
    );
    if let Err(e) = result {
        log::error!("CADCraft failed to start: {e}");
    }
}
