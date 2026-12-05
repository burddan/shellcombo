//! O modo vim: um neovim de verdade (`nvim --embed`) com o texto do desafio.
//!
//! Cada tecla vai pro nvim, e depois o jogo lê o que ficou: linhas, cursor,
//! modo, seleção e linha de comando. Também separa as teclas em comandos
//! (`ciw`, `2dw`, `:s/a/b/`): um comando termina quando o nvim volta pro
//! modo normal ou entra no de inserção. É o comando que vale combo.

use std::io;

use crate::nvim::{Nvim, Value};

/// Uma tecla do jogador, já do jeito que o vim entende.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VimKey {
    Char(char),
    Ctrl(char),
    Alt(char),
    Esc,
    Enter,
    Backspace,
    Tab,
    Delete,
    Left,
    Right,
    Up,
    Down,
    Home,
    End,
}

impl VimKey {
    /// Na notação do `nvim_input`: `<Esc>`, `<C-a>`, `<lt>` pro `<`.
    pub fn notation(self) -> String {
        match self {
            VimKey::Char('<') => "<lt>".into(),
            VimKey::Char(c) => c.to_string(),
            VimKey::Ctrl('[') => "<Esc>".into(),
            VimKey::Ctrl(c) => format!("<C-{}>", c.to_ascii_lowercase()),
            VimKey::Alt(c) => format!("<M-{c}>"),
            VimKey::Esc => "<Esc>".into(),
            VimKey::Enter => "<CR>".into(),
            VimKey::Backspace => "<BS>".into(),
            VimKey::Tab => "<Tab>".into(),
            VimKey::Delete => "<Del>".into(),
            VimKey::Left => "<Left>".into(),
            VimKey::Right => "<Right>".into(),
            VimKey::Up => "<Up>".into(),
            VimKey::Down => "<Down>".into(),
            VimKey::Home => "<Home>".into(),
            VimKey::End => "<End>".into(),
        }
    }
}

const NAMED: [&str; 14] = [
    "Esc", "CR", "BS", "Tab", "Del", "Left", "Right", "Up", "Down", "Home", "End", "Space", "lt",
    "Bar",
];

/// Separa uma sequência na notação do vim em teclas: `ciw<Esc>` vira
/// `c`, `i`, `w`, `<Esc>`. Um `<` que não abre nome de tecla vira `<lt>`.
pub fn split_keys(s: &str) -> Vec<String> {
    let chars: Vec<char> = s.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '<'
            && let Some(len) = chars[i + 1..].iter().position(|&c| c == '>')
        {
            let name: String = chars[i + 1..i + 1 + len].iter().collect();
            let known = NAMED.contains(&name.as_str())
                || (name.len() >= 3
                    && (name.starts_with("C-") || name.starts_with("M-"))
                    && name[2..].chars().count() == 1);
            if known {
                out.push(match name.as_str() {
                    "Space" => " ".to_string(),
                    "Bar" => "|".to_string(),
                    _ => format!("<{name}>"),
                });
                i += len + 2;
                continue;
            }
        }
        out.push(match chars[i] {
            '<' => "<lt>".to_string(),
            c => c.to_string(),
        });
        i += 1;
    }
    out
}

/// Teclas pra digitar um texto no modo de inserção (`\n` vira Enter).
pub fn text_keys(s: &str) -> Vec<String> {
    s.chars()
        .map(|c| match c {
            '<' => "<lt>".to_string(),
            '\n' => "<CR>".to_string(),
            c => c.to_string(),
        })
        .collect()
}

/// Como a tecla aparece na tela: `<lt>` volta a ser `<`, `<Esc>` fica `Esc`.
pub fn pretty(keys: &str) -> String {
    keys.replace("<lt>", "<")
        .replace("<Esc>", "Esc")
        .replace("<CR>", "⏎")
        .replace("<BS>", "⌫")
}

/// Modo de inserção ou de substituição: o que se digita vira texto.
pub fn is_insert(mode: &str) -> bool {
    mode.starts_with('i') || mode.starts_with('R')
}

pub fn is_visual(mode: &str) -> bool {
    matches!(mode, "v" | "V" | "\u{16}")
}

