use crate::circuit::{Rx, VisualCircuit, VisualColumn, VisualGateFactory};

/// We derive Deserialize/Serialize so we can persist app state on shutdown.
#[derive(serde::Deserialize, serde::Serialize)]
#[serde(default)] // if we add new fields, give them default values when deserializing old state
pub struct QuirkApp {
    main_circuit: VisualCircuit,
}

impl Default for QuirkApp {
    fn default() -> Self {
        let mut default_circuit = VisualCircuit::default();
        default_circuit.columns.push(VisualColumn {
            gates: vec![Some(Box::new(Rx { theta: 1f64 }))],
        });
        Self {
            main_circuit: default_circuit,
        }
    }
}

impl QuirkApp {
    /// Called once before the first frame.
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        // This is also where you can customize the look and feel of egui using
        // `cc.egui_ctx.set_visuals` and `cc.egui_ctx.set_fonts`.

        // Load previous app state (if any).
        // Note that you must enable the `persistence` feature for this to work.
        if let Some(storage) = cc.storage {
            eframe::get_value(storage, eframe::APP_KEY).unwrap_or_default()
        } else {
            Default::default()
        }
    }
}

impl eframe::App for QuirkApp {
    /// Called by the framework to save state before shutdown.
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        eframe::set_value(storage, eframe::APP_KEY, self);
    }

    /// Called each time the UI needs repainting, which may be many times per second.
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        // Put your widgets into a `SidePanel`, `TopBottomPanel`, `CentralPanel`, `Window` or `Area`.
        // For inspiration and more examples, go to https://emilk.github.io/egui

        egui::Panel::top("top_panel").show_inside(ui, |ui| {
            // The top panel is often a good place for a menu bar:

            egui::MenuBar::new().ui(ui, |ui| {
                // NOTE: no File->Quit on web pages!
                let is_web = cfg!(target_arch = "wasm32");
                if !is_web {
                    ui.menu_button("File", |ui| {
                        if ui.button("Quit").clicked() {
                            ui.send_viewport_cmd(egui::ViewportCommand::Close);
                        }
                    });
                    ui.add_space(16.0);
                }

                egui::widgets::global_theme_preference_buttons(ui);
            });
        });

        egui::CentralPanel::default()
            .frame(
                egui::Frame::default()
                    .inner_margin(0.0)
                    .fill(ui.global_style().visuals.panel_fill),
            )
            .show_inside(ui, |ui| {
                ui.vertical(|ui| {
                    toolbox(ui);
                    grid(self, ui);
                });
            });

        egui::Panel::bottom("bottom_panel").show_inside(ui, |ui| {
            ui.columns_const(|[left, right]| {
                powered_by_egui_and_eframe(left);

                right.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    egui::warn_if_debug_build(ui);
                    ui.add(egui::github_link_file!(
                        "https://github.com/s5bug/quirk/blob/main/",
                        "Source code"
                    ));
                });
            });
        });
    }
}

fn toolbox(ui: &mut egui::Ui) {
    egui::ScrollArea::horizontal()
        .id_salt("toolbox_scroll")
        .show(ui, |ui| {
            let mut frame = egui::Frame::new();
            frame.fill = ui.visuals().extreme_bg_color;
            frame.inner_margin = ui.style().spacing.window_margin;
            frame.show(ui, |ui| {
                ui.heading("Toolbox");
                ui.take_available_width();

                egui::Grid::new("toolbox_grid")
                    .min_col_width(40f32)
                    .min_row_height(40f32)
                    .spacing([8f32, 8f32])
                    .show(ui, |ui| {
                        egui::Frame::new().show(ui, Rx::show);
                        egui::Frame::new().show(ui, Rx::show);
                        ui.end_row();

                        egui::Frame::new().show(ui, Rx::show);
                        egui::Frame::new().show(ui, Rx::show);
                        ui.end_row();
                    })
            });
        });
}

fn grid(app: &mut QuirkApp, ui: &mut egui::Ui) {
    egui::ScrollArea::both()
        .id_salt("grid_scroll")
        .show(ui, |ui| {
            let mut frame = egui::Frame::new();
            frame.inner_margin = ui.style().spacing.window_margin;
            frame.show(ui, |ui| {
                egui::Grid::new("main_circuit_grid")
                    .min_col_width(40f32)
                    .min_row_height(40f32)
                    .spacing([8f32, 8f32])
                    .show(ui, |ui| {
                        ui.label("|0>");
                        app.main_circuit.columns[0].gates[0]
                            .as_mut()
                            .unwrap()
                            .show(ui);
                        ui.label("-");
                        ui.end_row();

                        ui.label("|1>");
                        ui.label("-");
                        ui.label("-");
                        ui.end_row();

                        ui.label("|+>");
                        ui.label("-");
                        ui.label("-");
                        ui.end_row();
                    });
            });
            ui.take_available_width();
        });
}

fn powered_by_egui_and_eframe(ui: &mut egui::Ui) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        ui.label("Powered by ");
        ui.hyperlink_to("egui", "https://github.com/emilk/egui");
        ui.label(" and ");
        ui.hyperlink_to(
            "eframe",
            "https://github.com/emilk/egui/tree/master/crates/eframe",
        );
        ui.label(".");
    });
}
