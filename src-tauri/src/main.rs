// Evita janela de console extra no Windows em builds de release
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if let Some(exit_code) = pulse_lib::cli::maybe_run_cli(&args) {
        std::process::exit(exit_code);
    }
    pulse_lib::run();
}
