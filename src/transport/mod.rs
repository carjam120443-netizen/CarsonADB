//! Transport boundary for connecting to Android devices.
//!
//! The ADB packet layer is intentionally independent from USB. A real USB
//! backend will be added in a later milestone.

use std::fmt;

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
            Self::Connection(message) => {
                write!(formatter, "transport connection failed: {message}")
            }
        }
    }
}

impl std::error::Error for TransportError {}

/// Placeholder backend. It deliberately reports that discovery is unavailable.
pub struct UsbTransport;

impl DeviceTransport for UsbTransport {
    fn list_devices(&self) -> Result<Vec<Device>, TransportError> {
        Err(TransportError::NotImplemented)
    }
}
