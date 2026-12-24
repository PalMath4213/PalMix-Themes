//! L'aspetto di PalMix: colore, disposizione, riquadri. Sta in un file nella cartella di PalMix,
//! con lo stesso formato del suo src/look.rs: PalMix lo rilegge appena ne cambia la data.
use crate::paths;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::time::SystemTime;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Look {
    pub color: String, // "#rrggbb" delle parti grigie; vuoto = grigio
    pub strength: f32, // quanto si colorano, da 0 a 1
    pub black: bool,   // sfondo nero
    pub layout: u8,    // indici degli elenchi qui sotto
    pub tiles: u8,
    pub size: u8,
    pub corners: u8,
}

pub const LAYOUTS: [&str; 4] = ["Classica", "Specchiata", "Tre colonne", "Solo suoni"];
pub const TILES: [&str; 3] = ["Pulsanti", "Colorati", "Elenco"];
pub const SIZES: [&str; 3] = ["Piccoli", "Medi", "Grandi"];
pub const CORNERS: [&str; 3] = ["Squadrati", "Normali", "Tondi"];

/// Colori proposti: nome e valore. Il primo è quello di base.
pub const THEMES: [(&str, &str); 8] = [
    ("Grigio", ""), ("Blu", "#0346ff"), ("Turchese", "#00a7c4"), ("Verde", "#0c9d4b"),
    ("Arancione", "#e8710a"), ("Rosso", "#e0263c"), ("Rosa", "#f2389b"), ("Viola", "#8a3ffc"),
];

/// "#rrggbb", oppure vuoto.
pub fn is_color(c: &str) -> bool {
    c.is_empty() || (c.len() == 7 && c.starts_with('#') && c[1..].bytes().all(|b| b.is_ascii_hexdigit()))
}

impl Default for Look {
    fn default() -> Self {
        Look { color: String::new(), strength: 0.5, black: false, layout: 0, tiles: 0, size: 1, corners: 1 }
    }
}

const fn ready(strength: f32, black: bool, layout: u8, tiles: u8, size: u8, corners: u8) -> Look {
    Look { color: String::new(), strength, black, layout, tiles, size, corners }
}

/// Temi pronti: nome, colore, resto.
pub static READY: [(&str, &str, Look); 24] = [
    ("PalMix", "", ready(0.5, false, 0, 0, 1, 1)),
    ("Oceano", "#0346ff", ready(0.5, false, 0, 0, 1, 1)),
    ("Caramella", "#f2389b", ready(0.6, false, 1, 0, 1, 2)),
    ("Matrix", "#0c9d4b", ready(0.4, true, 2, 2, 0, 0)),
    ("Lava", "#e8490a", ready(0.5, false, 3, 1, 1, 1)),
    ("Notte", "#8a3ffc", ready(0.35, true, 2, 0, 0, 1)),
    ("Ghiaccio", "#00a7c4", ready(0.6, false, 1, 2, 1, 2)),
    ("Sala giochi", "", ready(0.5, true, 3, 1, 2, 0)),
    ("Tramonto", "#ff7043", ready(0.45, false, 2, 0, 1, 2)),
    ("Foresta", "#3f8f4a", ready(0.6, false, 0, 2, 1, 1)),
    ("Oro", "#d9a400", ready(0.35, true, 3, 0, 2, 1)),
    ("Ciliegia", "#e0263c", ready(0.5, false, 1, 0, 0, 2)),
    ("Lavanda", "#a78bfa", ready(0.45, false, 0, 0, 2, 2)),
    ("Menta", "#2fd6a3", ready(0.35, false, 3, 2, 1, 2)),
    ("Caffè", "#a8683a", ready(0.55, false, 0, 0, 1, 0)),
    ("Cyberpunk", "#ff2bd6", ready(0.45, true, 2, 1, 0, 0)),
    ("Galassia", "#5b3df5", ready(0.65, true, 3, 0, 1, 2)),
    ("Limone", "#c9d400", ready(0.3, false, 1, 1, 1, 1)),
    ("Corallo", "#ff6f61", ready(0.4, false, 2, 2, 1, 2)),
    ("Acciaio", "#6f8299", ready(0.5, false, 2, 0, 0, 0)),
    ("Natale", "#c8102e", ready(0.6, false, 3, 2, 2, 1)),
    ("Zucca", "#ff8c00", ready(0.4, true, 1, 0, 2, 1)),
    ("Sabbia", "#c9a26b", ready(0.4, false, 0, 1, 2, 2)),
    ("Neon", "#39ff14", ready(0.3, true, 0, 1, 0, 0)),
];

