use eframe::egui;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Devices,
    Tools,
    Settings,
}

struct CarsonApp {
    page: Page,
    status: String,
    refresh_count: u32,
    command: String,
    console_history: Vec<String>,
}

impl Default for CarsonApp {
    fn default() -> Self {
        Self {
            page: Page::Devices,
            status: "USB device discovery is not implemented yet.".to_owned(),
            refresh_count: 0,
            command: String::new(),
            console_history: vec![
                "CarsonADB console ready. Type 'help' to see available commands.".to_owned(),
            ],
        }
    }
}

impl CarsonApp {
    fn run_command(&mut self) {
        let command = self.command.trim().to_owned();
        if command.is_empty() {
            return;
        }

        self.console_history.push(format!("> {command}"));
        self.command.clear();

        let mut parts = command.split_whitespace();
        let name = parts.next().unwrap_or_default().to_ascii_lowercase();
        let response = match name.as_str() {
            "help" => Some(
                "Built-in commands:\n  help       Show this help\n  clear      Clear console output\n  version    Show CarsonADB version\n  status     Show implementation status\n  devices    List USB devices (not implemented yet)\n  shell      Open an Android shell (not implemented yet)".to_owned(),
            ),
            "clear" => {
                self.console_history.clear();
                self.console_history
                    .push("Console cleared.".to_owned());
                return;
            }
            "version" => Some(format!("CarsonADB v{}", env!("CARGO_PKG_VERSION"))),
            "status" => Some(
                "UI: ready | ADB packet framing: implemented | USB discovery: pending | ADB authentication: pending | shell: pending".to_owned(),
            ),
            "devices" => Some(
                "USB device discovery is not implemented yet; no device scan was performed."
                    .to_owned(),
            ),
            "shell" => Some(
                "Android shell is not available yet. USB transport and ADB authentication must be implemented first."
                    .to_owned(),
            ),
            _ => Some(format!(
                "Unknown CarsonADB command: '{name}'. Type 'help' for available commands."
            )),
        };

        if let Some(response) = response {
            self.console_history.push(response);
        }
    }

    fn show_sidebar(&mut self, ui: &mut egui::Ui) {
        ui.add_space(12.0);
        ui.heading("Workspace");
        ui.add_space(8.0);

        if ui
            .selectable_label(self.page == Page::Devices, "▣  Devices")
            .clicked()
        {
            self.page = Page::Devices;
        }
        if ui
            .selectable_label(self.page == Page::Tools, "⌘  Tools")
            .clicked()
        {
            self.page = Page::Tools;
        }
        if ui
            .selectable_label(self.page == Page::Settings, "⚙  Settings")
            .clicked()
        {
            self.page = Page::Settings;
        }

        ui.with_layout(egui::Layout::bottom_up(egui::Align::Min), |ui| {
            ui.label("CarsonADB preview");
            ui.label("Windows desktop");
        });
    }

    fn show_devices(&mut self, ui: &mut egui::Ui) {
        ui.add_space(12.0);
        ui.heading("Device manager");
        ui.label("Connect an Android device with USB debugging enabled.");
        ui.add_space(12.0);

        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.heading("Connected devices");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Refresh").clicked() {
                        self.refresh_count += 1;
                        self.status =
                            "USB discovery is not implemented yet; no device scan was performed."
                                .to_owned();
                    }
                });
            });
            ui.add_space(8.0);
            ui.label("No device list is available yet.");
            ui.weak(&self.status);
            ui.label(format!("Refresh attempts: {}", self.refresh_count));
        });

        ui.add_space(12.0);
        ui.heading("Implementation status");
        egui::Grid::new("feature_status")
            .num_columns(2)
            .spacing([24.0, 6.0])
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

        ui.add_space(10.0);
        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.label("Security note");
            ui.label(
                "CarsonADB uses Android's existing ADB authorization model. It does not grant root access or bypass device security.",
            );
        });

        ui.add_space(10.0);
        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.heading("CarsonADB Console");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.weak("Built-in commands only");
                });
            });

            egui::ScrollArea::vertical()
                .id_salt("console_output")
                .max_height(105.0)
                .stick_to_bottom(true)
                .show(ui, |ui| {
                    for line in &self.console_history {
                        ui.monospace(line);
                    }
                });

            ui.separator();
            let mut run_requested = false;
            ui.horizontal(|ui| {
                let response = ui.add(
                    egui::TextEdit::singleline(&mut self.command)
                        .hint_text("Type 'help'...")
                        .desired_width(f32::INFINITY),
                );
                if response.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter))
                {
                    run_requested = true;
                }
                if ui.button("Run").clicked() {
                    run_requested = true;
                }
            });

            if run_requested {
                self.run_command();
            }
        });
    }

    fn show_tools(&mut self, ui: &mut egui::Ui) {
        ui.add_space(12.0);
        ui.heading("Tools");
        ui.label("ADB utilities will appear here as their backends are implemented.");
        ui.add_space(12.0);
        ui.group(|ui| {
            ui.label("Device log viewer");
            ui.weak("Waiting for USB transport and device selection.");
            ui.separator();
            ui.label("Package manager");
            ui.weak("Not implemented yet.");
            ui.separator();
            ui.label("File transfer");
            ui.weak("Not implemented yet.");
        });
    }

    fn show_settings(&mut self, ui: &mut egui::Ui) {
        ui.add_space(12.0);
        ui.heading("Settings");
        ui.label("CarsonADB application settings.");
        ui.add_space(12.0);
        ui.group(|ui| {
            ui.label("ADB connection");
            ui.weak("USB debugging transport: not implemented yet.");
            ui.separator();
            ui.label("Security");
            ui.weak("Device authorization will use Android's normal ADB approval flow.");
            ui.separator();
            ui.label("About");
            ui.label(format!("CarsonADB v{}", env!("CARGO_PKG_VERSION")));
        });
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
            .show(context, |ui| self.show_sidebar(ui));

        egui::CentralPanel::default().show(context, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| match self.page {
                Page::Devices => self.show_devices(ui),
                Page::Tools => self.show_tools(ui),
                Page::Settings => self.show_settings(ui),
            });
        });
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([900.0, 720.0])
            .with_min_inner_size([680.0, 560.0])
            .with_title("CarsonADB"),
        ..Default::default()
    };

    eframe::run_native(
        "CarsonADB",
        options,
        Box::new(|_creation_context| Ok(Box::<CarsonApp>::default())),
    )
}
