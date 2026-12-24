use eframe::egui;

struct CarsonApp {
    status: String,
    refresh_count: u32,
}

impl Default for CarsonApp {
    fn default() -> Self {
        Self {
            status: "USB device discovery is not implemented yet.".to_owned(),
            refresh_count: 0,
        }
    }
}

impl eframe::App for CarsonApp {
    fn update(&mut self, context: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("top_bar").show(context, |ui| {
            ui.horizontal(|ui| {
                ui.heading("CarsonADB");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(format!("v{}", env!("CARGO_PKG_VERSION")));
                });
            });
        });

        egui::SidePanel::left("sidebar")
            .resizable(false)
            .default_width(170.0)
            .show(context, |ui| {
                ui.add_space(12.0);
                ui.heading("Workspace");
                ui.add_space(8.0);
                ui.label("▣  Devices");
                ui.label("⌘  Tools");
                ui.label("⚙  Settings");
                ui.with_layout(egui::Layout::bottom_up(egui::Align::Min), |ui| {
                    ui.label("CarsonADB preview");
                    ui.label("Windows desktop");
                });
            });

        egui::CentralPanel::default().show(context, |ui| {
            ui.add_space(12.0);
            ui.heading("Device manager");
            ui.label("Connect an Android device with USB debugging enabled.");
            ui.add_space(18.0);

            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.heading("Connected devices");
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("Refresh").clicked() {
                            self.refresh_count += 1;
                            self.status =
                                "Refresh requested, but USB discovery is not implemented yet."
                                    .to_owned();
                        }
                    });
                });
                ui.add_space(12.0);
                ui.label("No device list is available yet.");
                ui.add_space(6.0);
                ui.weak(&self.status);
                ui.label(format!("Refresh attempts: {}", self.refresh_count));
            });

            ui.add_space(18.0);
            ui.heading("Implementation status");
            egui::Grid::new("feature_status")
                .num_columns(2)
                .spacing([24.0, 8.0])
                .show(ui, |ui| {
                    ui.label("Desktop interface");
                    ui.colored_label(egui::Color32::LIGHT_GREEN, "Ready");
                    ui.end_row();

                    ui.label("ADB packet framing");
                    ui.colored_label(egui::Color32::LIGHT_GREEN, "Implemented");
                    ui.end_row();

                    ui.label("USB device discovery");
                    ui.colored_label(egui::Color32::YELLOW, "In development");
                    ui.end_row();

                    ui.label("ADB authentication");
                    ui.colored_label(egui::Color32::YELLOW, "Not implemented");
                    ui.end_row();

                    ui.label("Interactive shell");
                    ui.colored_label(egui::Color32::YELLOW, "Not implemented");
                    ui.end_row();
                });

            ui.add_space(18.0);
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.label("Security note");
                ui.label(
                    "CarsonADB uses Android's existing ADB authorization model.                      This app does not grant root access or bypass device security.",
                );
            });
        });
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([900.0, 620.0])
            .with_min_inner_size([680.0, 480.0])
            .with_title("CarsonADB"),
        ..Default::default()
    };

    eframe::run_native(
        "CarsonADB",
        options,
        Box::new(|_creation_context| Ok(Box::<CarsonApp>::default())),
    )
}