/// O que se vê do nvim depois de uma tecla.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Snap {
    pub mode: String,
    /// Esperando o resto do comando (`3`, `f`, `"`).
    pub blocking: bool,
    pub lines: Vec<String>,
    pub row: usize,
    /// Coluna em letras (o nvim conta em bytes).
    pub col: usize,
    /// A outra ponta da seleção, no modo visual.
    pub visual: Option<(usize, usize)>,
    /// Linha de comando aberta, com o tipo na frente (`:s/a/b`, `/foo`).
    pub cmdline: Option<String>,
    /// Gravando macro neste registrador.
    pub recording: Option<char>,
}

/// O que uma tecla causou.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Outcome {
    /// Comandos que terminaram com essa tecla (normalmente 0 ou 1).
    pub commands: Vec<String>,
    /// `:q` e parentes: o jogo pausa em vez de fechar o nvim.
    pub quit: bool,
    /// `:pula`: o treino passa pro próximo desafio.
    pub skip: bool,
    /// `:e!`: o desafio volta como começou.
    pub reset: bool,
}

/// Opções e proteções, uma vez só depois de subir. Tab vira 4 espaços,
/// autoindent ligado, sem filetype. O que fecharia ou travaria o nvim
/// embutido (`ZZ`, `Ctrl+Z`, janelas) vira nada.
const SETUP: &str = r#"
local o = vim.o
o.swapfile = false
o.undolevels = 1000
o.tabstop = 4
o.shiftwidth = 4
o.softtabstop = 0
o.expandtab = true
o.autoindent = true
o.smartindent = false
o.cindent = false
o.indentexpr = ''
o.textwidth = 0
o.wrapscan = true
o.ignorecase = false
o.more = false
o.timeout = false
o.clipboard = ''
vim.cmd('filetype off')
vim.cmd('syntax off')
vim.bo.buftype = 'nofile'
for _, k in ipairs({'ZZ', 'ZQ', '<C-z>', 'K', 'gQ', '<C-w>'}) do
  vim.keymap.set('n', k, '<Nop>')
end
_G.sc_win = vim.api.nvim_get_current_win()
_G.sc_buf = vim.api.nvim_get_current_buf()
"#;

/// Põe o texto do desafio: sem histórico de desfazer, registradores e busca
/// limpos, cursor no lugar.
const LOAD: &str = r#"
local lines, row, col = ...
pcall(vim.api.nvim_set_current_win, _G.sc_win)
pcall(vim.cmd, 'silent! only!')
if not vim.api.nvim_buf_is_valid(_G.sc_buf) then
  _G.sc_buf = vim.api.nvim_create_buf(true, true)
end
vim.api.nvim_win_set_buf(_G.sc_win, _G.sc_buf)
local b = vim.bo[_G.sc_buf]
b.undolevels = -1
vim.api.nvim_buf_set_lines(_G.sc_buf, 0, -1, false, lines)
b.undolevels = -123456
b.modified = false
vim.api.nvim_win_set_cursor(0, {row, col})
for _, r in ipairs({'"', '0', '1', '-', '/', 'a', 'q'}) do
  vim.fn.setreg(r, '')
end
vim.fn.setcharsearch({char = ''})
vim.cmd('nohlsearch')
vim.v.errmsg = ''
"#;

/// Tudo que a tela precisa, numa chamada só. Se o jogador abriu outra
/// janela ou buffer (`:help`, `:e`), volta pro do desafio.
const READ: &str = r#"
local m = vim.api.nvim_get_mode().mode
if m == 'n' then
  if vim.fn.getcmdwintype() ~= '' then
    vim.api.nvim_input('<C-c><C-c>')
  elseif vim.api.nvim_get_current_win() ~= _G.sc_win or vim.fn.winnr('$') > 1 then
    pcall(vim.api.nvim_set_current_win, _G.sc_win)
    pcall(vim.cmd, 'silent! only!')
  end
  if vim.api.nvim_buf_is_valid(_G.sc_buf) and vim.api.nvim_get_current_buf() ~= _G.sc_buf then
    pcall(vim.api.nvim_win_set_buf, 0, _G.sc_buf)
  end