pub type Stamp = Option<(SystemTime, u64)>;

const FILE: &str = "theme.json";

fn write(path: PathBuf, text: String) {
    let tmp = path.with_extension(format!("tmp{}", std::process::id())); // anche PalMix può scriverlo
    if let Err(e) = std::fs::write(&tmp, text).and_then(|_| std::fs::rename(&tmp, &path)) {
        eprintln!("{}: {e}", path.display());
    }
}

/// Il file del tema cambiato per ultimo, se PalMix c'è in più di un modo (flatpak e altro).
fn latest() -> Option<(SystemTime, u64, PathBuf)> {
    paths::palmix().into_iter().map(|d| d.join(FILE)).filter_map(|f| {
        let m = f.metadata().ok()?;
        Some((m.modified().ok()?, m.len(), f))
    }).max()
}

impl Look {
    fn valid(mut self) -> Self {
        let base = Look::default();
        if !is_color(&self.color) {
            self.color.clear();
        }
        self.strength = if self.strength.is_finite() { self.strength.clamp(0.0, 1.0) } else { base.strength };
        for (v, n, d) in [(&mut self.layout, LAYOUTS.len(), base.layout), (&mut self.tiles, TILES.len(), base.tiles),
                          (&mut self.size, SIZES.len(), base.size), (&mut self.corners, CORNERS.len(), base.corners)] {
            if *v as usize >= n {
                *v = d;
            }
        }
        self
    }

    fn parse(text: &str) -> Self {
        serde_json::from_str::<Look>(text).unwrap_or_default().valid()
    }

    /// Data del file: cambia a ogni salvataggio.
    pub fn stamp() -> Stamp {
        latest().map(|(time, size, _)| (time, size))
    }

    pub fn load() -> Self {
        Self::parse(&latest().and_then(|(.., f)| std::fs::read_to_string(f).ok()).unwrap_or_default())
    }

    /// Lo dà a ogni PalMix presente sul PC.
    pub fn save(&self) {
        for dir in paths::palmix() {
            write(dir.join(FILE), serde_json::to_string_pretty(self).unwrap_or_default());
        }
    }
}

/// Un tema salvato dall'utente.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Mine {
    pub name: String,
    pub look: Look,
}

fn mine_file() -> PathBuf {
    paths::own().join("my-themes.json")
}

pub fn load_mine() -> Vec<Mine> {
    let list: Vec<Mine> = serde_json::from_str(&std::fs::read_to_string(mine_file()).unwrap_or_default()).unwrap_or_default();
    list.into_iter().map(|m| Mine { name: m.name.chars().take(40).collect(), look: m.look.valid() }).collect()
}

pub fn save_mine(list: &[Mine]) {
    let _ = std::fs::create_dir_all(paths::own());
    write(mine_file(), serde_json::to_string_pretty(list).unwrap_or_default());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bad_values_are_replaced() {
        assert_eq!(Look::parse("rotto"), Look::default());
        let l = Look::parse(r##"{"color":"#0346ff","strength":7,"layout":9,"tiles":2,"boh":1}"##);
        assert_eq!((l.color.as_str(), l.strength, l.layout, l.tiles, l.size), ("#0346ff", 1.0, 0, 2, 1));
        assert_eq!(Look::parse(r#"{"color":"red"}"#).color, "");
        for (_, color, look) in &READY {
            let l = Look { color: (*color).into(), ..look.clone() };
            assert_eq!(l.clone().valid(), l);
        }
    }
}
