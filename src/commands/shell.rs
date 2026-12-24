pub fn run(command: &[String]) -> Result<(), String> {
    if command.is_empty() {
        return Err(
            "ADB shell support is not implemented yet; no command was sent to a device."
                .to_owned(),
        );
    }

    Err(format!(
        "ADB shell support is not implemented yet; command was not executed: {}",
        command.join(" ")
    ))
}
