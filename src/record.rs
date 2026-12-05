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

/// Treino vim: níveis (contando do 1) e linguagens marcados, como
/// "1 2 3 | py rs c". `None` se nunca escolheu.
pub fn load_vim_practice() -> Option<(Vec<usize>, Vec<String>)> {
    parse_vim_practice(&read("treino-vim")?)
}

pub fn save_vim_practice(levels: &[usize], langs: &[&str]) {
    write("treino-vim", &format_vim_practice(levels, langs));
}

fn format_vim_practice(levels: &[usize], langs: &[&str]) -> String {
    let levels: Vec<String> = levels.iter().map(|l| (l + 1).to_string()).collect();
    format!("{} | {}", levels.join(" "), langs.join(" "))
}

fn parse_vim_practice(text: &str) -> Option<(Vec<usize>, Vec<String>)> {
    let (levels, langs) = text.split_once('|')?;
    let levels = levels
        .split_whitespace()
        .filter_map(|n| n.parse::<usize>().ok()?.checked_sub(1))
        .collect();
    let langs = langs.split_whitespace().map(String::from).collect();
    Some((levels, langs))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vim_practice_round_trips() {
        let text = format_vim_practice(&[0, 4, 9], &["py", "sh"]);
        assert_eq!(text, "1 5 10 | py sh");
        assert_eq!(
            parse_vim_practice(&text),
            Some((vec![0, 4, 9], vec!["py".into(), "sh".into()]))
        );
        assert_eq!(parse_vim_practice(" | "), Some((vec![], vec![])));
        assert_eq!(parse_vim_practice("lixo"), None);
    }
}