end
local c = vim.api.nvim_win_get_cursor(0)
local v = vim.fn.getpos('v')
local err = vim.v.errmsg
vim.v.errmsg = ''
return {m, vim.api.nvim_buf_get_lines(0, 0, -1, false), c[1], c[2], v[2], v[3],
  vim.fn.getcmdtype(), vim.fn.getcmdline(), err, vim.fn.reg_recording()}
"#;

/// Comandos de `:` que fechariam ou travariam o nvim embutido.
fn ex_word(line: &str) -> String {
    line.trim_start_matches([' ', ':'])
        .chars()
        .take_while(|c| c.is_ascii_alphabetic())
        .collect()
}

fn is_quit(line: &str) -> bool {
    const QUIT: [&str; 21] = [
        "q", "qu", "qui", "quit", "qa", "qal", "qall", "quita", "quitall", "wq", "wqa", "wqall",
        "x", "xi", "xit", "xa", "xall", "exi", "exit", "cq", "cquit",
    ];
    QUIT.contains(&ex_word(line).as_str())
}

/// `:pula`: comando do jogo, não do vim (`:pu` continua sendo o `:put`).
fn is_skip(line: &str) -> bool {
    let l = line.trim_start_matches([' ', ':']).trim_end();
    matches!(l, "pula" | "pular" | "skip")
}

/// `:e!`: no vim recarrega o arquivo; aqui o desafio volta como começou.
fn is_reset(line: &str) -> bool {
    let l = line.trim_start_matches([' ', ':']).trim_end();
    matches!(l.trim_end_matches('!'), "e" | "ed" | "edi" | "edit")
}

/// `:terminal`, `:suspend`: não fecham, mas não podem rodar aqui.
fn is_forbidden(line: &str) -> bool {
    let w = ex_word(line);
    let prefix = |full: &str, min: usize| w.len() >= min && full.starts_with(w.as_str());
    prefix("terminal", 3) || prefix("suspend", 3) || prefix("stop", 2)
}

/// Coluna em letras a partir da coluna em bytes.
fn char_col(line: &str, byte: usize) -> usize {
    let byte = byte.min(line.len());
    line.char_indices().take_while(|(i, _)| *i < byte).count()
}

fn byte_col(line: &str, col: usize) -> usize {
    line.char_indices().nth(col).map_or(line.len(), |(i, _)| i)
}

/// Tira o `‸` (cursor) do texto: devolve as linhas e a posição.
pub fn parse_marked(marked: &str) -> (Vec<String>, usize, usize) {
    let mut at = (0, 0);
    let lines = marked
        .split('\n')
        .enumerate()
        .map(|(r, l)| {
            if let Some(i) = l.chars().position(|c| c == '‸') {
                at = (r, i);
            }
            l.replace('‸', "")
        })
        .collect();
    (lines, at.0, at.1)
}

pub struct Vim {
    nvim: Nvim,
    pub snap: Snap,
    /// Última mensagem de erro do nvim (`E492: ...`) e quantas já vieram.
    pub error: Option<String>,
    pub errors: u32,
    /// Teclas do comando que está sendo montado (fora do modo de inserção).
    pending: Vec<String>,
    /// O que veio antes de abrir a linha de comando (`d` em `d/foo`).
    before_cmd: Vec<String>,
}

impl Vim {
    pub fn spawn() -> io::Result<Self> {
        let mut nvim = Nvim::spawn()?;
        nvim.lua(SETUP, vec![])?;
        let mut vim = Self {
            nvim,
            snap: Snap::default(),
            error: None,
            errors: 0,
            pending: Vec::new(),
            before_cmd: Vec::new(),
        };
        vim.refresh()?;
        Ok(vim)
    }

    /// Teclas do comando pela metade (o `showcmd` do vim).
    pub fn showcmd(&self) -> String {
        if self.snap.cmdline.is_some() {
            return String::new();
        }
        pretty(&self.pending.concat())
    }

    /// Volta pro modo normal, mesmo no meio de um comando ou gravando macro.
    fn back_to_normal(&mut self) -> io::Result<()> {
        for _ in 0..20 {
            self.nvim.input("<C-\\><C-N>")?;
            let (mode, blocking) = self.nvim.mode()?;
            if mode == "n" && !blocking {
                return Ok(());
            }
        }
        Err(io::Error::other("o nvim não volta pro modo normal"))
    }

