mod art;
mod script;
mod stage;
mod video;

use std::process::ExitCode;

use stage::Production;

fn main() -> ExitCode {
    let scenes = script::script();
    assert_eq!(
        scenes.len(),
        62,
        "the production must contain all 62 chapters"
    );

    let argument = std::env::args().nth(1);
    match argument.as_deref() {
        None => match video::play(&scenes) {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("TUI playback failed: {error}");
                eprintln!("Use `cargo run -- --script` for the text version.");
                ExitCode::FAILURE
            }
        },
        Some("--script") => {
            Production::new().perform(&scenes);
            ExitCode::SUCCESS
        }
        Some("--help" | "-h") => {
            println!("THE LORD OF THE RUST");
            println!();
            println!("cargo run              Play the animated terminal film");
            println!("cargo run -- --script  Print the complete text version");
            println!();
            println!("TUI controls:");
            println!("  Space       Pause or resume");
            println!("  Left / P    Previous frame");
            println!("  Right / N   Next frame");
            println!("  + / -       Change playback speed");
            println!("  R           Restart");
            println!("  Q / Escape  Quit");
            ExitCode::SUCCESS
        }
        Some(argument) => {
            eprintln!("Unknown option: {argument}");
            eprintln!("Use --help to see the available commands.");
            ExitCode::FAILURE
        }
    }
}
