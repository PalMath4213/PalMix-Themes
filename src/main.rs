#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
use palmix_themes::{app, i18n, link};

fn main() {
    i18n::set_language("");
    if std::env::args().any(|a| a == "--version") {
        return println!("PalMix Themes {}", env!("CARGO_PKG_VERSION"));
    }
    link::announce();
    if !link::first() {
        return;
    }
    if let Err(e) = app::run() {
        eprintln!("{}", i18n::tf("Errore della finestra: {e}", &[("e", &e)]));
        std::process::exit(1);
    }
}
