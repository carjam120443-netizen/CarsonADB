use crate::transport::scan_usb_devices;

pub fn run() -> Result<(), String> {
    let devices = scan_usb_devices().map_err(|error| error.to_string())?;

    println!("List of USB devices");
    if devices.is_empty() {
        println!("No USB devices found.");
        return Ok(());
    }

    for device in devices {
        println!(
            "{:04X}:{:04X}  bus {} address {}  speed {}  ADB interface: {}",
            device.vendor_id,
            device.product_id,
            device.bus_number,
            device.address,
            device.speed,
            if device.adb_interface { "yes" } else { "no" }
        );
    }

    Ok(())
}
