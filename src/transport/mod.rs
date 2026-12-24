//! USB device discovery and ADB transport for the CarsonADB host.

pub mod adb_usb;

use std::fmt;

use rusb::{Context, UsbContext};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Device {
    pub serial: String,
    pub state: DeviceState,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DeviceState {
    Unauthorized,
    Offline,
    Online,
    Unknown(String),
}

impl fmt::Display for DeviceState {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unauthorized => write!(formatter, "unauthorized"),
            Self::Offline => write!(formatter, "offline"),
            Self::Online => write!(formatter, "device"),
            Self::Unknown(value) => write!(formatter, "{value}"),
        }
    }
}

/// Information read from standard USB descriptors. No device interface is
/// claimed or opened during discovery.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UsbDeviceInfo {
    pub vendor_id: u16,
    pub product_id: u16,
    pub bus_number: u8,
    pub address: u8,
    pub speed: String,
    pub adb_interface: bool,
}

impl UsbDeviceInfo {
    pub fn display_name(&self) -> String {
        format!(
            "USB device {:04X}:{:04X} (bus {}, address {})",
            self.vendor_id, self.product_id, self.bus_number, self.address
        )
    }
}

pub trait DeviceTransport {
    fn list_devices(&self) -> Result<Vec<Device>, TransportError>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TransportError {
    NotImplemented,
    Connection(String),
}

impl fmt::Display for TransportError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotImplemented => write!(formatter, "USB transport backend is not implemented"),
            Self::Connection(message) => write!(formatter, "USB discovery failed: {message}"),
        }
    }
}

impl std::error::Error for TransportError {}

/// Enumerate USB devices using libusb. This discovers physical USB devices;
/// it does not yet establish an ADB connection or authenticate with adbd.
pub fn scan_usb_devices() -> Result<Vec<UsbDeviceInfo>, TransportError> {
    let context =
        Context::new().map_err(|error| TransportError::Connection(error.to_string()))?;
    let devices = context
        .devices()
        .map_err(|error| TransportError::Connection(error.to_string()))?;

    let mut found = Vec::new();

    for device in devices.iter() {
        let descriptor = match device.device_descriptor() {
            Ok(descriptor) => descriptor,
            Err(_) => continue,
        };

        let mut adb_interface = false;
        for config_index in 0..descriptor.num_configurations() {
            let Ok(config) = device.config_descriptor(config_index) else {
                continue;
            };

            for interface in config.interfaces() {
                for interface_descriptor in interface.descriptors() {
                    // Android Debug Bridge USB interface descriptor:
                    // class 0xFF (vendor-specific), subclass 0x42, protocol 0x01.
                    if interface_descriptor.class_code() == 0xFF
                        && interface_descriptor.sub_class_code() == 0x42
                        && interface_descriptor.protocol_code() == 0x01
                    {
                        adb_interface = true;
                    }
                }
            }
        }

        found.push(UsbDeviceInfo {
            vendor_id: descriptor.vendor_id(),
            product_id: descriptor.product_id(),
            bus_number: device.bus_number(),
            address: device.address(),
            speed: format!("{:?}", device.speed()),
            adb_interface,
        });
    }

    found.sort_by_key(|device| (device.bus_number, device.address));
    Ok(found)
}

/// Placeholder for the later ADB protocol transport. USB enumeration is
/// implemented, but ADB host negotiation and device authentication are not.
pub struct UsbTransport;

impl DeviceTransport for UsbTransport {
    fn list_devices(&self) -> Result<Vec<Device>, TransportError> {
        Err(TransportError::NotImplemented)
    }
}
