//! A linha de comando, com os atalhos do readline (o editor de linha do bash).
//! Cada atalho faz o mesmo que no bash, inclusive o "kill ring": o que o
//! Ctrl+U/K/W/Alt+D apaga vai pra um buffer que o Ctrl+Y cola de volta.

/// Os atalhos que valem combo. A ordem é a do painel de golpes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Bind {
    CtrlA,
    CtrlE,
    CtrlB,
    CtrlF,
    AltB,
    AltF,
    CtrlU,
    CtrlK,
    CtrlW,
    AltBackspace,
    AltD,
    CtrlY,
    CtrlH,
    CtrlD,
    CtrlT,
    AltU,
    AltL,
    AltC,
}

impl Bind {
    pub const ALL: [Bind; 18] = [
        Bind::CtrlA,
        Bind::CtrlE,
        Bind::CtrlB,
        Bind::CtrlF,
        Bind::AltB,
        Bind::AltF,
        Bind::CtrlU,
        Bind::CtrlK,
        Bind::CtrlW,
        Bind::AltBackspace,
        Bind::AltD,
        Bind::CtrlY,
        Bind::CtrlH,
        Bind::CtrlD,
        Bind::CtrlT,
        Bind::AltU,
        Bind::AltL,
        Bind::AltC,
    ];

    pub fn index(self) -> usize {
        self as usize
    }

    pub fn label(self) -> &'static str {
        match self {
            Bind::CtrlA => "Ctrl+A",
            Bind::CtrlE => "Ctrl+E",
            Bind::CtrlB => "Ctrl+B",
            Bind::CtrlF => "Ctrl+F",
            Bind::AltB => "Alt+B",
            Bind::AltF => "Alt+F",
            Bind::CtrlU => "Ctrl+U",
            Bind::CtrlK => "Ctrl+K",
            Bind::CtrlW => "Ctrl+W",
            Bind::AltBackspace => "Alt+⌫",
            Bind::AltD => "Alt+D",
            Bind::CtrlY => "Ctrl+Y",
            Bind::CtrlH => "Ctrl+H",
            Bind::CtrlD => "Ctrl+D",
            Bind::CtrlT => "Ctrl+T",
            Bind::AltU => "Alt+U",
            Bind::AltL => "Alt+L",
            Bind::AltC => "Alt+C",
        }
    }

    /// Curto: cabe no painel de golpes.
    pub fn desc(self) -> &'static str {
        match self {
            Bind::CtrlA => "início",
            Bind::CtrlE => "fim",
            Bind::CtrlB => "← letra",
            Bind::CtrlF => "→ letra",
            Bind::AltB => "← palavra",
            Bind::AltF => "→ palavra",
            Bind::CtrlU => "apaga ← tudo",
            Bind::CtrlK => "apaga → tudo",
            Bind::CtrlW => "apaga ← palavra",
            Bind::AltBackspace => "apaga ← pedaço",
            Bind::AltD => "apaga → palavra",
            Bind::CtrlY => "cola o apagado",
            Bind::CtrlH => "apaga ← letra",
            Bind::CtrlD => "apaga → letra",
            Bind::CtrlT => "troca 2 letras",
            Bind::AltU => "MAIÚSCULA",
            Bind::AltL => "minúscula",
            Bind::AltC => "Capitaliza",
        }
    }

    pub fn op(self) -> Op {
        match self {
            Bind::CtrlA => Op::Home,
            Bind::CtrlE => Op::End,
            Bind::CtrlB => Op::Left,
            Bind::CtrlF => Op::Right,
            Bind::AltB => Op::WordLeft,
            Bind::AltF => Op::WordRight,
            Bind::CtrlU => Op::KillToStart,
            Bind::CtrlK => Op::KillToEnd,
            Bind::CtrlW => Op::KillBigWordBack,
            Bind::AltBackspace => Op::KillWordBack,
            Bind::AltD => Op::KillWordFwd,
            Bind::CtrlY => Op::Yank,
            Bind::CtrlH => Op::Backspace,
            Bind::CtrlD => Op::Delete,
            Bind::CtrlT => Op::Transpose,
            Bind::AltU => Op::Upcase,
            Bind::AltL => Op::Downcase,
            Bind::AltC => Op::Capitalize,
        }
    }

    /// Ctrl+letra.
    pub fn ctrl(c: char) -> Option<Bind> {
        Some(match c {
            'a' => Bind::CtrlA,
            'e' => Bind::CtrlE,
            'b' => Bind::CtrlB,
            'f' => Bind::CtrlF,
            'u' => Bind::CtrlU,
            'k' => Bind::CtrlK,
            'w' => Bind::CtrlW,
            'y' => Bind::CtrlY,
            'h' => Bind::CtrlH,
            'd' => Bind::CtrlD,
            't' => Bind::CtrlT,
            _ => return None,
        })
    }

    /// Alt+letra.
    pub fn alt(c: char) -> Option<Bind> {
        Some(match c {
            'b' => Bind::AltB,
            'f' => Bind::AltF,
            'd' => Bind::AltD,
            'u' => Bind::AltU,
            'l' => Bind::AltL,
            'c' => Bind::AltC,
            _ => return None,
        })
    }
}

