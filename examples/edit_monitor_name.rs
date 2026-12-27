use std::{env, fs, path::PathBuf};

use edidkit::Edid;

#[path = "support/demo_edid.rs"]
mod demo_edid;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let (bytes, output, name) = match args.as_slice() {
        [] => (
            demo_edid::DEMO_EDID.to_vec(),
            PathBuf::from("target/examples/edited-monitor-name.edid"),
            "RK-UHD-ALT",
        ),
        [input, output, name] => (
            fs::read(input)?,
            PathBuf::from(output),
            name.to_str().ok_or("monitor name must be valid ASCII")?,
        ),
        _ => {
            return Err(
                "usage: edit_monitor_name [input.edid output.edid new-monitor-name]".into(),
            );
        }
    };

    let mut display = Edid::parse(&bytes)?;
    println!(
        "Original: {}",
        display.monitor_name().unwrap_or("<unnamed>")
    );
    display.set_monitor_name(name)?;
    let edited = display.to_bytes()?;
    let updated = Edid::parse(&edited)?;
    assert_eq!(updated.monitor_name(), Some(name));
    if let Some(parent) = output.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(&output, edited)?;
    println!("Updated: {name} ({})", output.display());
    Ok(())
}
