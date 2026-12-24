#[path = "../protocol/mod.rs"]
mod protocol;
#[path = "../transport/mod.rs"]
mod transport;

use eframe::egui;
use transport::adb_usb::{AdbUsbState, connect_and_handshake};
use transport::{UsbDeviceInfo, scan_usb_devices};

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
    usb_devices: Vec<UsbDeviceInfo>,
    usb_error: Option<String>,
    connection_status: String,
    command: String,
    console_history: Vec<String>,
}

impl Default for CarsonApp {
    fn default() -> Self {
        Self {
            page: Page::Devices,
            status: "USB discovery is ready. Press Refresh to scan the USB bus.".to_owned(),
            refresh_count: 0,
            usb_devices: Vec::new(),
            usb_error: None,
            connection_status: "No ADB connection attempted.".to_owned(),
            command: String::new(),
            console_history: vec![
                "CarsonADB console ready. Type 'help' to see available commands.".to_owned(),
            ],
        }
    }
}

impl CarsonApp {
    fn refresh_usb_devices(&mut self) {
        self.refresh_count += 1;
        match scan_usb_devices() {
            Ok(devices) => {
                let count = devices.len();
                self.usb_devices = devices;
                self.usb_error = None;
                self.status = format!("USB scan complete. Found {count} USB device(s).");
            }
            Err(error) => {
                self.usb_devices.clear();
                self.usb_error = Some(error.to_string());
                self.status = "USB scan failed. See the device list for details.".to_owned();
            }
        }
    }

    fn connect_usb_device(&mut self, bus_number: u8, address: u8) {
        self.connection_status = format!("Connecting to USB bus {bus_number}, address {address}...");
        match connect_and_handshake(bus_number, address) {
            Ok(result) => {
                let label = match result.state {
                    AdbUsbState::Connected => "CONNECTED",
                    AdbUsbState::Unauthorized => "UNAUTHORIZED",
                };
                self.connection_status = format!("{label}: {}", result.message);
                self.console_history.push(self.connection_status.clone());
            }
            Err(error) => {
                self.connection_status = format!("CONNECTION FAILED: {error}");
                self.console_history.push(self.connection_status.clone());
            }
        }
    }

    fn run_command(&mut self) {
        let command = self.command.trim().to_owned();
        if command.is_empty() {
            return;
        }

        self.console_history.push(format!("> {command}"));
        self.command.clear();

        let mut parts = command.split_whitespace();
        let name = parts.next().unwrap_or_default().to_ascii_lowercase();
        match name.as_str() {
            "help" => self.console_history.push(
                "Built-in commands:\n  help       Show this help\n  clear      Clear console output\n  version    Show CarsonADB version\n  status     Show implementation status\n  devices    Scan and list USB devices\n  shell      Explain shell availability".to_owned(),
            ),
            "clear" => {
                self.console_history.clear();
                self.console_history.push("Console cleared.".to_owned());
                return;
            }
            "version" => self.console_history.push(format!(
                "CarsonADB v{}",
                env!("CARGO_PKG_VERSION")
            )),
            "status" => self.console_history.push(
                "UI: ready | USB enumeration: implemented | ADB CNXN handshake: implemented | AUTH key signing: pending | shell: pending".to_owned(),
            ),
            "devices" => {
                self.refresh_usb_devices();
                if let Some(error) = &self.usb_error {
                    self.console_history.push(format!("USB scan error: {error}"));
                } else if self.usb_devices.is_empty() {
                    self.console_history
                        .push("USB scan complete: no USB devices found.".to_owned());
                } else {
                    let lines: Vec<String> = self
                        .usb_devices
                        .iter()
                        .map(|device| {
                            format!(
                                "{} | speed: {} | ADB interface: {}",
                                device.display_name(),
                                device.speed,
                                if device.adb_interface { "yes" } else { "no" }
                            )
                        })
                        .collect();
                    self.console_history.extend(lines);
                }
            }
            "shell" => self.console_history.push(
                "ADB USB handshake is available from the device Connect button. RSA AUTH signing and shell streams are still pending.".to_owned(),
            ),
            _ => self.console_history.push(format!(
                "Unknown CarsonADB command: '{name}'. Type 'help' for available commands."
            )),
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
        ui.weak("USB-A, USB-C, and adapter/cable combinations use the same USB device discovery.");
        ui.add_space(12.0);

        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.heading("Detected USB devices");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Refresh").clicked() {
                        self.refresh_usb_devices();
                    }
                });
            });
            ui.add_space(8.0);

            if let Some(error) = &self.usb_error {
                ui.colored_label(egui::Color32::LIGHT_RED, error);
            } else if self.usb_devices.is_empty() {
                ui.label("No USB devices listed. Press Refresh to scan.");
            } else {
                egui::ScrollArea::vertical()
                    .id_salt("usb_device_list")
                    .max_height(180.0)
                    .show(ui, |ui| {
                        let mut connect_target = None;
                        for device in &self.usb_devices {
                            ui.group(|ui| {
                                ui.horizontal(|ui| {
                                    ui.strong(device.display_name());
                                    if device.adb_interface {
                                        ui.colored_label(
                                            egui::Color32::LIGHT_GREEN,
                                            "ADB interface",
                                        );
                                        if ui.button("Connect").clicked() {
                                            connect_target = Some((device.bus_number, device.address));
                                        }
                                    } else {
                                        ui.weak("No ADB interface detected");
                                    }
                                });
                                ui.label(format!(
                                    "Bus {} · Address {} · Speed {}",
                                    device.bus_number, device.address, device.speed
                                ));
                            });
                        }
                        if let Some((bus, address)) = connect_target {
                            self.connect_usb_device(bus, address);
                        }
                    });
            }
            ui.weak(&self.status);
            ui.label(format!("USB scans: {}", self.refresh_count));
            ui.separator();
            ui.label("ADB connection");
            ui.label(&self.connection_status);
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

                ui.label("USB device enumeration");
                ui.colored_label(egui::Color32::LIGHT_GREEN, "Implemented");
                ui.end_row();

                ui.label("ADB interface detection");
                ui.colored_label(egui::Color32::LIGHT_GREEN, "Implemented");
                ui.end_row();

                ui.label("ADB transport/authentication");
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
                    ui.weak("USB discovery commands");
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
                        .hint_text("Type 'help' or 'devices'...")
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
            ui.label("USB device inspector");
            ui.weak("USB descriptors and ADB interface presence are shown in Device Manager.");
            ui.separator();
            ui.label("Device log viewer");
            ui.weak("Waiting for ADB transport and device authorization.");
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
            ui.label("USB discovery");
            ui.weak("Scans USB descriptors without claiming device interfaces.");
            ui.separator();
            ui.label("Cable compatibility");
            ui.weak("USB connector shape is physical hardware and cannot reliably be identified from standard USB descriptors.");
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
            .with_inner_size([900.0, 760.0])
            .with_min_inner_size([680.0, 600.0])
            .with_title("CarsonADB"),
        ..Default::default()
    };

    eframe::run_native(
        "CarsonADB",
        options,
        Box::new(|_creation_context| Ok(Box::<CarsonApp>::default())),
    )
}