/// O que a linha sabe fazer. As setas, Home, End, Backspace e Delete do
/// teclado caem aqui direto, sem passar por `Bind` (não valem combo).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Op {
    Insert(char),
    Left,
    Right,
    Home,
    End,
    WordLeft,
    WordRight,
    Backspace,
    Delete,
    KillToStart,
    KillToEnd,
    /// Ctrl+W: a palavra vai até o espaço.
    KillBigWordBack,
    /// Alt+Backspace: a palavra é só letra e número.
    KillWordBack,
    KillWordFwd,
    Yank,
    Transpose,
    Upcase,
    Downcase,
    Capitalize,
}

impl Op {
    fn is_kill(self) -> bool {
        matches!(
            self,
            Op::KillToStart
                | Op::KillToEnd
                | Op::KillBigWordBack
                | Op::KillWordBack
                | Op::KillWordFwd
        )
    }
}

/// O que uma tecla mudou na linha. O app usa pra saber de onde soltar efeito.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Change {
    /// Cursor antes e depois.
    pub from: usize,
    pub to: usize,
    /// Texto que saiu e a posição onde ele estava.
    pub removed: Option<(usize, String)>,
    /// Faixa de letras que entrou ou mudou (colar, trocar, maiúscula).
    pub touched: Option<(usize, usize)>,
}

impl Change {
    pub fn did_something(&self) -> bool {
        self.from != self.to || self.removed.is_some() || self.touched.is_some()
    }
}

pub const MAX_LEN: usize = 120;

/// Marca a posição do cursor no texto inicial de um desafio de edição.
pub const CURSOR_MARK: char = '‸';

#[derive(Clone, Debug, Default)]
pub struct Editor {
    chars: Vec<char>,
    cursor: usize,
    kill: String,
    last_was_kill: bool,
}

fn word_char(c: char) -> bool {
    c.is_alphanumeric()
}

impl Editor {
    /// Linha com o cursor onde estiver o `‸` (ou no fim, se não tiver).
    #[cfg(test)]
    pub fn with(marked: &str) -> Self {
        let mut e = Self::default();
        e.set(marked);
        e
    }

    pub fn set(&mut self, marked: &str) {
        self.chars = marked.chars().filter(|&c| c != CURSOR_MARK).collect();
        self.cursor = marked
            .chars()
            .position(|c| c == CURSOR_MARK)
            .unwrap_or(self.chars.len());
        self.last_was_kill = false;
    }

    pub fn clear(&mut self) {
        self.chars.clear();
        self.cursor = 0;
        self.last_was_kill = false;
    }

    pub fn text(&self) -> String {
        self.chars.iter().collect()
    }

    pub fn chars(&self) -> &[char] {
        &self.chars
    }

    pub fn cursor(&self) -> usize {
        self.cursor
    }

    pub fn len(&self) -> usize {
        self.chars.len()
    }

    #[cfg(test)]
    pub fn is_empty(&self) -> bool {
        self.chars.is_empty()
    }

    /// Começo da palavra antes do cursor (Alt+B).
    fn word_start(&self, mut pos: usize) -> usize {
        while pos > 0 && !word_char(self.chars[pos - 1]) {
            pos -= 1;
        }
        while pos > 0 && word_char(self.chars[pos - 1]) {
            pos -= 1;
        }
        pos
    }

    /// Fim da palavra depois do cursor (Alt+F).
    fn word_end(&self, mut pos: usize) -> usize {
        let len = self.chars.len();
        while pos < len && !word_char(self.chars[pos]) {
            pos += 1;
        }
        while pos < len && word_char(self.chars[pos]) {
            pos += 1;
        }
        pos
    }

    /// Começo da "palavra grande" (até o espaço) antes do cursor (Ctrl+W).
    fn big_word_start(&self, mut pos: usize) -> usize {
        while pos > 0 && self.chars[pos - 1].is_whitespace() {
            pos -= 1;
        }
        while pos > 0 && !self.chars[pos - 1].is_whitespace() {
            pos -= 1;
        }
        pos
    }