    /// Começa um desafio: o texto com `‸` marcando o cursor.
    pub fn load(&mut self, marked: &str) -> io::Result<()> {
        self.back_to_normal()?;
        if self.snap.recording.is_some() {
            self.nvim.input("q")?;
            self.back_to_normal()?;
        }
        let (lines, row, col) = parse_marked(marked);
        let byte = byte_col(&lines[row], col);
        self.nvim.lua(
            LOAD,
            vec![Value::from(lines), Value::from(row + 1), Value::from(byte)],
        )?;
        self.pending.clear();
        self.before_cmd.clear();
        self.error = None;
        self.refresh()
    }

    /// Lê o estado do nvim. Só pode quando ele não está esperando tecla.
    fn refresh(&mut self) -> io::Result<()> {
        let v = self.nvim.lua(READ, vec![])?;
        let a = v.as_array().unwrap_or(&[]);
        let get = |i: usize| a.get(i).cloned().unwrap_or(Value::Nil);
        let int = |i: usize| get(i).as_i64().unwrap_or(0).max(0) as usize;
        let text = |i: usize| get(i).as_str().unwrap_or("").to_string();
        let lines: Vec<String> = get(1)
            .as_array()
            .unwrap_or(&[])
            .iter()
            .map(|l| l.as_str().unwrap_or("").to_string())
            .collect();
        let line = |r: usize| lines.get(r).map(String::as_str).unwrap_or("");
        let mode = text(0);
        let row = int(2).saturating_sub(1);
        let col = char_col(line(row), int(3));
        let visual = is_visual(&mode).then(|| {
            let vr = int(4).saturating_sub(1);
            (vr, char_col(line(vr), int(5).saturating_sub(1)))
        });
        let cmdtype = text(6);
        let cmdline = (!cmdtype.is_empty()).then(|| format!("{cmdtype}{}", text(7)));
        let err = text(8);
        if !err.is_empty() {
            self.error = Some(err);
            self.errors += 1;
        }
        self.snap = Snap {
            mode,
            blocking: false,
            lines,
            row,
            col,
            visual,
            cmdline,
            recording: text(9).chars().next(),
        };
        Ok(())
    }

    /// Manda uma tecla (na notação do vim) e diz que comando ela fechou.
    pub fn send(&mut self, key: &str) -> io::Result<Outcome> {
        let prev = self.snap.mode.clone();
        let insert = is_insert(&prev);
        let cmdline = prev.starts_with('c');
        let enter = cmdline && key == "<CR>";
        let mut out = Outcome::default();
        if enter {
            let v = self
                .nvim
                .lua("return {vim.fn.getcmdtype(), vim.fn.getcmdline()}", vec![])?;
            let a = v.as_array().unwrap_or(&[]);
            let kind = a.first().and_then(Value::as_str).unwrap_or("");
            let line = a.get(1).and_then(Value::as_str).unwrap_or("");
            out.quit = kind == ":" && is_quit(line);
            out.skip = kind == ":" && is_skip(line);
            out.reset = kind == ":" && is_reset(line);
            if out.quit || out.skip || out.reset || (kind == ":" && is_forbidden(line)) {
                self.nvim.input("<C-c>")?;
                self.pending.clear();
                self.refresh()?;
                return Ok(out);
            }
            self.pending = std::mem::take(&mut self.before_cmd);
            self.pending.push(format!("{kind}{line}"));
        } else if !insert && !cmdline {
            // Ctrl+Q é o Ctrl+V de quem tem o Ctrl+V tomado pelo terminal
            self.pending.push(match key {
                "<C-q>" => "<C-v>".to_string(),
                k => k.to_string(),
            });
        }

        self.nvim.input(key)?;
        let (mut mode, mut blocking) = self.nvim.mode()?;
        // "aperte Enter" de mensagem comprida: some sozinho
        if mode.starts_with('r') {
            self.nvim.input("<CR>")?;
            (mode, blocking) = self.nvim.mode()?;
        }
        if blocking {
            // esperando o resto do comando: o modo que o nvim diz agora é de
            // passagem (o `r` aparece como substituição), então fica o anterior
            self.snap.blocking = true;
        } else {
            self.refresh()?;
            mode = self.snap.mode.clone();
        }

        if mode.starts_with('c') && !cmdline {
            // abriu a linha de comando: guarda o que veio antes do `:` ou `/`
            let n = self.pending.len().saturating_sub(1);
            self.before_cmd = self.pending[..n].to_vec();
        }
        let rest = !blocking && (mode == "n" || is_insert(&mode));
        if insert {
            self.pending.clear();
        } else if rest {
            let keys = std::mem::take(&mut self.pending);
            let aborted = (cmdline && !enter)
                || keys
                    .last()
                    .is_some_and(|k| matches!(k.as_str(), "<Esc>" | "<C-c>"));
            if !keys.is_empty() && !aborted {
                out.commands.push(keys.concat());
            }
        }
        Ok(out)
    }

