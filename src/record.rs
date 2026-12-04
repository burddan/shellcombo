//! O que fica salvo em disco, em `$XDG_DATA_HOME/shellcombo/`
//! (ou `~/.local/share/shellcombo/`): o recorde, a velocidade escolhida e
//! os golpes marcados pro treino.

use std::{fs, path::PathBuf};

fn path(name: &str) -> Option<PathBuf> {
    let base = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))?;
    Some(base.join("shellcombo").join(name))
}

fn read(name: &str) -> Option<String> {
    let text = fs::read_to_string(path(name)?).ok()?;
    Some(text.trim().to_string())
}

/// Falhar ao salvar não derruba o jogo: só não fica guardado.
fn write(name: &str, value: &str) {
    let Some(p) = path(name) else { return };
    if let Some(dir) = p.parent() {
        let _ = fs::create_dir_all(dir);
    }
    let _ = fs::write(p, format!("{value}\n"));
}

pub fn load() -> u64 {
    read("recorde").and_then(|s| s.parse().ok()).unwrap_or(0)
}

pub fn save(score: u64) {
    write("recorde", &score.to_string());
}

/// Nome da velocidade salva ("normal", "rápido"...).
pub fn load_speed() -> Option<String> {
    read("velocidade")
}

pub fn save_speed(name: &str) {
    write("velocidade", name);
}

/// Golpes marcados pro treino, pelo nome ("Ctrl+T Alt+D ..."). `None` se
/// nunca escolheu.
pub fn load_practice() -> Option<Vec<String>> {
    Some(
        read("treino")?
            .split_whitespace()
            .map(String::from)
            .collect(),
    )
}

pub fn save_practice(labels: &[&str]) {
    write("treino", &labels.join(" "));
}

/// Recorde do modo vim (separado: é outro jogo).
pub fn load_vim() -> u64 {
    read("recorde-vim")
        .and_then(|s| s.parse().ok())
        .unwrap_or(0)
}

pub fn save_vim(score: u64) {
    write("recorde-vim", &score.to_string());
}