    /// Tira `a..b` da linha. Se `kill`, guarda no buffer do Ctrl+Y: apagar
    /// várias vezes seguidas junta tudo, como no bash.
    fn cut(&mut self, a: usize, b: usize, kill: bool, ch: &mut Change) {
        if a >= b {
            return;
        }
        let gone: String = self.chars.drain(a..b).collect();
        if kill {
            if self.last_was_kill {
                if a < self.cursor {
                    self.kill.insert_str(0, &gone);
                } else {
                    self.kill.push_str(&gone);
                }
            } else {
                self.kill = gone.clone();
            }
        }
        if self.cursor > a {
            self.cursor = a.max(self.cursor.saturating_sub(b - a));
        }
        ch.removed = Some((a, gone));
    }

    fn map_word(&mut self, f: impl Fn(usize, char) -> char, ch: &mut Change) {
        let start = self.cursor;
        let end = self.word_end(start);
        let mut first = None;
        for i in start..end {
            if word_char(self.chars[i]) {
                let k = *first.get_or_insert(i);
                self.chars[i] = f(i - k, self.chars[i]);
            }
        }
        self.cursor = end;
        if let Some(k) = first {
            ch.touched = Some((k, end));
        }
    }

    pub fn apply(&mut self, op: Op) -> Change {
        let len = self.chars.len();
        let mut ch = Change {
            from: self.cursor,
            ..Change::default()
        };
        match op {
            Op::Insert(c) => {
                if len < MAX_LEN && !c.is_control() {
                    self.chars.insert(self.cursor, c);
                    ch.touched = Some((self.cursor, self.cursor + 1));
                    self.cursor += 1;
                }
            }
            Op::Left => self.cursor = self.cursor.saturating_sub(1),
            Op::Right => self.cursor = (self.cursor + 1).min(len),
            Op::Home => self.cursor = 0,
            Op::End => self.cursor = len,
            Op::WordLeft => self.cursor = self.word_start(self.cursor),
            Op::WordRight => self.cursor = self.word_end(self.cursor),
            Op::Backspace => {
                let c = self.cursor;
                self.cut(c.saturating_sub(1), c, false, &mut ch);
            }
            Op::Delete => {
                let c = self.cursor;
                self.cut(c, (c + 1).min(len), false, &mut ch);
            }
            Op::KillToStart => self.cut(0, self.cursor, true, &mut ch),
            Op::KillToEnd => self.cut(self.cursor, len, true, &mut ch),
            Op::KillBigWordBack => {
                let c = self.cursor;
                self.cut(self.big_word_start(c), c, true, &mut ch);
            }
            Op::KillWordBack => {
                let c = self.cursor;
                self.cut(self.word_start(c), c, true, &mut ch);
            }
            Op::KillWordFwd => {
                let c = self.cursor;
                self.cut(c, self.word_end(c), true, &mut ch);
            }
            Op::Yank => {
                let paste: Vec<char> = self.kill.chars().collect();
                let n = paste.len().min(MAX_LEN.saturating_sub(len));
                if n > 0 {
                    let at = self.cursor;
                    self.chars.splice(at..at, paste[..n].iter().copied());
                    self.cursor += n;
                    ch.touched = Some((at, at + n));
                }
            }
            Op::Transpose => {
                // no fim da linha troca as duas últimas; no meio, a de trás
                // com a da frente e anda uma casa
                if len >= 2 && self.cursor > 0 {
                    let i = if self.cursor == len {
                        len - 1
                    } else {
                        self.cursor
                    };
                    self.chars.swap(i - 1, i);
                    self.cursor = i + 1;
                    ch.touched = Some((i - 1, i + 1));
                }
            }
            Op::Upcase => self.map_word(|_, c| c.to_uppercase().next().unwrap_or(c), &mut ch),
            Op::Downcase => self.map_word(|_, c| c.to_lowercase().next().unwrap_or(c), &mut ch),
            Op::Capitalize => self.map_word(
                |i, c| {
                    let mut it = if i == 0 {
                        c.to_uppercase().collect::<Vec<_>>()
                    } else {
                        c.to_lowercase().collect::<Vec<_>>()
                    };
                    it.pop().unwrap_or(c)
                },
                &mut ch,
            ),
        }
        self.last_was_kill = op.is_kill();
        ch.to = self.cursor;
        ch
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(start: &str, ops: &[Op]) -> (String, usize) {
        let mut e = Editor::with(start);
        for &op in ops {
            e.apply(op);
        }
        (e.text(), e.cursor())
    }

    #[test]
    fn marker_sets_cursor() {
        let e = Editor::with("ls -l‸la");
        assert_eq!((e.text(), e.cursor()), ("ls -lla".into(), 5));
        let e = Editor::with("cat");
        assert_eq!(e.cursor(), 3);
    }

    #[test]
    fn moves_like_bash() {
        assert_eq!(run("echo ola mundo", &[Op::Home]).1, 0);
        assert_eq!(run("‸echo ola", &[Op::End]).1, 8);
        // Alt+B para no começo do pedaço de letras: "log.txt" são dois
        assert_eq!(run("cat log.txt", &[Op::WordLeft]).1, 8);
        assert_eq!(run("cat log.txt", &[Op::WordLeft, Op::WordLeft]).1, 4);
        assert_eq!(run("‸git commit -m", &[Op::WordRight, Op::WordRight]).1, 10);
        assert_eq!(run("ab", &[Op::Left, Op::Left, Op::Left]).1, 0);
        assert_eq!(run("‸ab", &[Op::Right, Op::Right, Op::Right]).1, 2);
    }

    #[test]
    fn kills_like_bash() {
        assert_eq!(
            run("cat log.txt‸ | wc -l", &[Op::KillToEnd]).0,
            "cat log.txt"
        );
        assert_eq!(run("rm -rf ‸/", &[Op::KillToStart]), ("/".into(), 0));
        // Ctrl+W vai até o espaço; Alt+Backspace para na pontuação
        assert_eq!(run("cat log.txt", &[Op::KillBigWordBack]).0, "cat ");
        assert_eq!(run("cat log.txt", &[Op::KillWordBack]).0, "cat log.");
        assert_eq!(run("cat log.txt  ", &[Op::KillBigWordBack]).0, "cat ");
        assert_eq!(
            run("‸vim notas.txt", &[Op::KillWordFwd]),
            (" notas.txt".into(), 0)
        );
        assert_eq!(run("ls -l‸la", &[Op::Delete]).0, "ls -la");
        assert_eq!(run("cd ...", &[Op::Backspace]).0, "cd ..");
    }

    #[test]
    fn yank_pastes_last_kill() {
        let ops = [Op::KillBigWordBack, Op::Yank, Op::Insert(' '), Op::Yank];
        assert_eq!(run("cp foto.png", &ops).0, "cp foto.png foto.png");
    }

    #[test]
    fn consecutive_kills_join() {
        let ops = [Op::KillBigWordBack, Op::KillBigWordBack, Op::Home, Op::Yank];
        assert_eq!(run("echo ola mundo", &ops).0, "ola mundoecho ");
    }

    #[test]
    fn transpose_like_bash() {
        assert_eq!(run("sl", &[Op::Transpose]), ("ls".into(), 2));
        assert_eq!(
            run("git stau‸ts", &[Op::Transpose]),
            ("git status".into(), 9)
        );
        assert_eq!(
            run("‸ab", &[Op::Transpose]).0,
            "ab",
            "no começo não faz nada"
        );
    }

    #[test]
    fn case_words() {
        assert_eq!(
            run("grep ‸erro log.txt", &[Op::Upcase]),
            ("grep ERRO log.txt".into(), 9)
        );
        assert_eq!(run("‸ECHO oi", &[Op::Downcase]).0, "echo oi");
        let ops = [Op::Capitalize, Op::Capitalize];
        assert_eq!(run("echo ‸ola mUNDO", &ops).0, "echo Ola Mundo");
    }

    #[test]
    fn change_reports_what_happened() {
        let mut e = Editor::with("cat log.txt");
        let ch = e.apply(Op::KillBigWordBack);
        assert_eq!(ch.removed, Some((4, "log.txt".into())));
        assert_eq!((ch.from, ch.to), (11, 4));
        let ch = e.apply(Op::End);
        assert!(!ch.did_something(), "já estava no fim");
    }

    #[test]
    fn line_has_a_limit() {
        let mut e = Editor::default();
        for _ in 0..MAX_LEN + 10 {
            e.apply(Op::Insert('a'));
        }
        assert_eq!(e.len(), MAX_LEN);
    }

    #[test]
    fn every_bind_has_a_key() {
        for b in Bind::ALL {
            let found = ('a'..='z').any(|c| Bind::ctrl(c) == Some(b) || Bind::alt(c) == Some(b));
            assert!(found || b == Bind::AltBackspace, "{b:?} sem tecla");
            assert_eq!(Bind::ALL[b.index()], b);
        }
    }
}
