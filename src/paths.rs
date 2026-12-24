//! Dove stanno le cartelle di PalMix e la propria.
use std::path::PathBuf;

fn var(name: &str) -> Option<PathBuf> {
    std::env::var_os(name).filter(|v| !v.is_empty()).map(PathBuf::from)
}

/// Le cartelle delle impostazioni dei PalMix presenti: normale e flatpak possono stare insieme.
pub fn palmix() -> Vec<PathBuf> {
    // copia di prova, come in PalMix
    let all = if let Some(c) = var("PALMIX_CONFIG") {
        vec![c.with_file_name("")]
    } else if cfg!(windows) {
        var("APPDATA").map(|d| d.join("PalMix")).into_iter().collect()
    } else {
        let home = var("HOME").unwrap_or_default();
        // dentro un flatpak XDG_CONFIG_HOME è la cartella privata, non quella dell'utente
        let config = var("XDG_CONFIG_HOME").filter(|_| var("FLATPAK_ID").is_none()).unwrap_or_else(|| home.join(".config"));
        vec![config.join("palmix"), home.join(".var/app/org.palmix.PalMix/config/palmix")]
    };
    all.into_iter().filter(|d| d.is_dir()).collect()
}

/// Dove restano i temi salvati.
pub fn own() -> PathBuf {
    if let Some(c) = var("PALMIX_CONFIG") {
        return c.with_file_name("");
    }
    let base = if cfg!(windows) { var("APPDATA") } else { var("XDG_CONFIG_HOME") };
    base.or_else(|| var("HOME").map(|h| h.join(".config"))).unwrap_or_default().join(if cfg!(windows) { "PalMix Themes" } else { "palmix-themes" })
}