    /// Manda uma sequência inteira, tecla por tecla. Devolve os comandos.
    #[cfg(test)]
    pub fn send_all(&mut self, keys: &[String]) -> io::Result<Vec<String>> {
        let mut cmds = Vec::new();
        for k in keys {
            cmds.extend(self.send(k)?.commands);
        }
        Ok(cmds)
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// Os testes que precisam do nvim pulam se ele não estiver instalado.
    pub fn vim() -> Option<Vim> {
        match Vim::spawn() {
            Ok(v) => Some(v),
            Err(e) => {
                eprintln!("sem nvim, pulando: {e}");
                None
            }
        }
    }

    fn keys(s: &str) -> Vec<String> {
        split_keys(s)
    }

    #[test]
    fn splits_vim_notation() {
        assert_eq!(keys("ciw<Esc>"), ["c", "i", "w", "<Esc>"]);
        assert_eq!(keys("<<"), ["<lt>", "<lt>"]);
        assert_eq!(keys("di<"), ["d", "i", "<lt>"]);
        assert_eq!(keys("5<C-a>"), ["5", "<C-a>"]);
        assert_eq!(keys("f<Space>"), ["f", " "]);
        assert_eq!(keys("a<b>"), ["a", "<lt>", "b", ">"]);
        assert_eq!(text_keys("a<b\nc"), ["a", "<lt>", "b", "<CR>", "c"]);
        assert_eq!(pretty("<lt><lt>"), "<<");
        assert_eq!(VimKey::Char('<').notation(), "<lt>");
        assert_eq!(VimKey::Ctrl('A').notation(), "<C-a>");
    }

    #[test]
    fn marked_text_gives_cursor() {
        let (lines, r, c) = parse_marked("fn main() {\n    let ‸x = 1;\n}");
        assert_eq!(lines, ["fn main() {", "    let x = 1;", "}"]);
        assert_eq!((r, c), (1, 8));
        assert_eq!(char_col("ação x", byte_col("ação x", 5)), 5);
        assert!(is_quit("q") && is_quit("wq!") && is_quit(" x") && is_quit("qa!"));
        assert!(!is_quit("s/q/x/") && !is_quit("%s/a/b/"));
        assert!(is_forbidden("term") && is_forbidden("sus") && !is_forbidden("s/a/b/"));
        assert!(is_skip("pula") && is_skip(" skip") && !is_skip("pu") && !is_skip("put"));
        assert!(is_reset("e!") && is_reset("edit") && !is_reset("e foo") && !is_reset("echo"));
    }

    #[test]
    fn change_word_is_one_command() {
        let Some(mut v) = vim() else { return };
        v.load("let ‸x = 1;").unwrap();
        assert_eq!((v.snap.row, v.snap.col), (0, 4));
        assert_eq!(v.send_all(&keys("ci")).unwrap(), Vec::<String>::new());
        assert_eq!(v.showcmd(), "ci");
        assert_eq!(v.send("w").unwrap().commands, ["ciw"]);
        assert_eq!(v.snap.mode, "i");
        assert!(v.send_all(&text_keys("total")).unwrap().is_empty());
        assert!(v.send("<Esc>").unwrap().commands.is_empty());
        assert_eq!(v.snap.lines, ["let total = 1;"]);
        assert_eq!(v.snap.mode, "n");
    }

    #[test]
    fn counts_search_and_cmdline_are_whole_commands() {
        let Some(mut v) = vim() else { return };
        v.load("‸a b c d e").unwrap();
        v.send("2").unwrap();
        assert!(v.snap.blocking);
        assert_eq!(v.send_all(&keys("dw")).unwrap(), ["2dw"]);
        assert_eq!(v.snap.lines, ["c d e"]);
        assert_eq!(v.send_all(&keys("d/e<CR>")).unwrap(), ["d/e"]);
        assert_eq!(v.snap.lines, ["e"]);
        assert_eq!(v.send_all(&keys(":s/e/x/<CR>")).unwrap(), [":s/e/x/"]);
        assert_eq!(v.snap.lines, ["x"]);
        // desistir no meio não conta
        assert!(v.send_all(&keys("d<Esc>")).unwrap().is_empty());
        assert!(v.send_all(&keys(":s/x/y<Esc>")).unwrap().is_empty());
        assert_eq!(v.snap.lines, ["x"]);
        assert_eq!(v.send_all(&keys("u")).unwrap(), ["u"]);
        assert_eq!(v.snap.lines, ["e"]);
    }

    #[test]
    fn visual_and_shift_are_one_command_each() {
        let Some(mut v) = vim() else { return };
        v.load("‸um dois\ntres").unwrap();
        assert_eq!(v.send_all(&keys("viw")).unwrap(), Vec::<String>::new());
        assert!(v.snap.visual.is_some());
        assert_eq!(v.send_all(&keys("U")).unwrap(), ["viwU"]);
        assert_eq!(v.send_all(&keys(">>")).unwrap(), [">>"]);
        assert_eq!(v.snap.lines, ["    UM dois", "tres"]);
        assert_eq!(v.send_all(&keys("<<")).unwrap(), ["<lt><lt>"]);
        assert_eq!(v.snap.lines, ["UM dois", "tres"]);
    }

    #[test]
    fn quit_pauses_without_closing_nvim() {
        let Some(mut v) = vim() else { return };
        v.load("‸oi").unwrap();
        let mut last = Outcome::default();
        for k in keys(":wq<CR>") {
            last = v.send(&k).unwrap();
        }
        assert!(last.quit && last.commands.is_empty());
        assert_eq!(v.snap.mode, "n");
        assert_eq!(v.send_all(&keys("x")).unwrap(), ["x"]);
        assert_eq!(v.snap.lines, ["i"]);
        // os comandos do jogo também não chegam no nvim
        for (cmd, skip) in [(":pula<CR>", true), (":e!<CR>", false)] {
            for k in keys(cmd) {
                last = v.send(&k).unwrap();
            }
            assert_eq!((last.skip, last.reset), (skip, !skip), "{cmd}");
            assert!(last.commands.is_empty() && v.error.is_none(), "{cmd}");
            assert_eq!(v.snap.mode, "n");
        }
    }

    #[test]
    fn load_clears_undo_and_registers() {
        let Some(mut v) = vim() else { return };
        v.load("‸um").unwrap();
        v.send_all(&keys("yiwA <C-r>\"<Esc>")).unwrap();
        assert_eq!(v.snap.lines, ["um um"]);
        v.load("‸dois").unwrap();
        v.send_all(&keys("uP")).unwrap();
        assert_eq!(
            v.snap.lines,
            ["dois"],
            "nem desfaz o anterior nem cola o yank velho"
        );
        v.send_all(&keys("qqxq")).unwrap();
        assert_eq!(v.snap.recording, None);
        v.send_all(&keys("qa")).unwrap();
        assert_eq!(v.snap.recording, Some('a'));
        v.load("‸tres").unwrap();
        assert_eq!(v.snap.recording, None, "carregar para de gravar");
        assert_eq!(v.snap.lines, ["tres"]);
    }

    #[test]
    fn errors_are_reported() {
        let Some(mut v) = vim() else { return };
        v.load("‸x").unwrap();
        v.send_all(&keys(":naoexiste<CR>")).unwrap();
        assert!(v.error.as_deref().unwrap_or("").starts_with("E492"));
    }
}
