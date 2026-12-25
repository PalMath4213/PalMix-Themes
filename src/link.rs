//! Come si trovano i due programmi: PalMix Temi lascia nella cartella di PalMix un biglietto con il modo
//! di aprirlo, e il tasto di PalMix lo usa. Qui sta anche la finestra unica.
use crate::paths;
use std::fs::{self, File, TryLockError};
use std::path::PathBuf;
use std::time::SystemTime;

const NOTE: &str = "themes-app"; // stesso nome in PalMix, src/ui.rs

/// "link" se è installato e risponde agli indirizzi palmix-themes:, altrimenti il percorso del programma.
fn location() -> Option<String> {
    let exe = std::env::current_exe().ok()?;
    if std::env::var_os("FLATPAK_ID").is_some() || exe.starts_with("/usr") {
        return Some("link".into());
    }
    let inside = std::env::var_os("APPDIR").is_some_and(|d| exe.starts_with(d));
    let file = std::env::var_os("APPIMAGE").filter(|_| inside).map(PathBuf::from).unwrap_or(exe);
    file.to_str().map(Into::into)
}

/// Riscrive il biglietto: la data nuova dice a PalMix che il programma si è aperto davvero.
pub fn announce() {
    if let Some(text) = location() {
        for dir in paths::palmix() {
            let _ = fs::write(dir.join(NOTE), &text);
        }
    }
}

/// Vero se è l'unica copia aperta. Se ce n'è già una, le chiede di farsi vedere.
pub fn first() -> bool {
    let _ = fs::create_dir_all(paths::own());
    let Ok(file) = File::create(paths::own().join("open.lock")) else { return true };
    if matches!(file.try_lock(), Err(TryLockError::WouldBlock)) {
        let _ = fs::write(paths::own().join("show"), "");
        return false;
    }
    std::mem::forget(file); // il blocco dura quanto il programma
    true
}

/// Cambia ogni volta che un'altra copia chiede di mostrare la finestra.
pub fn asked() -> Option<SystemTime> {
    fs::metadata(paths::own().join("show")).ok()?.modified().ok()
}
