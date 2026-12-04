//! Recorde salvo em disco: `$XDG_DATA_HOME/shellcombo/recorde`
//! (ou `~/.local/share/shellcombo/recorde`). Um número só, os pontos.

use std::{fs, path::PathBuf};

fn path() -> Option<PathBuf> {
    let base = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))?;
    Some(base.join("shellcombo").join("recorde"))
}

pub fn load() -> u64 {
    path()
        .and_then(|p| fs::read_to_string(p).ok())
        .and_then(|s| s.trim().parse().ok())
        .unwrap_or(0)
}

/// Falhar ao salvar não derruba o jogo: o recorde só não fica guardado.
pub fn save(score: u64) {
    let Some(p) = path() else { return };
    if let Some(dir) = p.parent() {
        let _ = fs::create_dir_all(dir);
    }
    let _ = fs::write(p, format!("{score}\n"));
}
