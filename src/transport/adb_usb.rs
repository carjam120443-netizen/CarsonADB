//! Minimal ADB-over-USB connection handshake.
//!
//! This opens only interfaces advertising the standard ADB USB class tuple,
//! sends the ADB CNXN banner, and reports whether adbd requests authorization.
//! It deliberately does not claim an authorized session or expose shell access.

use rusb::{Context, Device, DeviceHandle, Direction, TransferType, UsbContext};
use std::time::Duration;

use crate::protocol::{AdbHeader, AdbPacket, AUTH, CNXN, HEADER_LENGTH, MAX_PAYLOAD_LENGTH};

const ADB_VERSION: u32 = 0x0100_0001;
const ADB_MAX_DATA: u32 = 256 * 1024;
const USB_TIMEOUT: Duration = Duration::from_secs(4);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AdbUsbState {
    Connected,
    Unauthorized,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdbUsbResult {
    pub state: AdbUsbState,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct AdbEndpoints {
    interface_number: u8,
    alternate_setting: u8,
    endpoint_in: u8,
    endpoint_out: u8,
}

fn find_adb_endpoints(device: &Device<Context>) -> Result<AdbEndpoints, String> {
    let descriptor = device
        .device_descriptor()
        .map_err(|error| format!("Could not read USB device descriptor: {error}"))?;

    for config_index in 0..descriptor.num_configurations() {
        let config = device
            .config_descriptor(config_index)
            .map_err(|error| format!("Could not read USB configuration: {error}"))?;

        for interface in config.interfaces() {
            for interface_descriptor in interface.descriptors() {
                if interface_descriptor.class_code() != 0xFF
                    || interface_descriptor.sub_class_code() != 0x42
                    || interface_descriptor.protocol_code() != 0x01
                {
                    continue;
                }

                let mut endpoint_in = None;
                let mut endpoint_out = None;
                for endpoint in interface_descriptor.endpoint_descriptors() {
                    if endpoint.transfer_type() != TransferType::Bulk {
                        continue;
                    }
                    match endpoint.direction() {
                        Direction::In => endpoint_in = Some(endpoint.address()),
                        Direction::Out => endpoint_out = Some(endpoint.address()),
                    }
                }

                if let (Some(endpoint_in), Some(endpoint_out)) = (endpoint_in, endpoint_out) {
                    return Ok(AdbEndpoints {
                        interface_number: interface_descriptor.interface_number(),
                        alternate_setting: interface_descriptor.setting_number(),
                        endpoint_in,
                        endpoint_out,
                    });
                }
            }
        }
    }

    Err("This USB device does not expose a usable ADB bulk interface.".to_owned())
}

fn write_all(
    handle: &DeviceHandle<Context>,
    endpoint: u8,
    mut bytes: &[u8],
) -> Result<(), String> {
    while !bytes.is_empty() {
        let written = handle
            .write_bulk(endpoint, bytes, USB_TIMEOUT)
            .map_err(|error| format!("ADB USB write failed: {error}"))?;
        if written == 0 {
            return Err("ADB USB write returned zero bytes.".to_owned());
        }
        bytes = &bytes[written..];
    }
    Ok(())
}

fn read_exact(
    handle: &DeviceHandle<Context>,
    endpoint: u8,
    mut bytes: &mut [u8],
) -> Result<(), String> {
    while !bytes.is_empty() {
        let received = handle
            .read_bulk(endpoint, bytes, USB_TIMEOUT)
            .map_err(|error| format!("ADB USB read failed: {error}"))?;
        if received == 0 {
            return Err("ADB USB read returned zero bytes.".to_owned());
        }
        let (_, remaining) = std::mem::take(&mut bytes).split_at_mut(received);
        bytes = remaining;
    }
    Ok(())
}

fn read_packet(
    handle: &DeviceHandle<Context>,
    endpoint: u8,
) -> Result<AdbPacket, String> {
    let mut header_bytes = [0_u8; HEADER_LENGTH];
    read_exact(handle, endpoint, &mut header_bytes)?;
    let header = AdbHeader::decode(&header_bytes)
        .map_err(|error| format!("Invalid ADB response header: {error}"))?;

    let payload_length = header.data_length as usize;
    if payload_length > MAX_PAYLOAD_LENGTH {
        return Err(format!("ADB response payload is too large: {payload_length} bytes"));
    }

    let mut payload = vec![0_u8; payload_length];
    if !payload.is_empty() {
        read_exact(handle, endpoint, &mut payload)?;
    }

    let mut encoded = header_bytes.to_vec();
    encoded.extend_from_slice(&payload);
    AdbPacket::decode(&encoded).map_err(|error| format!("Invalid ADB response: {error}"))
}

/// Open a selected ADB USB interface and perform the initial host handshake.
/// The interface is released automatically when this function returns.
pub fn connect_and_handshake(
    bus_number: u8,
    address: u8,
) -> Result<AdbUsbResult, String> {
    let context = Context::new().map_err(|error| format!("Could not initialize USB: {error}"))?;
    let devices = context
        .devices()
        .map_err(|error| format!("Could not enumerate USB devices: {error}"))?;

    let device = devices
        .iter()
        .find(|device| device.bus_number() == bus_number && device.address() == address)
        .ok_or_else(|| "The selected USB device is no longer connected. Refresh and retry.".to_owned())?;

    let endpoints = find_adb_endpoints(&device)?;
    let handle = device
        .open()
        .map_err(|error| format!("Could not open USB device: {error}. Check its Windows USB driver."))?;

    handle
        .claim_interface(endpoints.interface_number)
        .map_err(|error| format!("Could not claim ADB USB interface: {error}. The current driver may not expose WinUSB/libusb access."))?;

    if endpoints.alternate_setting != 0 {
        handle
            .set_alternate_setting(endpoints.interface_number, endpoints.alternate_setting)
            .map_err(|error| format!("Could not select ADB USB alternate setting: {error}"))?;
    }

    let banner = b"host::features=shell_v2,cmd\0".to_vec();
    let packet = AdbPacket::new(CNXN, ADB_VERSION, ADB_MAX_DATA, banner)
        .map_err(|error| format!("Could not build ADB CNXN packet: {error}"))?;
    let encoded = packet
        .encode()
        .map_err(|error| format!("Could not encode ADB CNXN packet: {error}"))?;

    write_all(&handle, endpoints.endpoint_out, &encoded)?;
    let response = read_packet(&handle, endpoints.endpoint_in)?;

    match response.header.command {
        CNXN => Ok(AdbUsbResult {
            state: AdbUsbState::Connected,
            message: "adbd accepted the CarsonADB connection handshake. No shell stream has been opened.".to_owned(),
        }),
        AUTH if response.header.arg0 == 1 => Ok(AdbUsbResult {
            state: AdbUsbState::Unauthorized,
            message: "Android is requesting ADB host authentication. Approve the computer on the device after CarsonADB key signing is implemented.".to_owned(),
        }),
        AUTH => Err(format!(
            "adbd sent an unsupported AUTH packet type {}. ADB key authentication is not implemented yet.",
            response.header.arg0
        )),
        other => Err(format!(
            "Unexpected ADB response command 0x{other:08X}; expected CNXN or AUTH."
        )),
    }
}
