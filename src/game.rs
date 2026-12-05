//! Regras: digitar e editar comandos, combo, golpes, pontos, vidas, tempo.
//! Não desenha nada; devolve "deixas" (`Cue`) que o app transforma em efeito.

use crate::{
    editor::{Bind, Change, Editor, Op},
    juice::Rng,
    levels::{self, Challenge},
    vim::{Vim, VimKey},
    vimlevels::{LANGS, Lang, VIM_LEVELS},
};

pub const MAX_LIVES: u8 = 3;
pub const BANNER_SECS: f32 = 1.6;
/// Acertar com metade do tempo sobrando é crítico.
pub const CRIT_FRAC: f32 = 0.5;
const CRIT_BONUS: f32 = 1.5;
/// Sem nenhuma letra errada no caminho.
const CLEAN_BONUS: f32 = 1.2;
/// Golpe da receita usado numa edição.
const BIND_POINTS: f32 = 40.0;
/// Errou a letra e consertou com Ctrl+W, Alt+Backspace ou Ctrl+U.
const FIX_POINTS: f32 = 60.0;
/// Modo vim: resolver com menos teclas que a receita (o "par").
const BIRDIE_BONUS: f32 = 1.25;

/// Uma velocidade: quanto multiplica o tempo de cada comando (`None`: o
/// relógio não corre e ninguém perde por tempo) e quanto multiplica os pontos
/// (mais rápido vale mais, pro recorde ser justo).
#[derive(Clone, Copy, Debug)]
pub struct Speed {
    pub name: &'static str,
    pub time: Option<f32>,
    pub points: f32,
}

const fn speed(name: &'static str, time: Option<f32>, points: f32) -> Speed {
    Speed { name, time, points }
}

pub const SPEEDS: [Speed; 6] = [
    speed("sem tempo", None, 0.25),
    speed("tartaruga", Some(2.0), 0.5),
    speed("lento", Some(1.5), 0.75),
    speed("normal", Some(1.0), 1.0),
    speed("rápido", Some(0.75), 1.25),
    speed("insano", Some(0.55), 1.5),
];
pub const DEFAULT_SPEED: usize = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    Title,
    /// Escolhendo os golpes do treino.
    PracticeSetup,
    /// Escolhendo níveis e linguagens do treino vim.
    VimPracticeSetup,
    Playing,
    GameOver,
    Won,
    /// Fim do treino.
    Summary,
}

/// Partida valendo (vidas, relógio, recorde) ou treino (sem nada disso:
/// errar só faz tentar de novo, e Tab pula).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Arcade,
    Practice,
    /// Trechos de código num neovim de verdade.
    Vim,
    /// O vim sem vida nem relógio, só com os níveis e linguagens marcados.
    VimPractice,
}

/// Uma tecla que chega na partida.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Input {
    /// Tecla comum: letra, setas, Backspace, Delete, Home, End.
    Op(Op),
    /// Atalho do readline: vale combo quando é golpe da receita.
    Bind(Bind),
    Enter,
    /// Tab: pula o desafio (só no treino).
    Skip,
    /// Modo vim: a tecla vai direto pro nvim.
    Vim(VimKey),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Feedback {
    None,
    Hit {
        points: u64,
        crit: bool,
        clean: bool,
        milestone: Option<u32>,
        /// Modo vim: (teclas usadas, par da receita).
        golf: Option<(u32, u32)>,
    },
    Miss {
        target: &'static str,
        timeout: bool,
    },
    Skipped {
        target: &'static str,
    },
    /// Modo vim: `:e!` pôs o texto de volta como começou.
    Reset,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Cue {
    Started,
    /// Nível novo: mostra o banner. `life`: ganhou uma vida de volta.
    LevelUp {
        life: bool,
    },
    /// Desafio novo na tela. `after_hit`: o anterior foi acertado.
    Shown {
        after_hit: bool,
    },
    /// Letra digitada. `ok`: bateu com o alvo.
    Typed {
        change: Change,
        ok: bool,
    },
    /// Seta, Backspace, Delete: mexeu na linha sem golpe.
    Edited {
        change: Change,
    },
    /// Atalho usado. `credited`: era golpe da receita e somou combo.
    Bind {
        bind: Bind,
        change: Change,
        credited: bool,
        milestone: bool,
    },
    /// Consertou um erro com golpe: somou combo.
    Fixed {
        bind: Bind,
        milestone: bool,
    },
    /// `at`: o desafio acertado (o jogo já passou pro próximo).
    Hit {
        at: usize,
        points: u64,
        crit: bool,
        clean: bool,
        milestone: bool,
    },
    /// Errou ou o tempo acabou. `broke`: o combo que se perdeu.
    Miss {
        at: usize,
        broke: u32,
        timeout: bool,
    },
    /// Pulou com Tab (treino).
    Skipped {
        at: usize,
    },
    /// Modo vim: um comando terminou. `credited`: era da receita e somou combo.
    VimCmd {
        cmd: String,
        credited: bool,
        milestone: bool,
    },
    /// Modo vim: o texto mudou. `removed`: (linha, coluna, texto) que saiu,
    /// no texto de antes; `rows`: faixa de linhas mexidas no de agora.
    VimChanged {
        removed: Vec<(usize, usize, String)>,
        rows: (usize, usize),
    },
    /// O nvim reclamou (`E492: ...`).
    VimError,
    GameOver,
    Won,
    /// Saiu do treino: tela de resumo.
    Summary,
}

pub struct Game {
    pub screen: Screen,
    pub paused: bool,
    pub run: Vec<Challenge>,
    pub index: usize,
    pub line: Editor,
    pub score: u64,
    pub combo: u32,
    pub best_combo: u32,
    pub lives: u8,
    pub hits: u32,
    pub time_left: f32,
    pub banner: f32,
    pub banner_life: bool,
    pub feedback: Feedback,
    /// Golpes da receita já usados neste desafio (cada um vale uma vez).
    pub credited: Vec<Bind>,
    /// Nenhuma letra errada neste desafio.
    pub clean: bool,
    /// Já ganhou o bônus de conserto neste desafio.
    pub fixed: bool,
    pub bind_uses: [u32; Bind::ALL.len()],
    pub keys_ok: u32,
    pub keys_bad: u32,
    /// Segundos jogando de fato (sem banner nem pausa), pra calcular o WPM.
    pub active: f32,
    pub record: u64,
    pub new_record: bool,
    /// Índice em `SPEEDS`.
    pub speed: usize,
    pub mode: Mode,
    /// Golpes escolhidos pro treino (passa de uma partida pra outra).
    pub practice: Vec<Bind>,
    /// Segundos no desafio atual (contando as tentativas erradas).
    pub elapsed: f32,
    /// Quanto levou o último acerto, e a soma de todos (pra média do treino).
    pub last_secs: f32,
    pub hit_secs: f32,
    /// Treino: Enter errado (tenta de novo) e desafios pulados.
    pub misses: u32,
    pub skips: u32,
    /// O neovim do modo vim (sobe na primeira partida e fica).
    pub vim: Option<Vim>,
    pub vim_record: u64,
    /// Teclas no desafio vim atual (pra comparar com o par).
    pub vim_keys: u32,
    /// Comandos da receita já usados neste desafio.
    pub vim_credited: Vec<String>,
    /// Comandos vim terminados na partida, e acertos no par ou abaixo.
    pub vim_cmds: u32,
    pub pars: u32,
    /// Teclas antes de abrir a linha de comando: o `:q` de pausar não conta.
    cmd_mark: u32,
    /// Treino vim: níveis (índices em `VIM_LEVELS`) e linguagens marcados.
    pub vim_levels: Vec<usize>,
    pub vim_langs: Vec<Lang>,
    /// Quantas vezes cada comando vim terminou (pro resumo do treino).
    pub cmd_uses: Vec<(String, u32)>,
    /// Quantas vezes recomeçou um desafio com `:e!`.
    pub resets: u32,
    rng: Rng,
}

/// Quanto do começo e do fim da linha já bate com o alvo. Digitando, só o
/// começo conta (o fim vazio "bateria" com qualquer coisa).
pub fn matched(line: &[char], target: &str, edit: bool) -> (usize, usize) {
    let t: Vec<char> = target.chars().collect();
    let prefix = line.iter().zip(&t).take_while(|(a, b)| a == b).count();
    if !edit {
        return (prefix, 0);
    }
    let room = line.len().min(t.len()) - prefix;
    let suffix = line
        .iter()
        .rev()
        .zip(t.iter().rev())
        .take(room)
        .take_while(|(a, b)| a == b)
        .count();
    (prefix, suffix)
}

impl Game {
    pub fn new(rng: Rng, record: u64) -> Self {
        let mut rng = rng;
        let run = levels::build_run(&mut rng);
        Self {
            screen: Screen::Title,
            paused: false,
            run,
            index: 0,
            line: Editor::default(),
            score: 0,
            combo: 0,
            best_combo: 0,
            lives: MAX_LIVES,
            hits: 0,
            time_left: 0.0,
            banner: 0.0,
            banner_life: false,
            feedback: Feedback::None,
            credited: Vec::new(),
            clean: true,
            fixed: false,
            bind_uses: [0; Bind::ALL.len()],
            keys_ok: 0,
            keys_bad: 0,
            active: 0.0,
            record,
            new_record: false,
            speed: DEFAULT_SPEED,
            mode: Mode::Arcade,
            practice: Vec::new(),
            elapsed: 0.0,
            last_secs: 0.0,
            hit_secs: 0.0,
            misses: 0,
            skips: 0,
            vim: None,
            vim_record: 0,
            vim_keys: 0,
            vim_credited: Vec::new(),
            vim_cmds: 0,
            pars: 0,
            cmd_mark: 0,
            vim_levels: (0..VIM_LEVELS.len()).collect(),
            vim_langs: LANGS.to_vec(),
            cmd_uses: Vec::new(),
            resets: 0,
            rng,
        }
    }

    pub fn vim_mode(&self) -> bool {
        matches!(self.mode, Mode::Vim | Mode::VimPractice)
    }

    /// O recorde do modo atual.
    pub fn best(&self) -> u64 {
        if self.vim_mode() {
            self.vim_record
        } else {
            self.record
        }
    }

    pub fn practicing(&self) -> bool {
        matches!(self.mode, Mode::Practice | Mode::VimPractice)
    }

    pub fn current(&self) -> &Challenge {
        &self.run[self.index.min(self.run.len() - 1)]
    }

    pub fn is_edit(&self) -> bool {
        self.current().edit.is_some()
    }

    pub fn multiplier(&self) -> u32 {
        1 + self.combo / 5
    }

    /// Segundos pro comando atual, já com a velocidade.
    pub fn time_limit(&self) -> f32 {
        self.current().time_limit() * SPEEDS[self.speed].time.unwrap_or(1.0)
    }

    /// O relógio corre? Na velocidade "sem tempo" e no treino, não.
    pub fn timed(&self) -> bool {
        !self.practicing() && SPEEDS[self.speed].time.is_some()
    }

    pub fn time_frac(&self) -> f32 {
        (self.time_left / self.time_limit()).clamp(0.0, 1.0)
    }

    pub fn speed_name(&self) -> &'static str {
        SPEEDS[self.speed].name
    }

    fn speed_bonus(&self) -> f32 {
        if self.practicing() {
            1.0
        } else {
            SPEEDS[self.speed].points
        }
    }

    /// Muda a velocidade `delta` passos. No meio de um comando, o tempo que
    /// sobra muda na mesma proporção. Devolve se mudou.
    pub fn change_speed(&mut self, delta: i32) -> bool {
        let last = SPEEDS.len() as i32 - 1;
        let new = (self.speed as i32 + delta).clamp(0, last) as usize;
        if new == self.speed {
            return false;
        }
        let (old_time, new_time) = (SPEEDS[self.speed].time, SPEEDS[new].time);
        self.speed = new;
        match (old_time, new_time) {
            (Some(a), Some(b)) => self.time_left *= b / a,
            // o relógio volta a correr: começa cheio
            (None, Some(_)) => self.time_left = self.time_limit(),
            _ => {}
        }
        true
    }

    /// Palavras por minuto (5 letras = 1 palavra), só com letra certa.
    pub fn wpm(&self) -> u32 {
        if self.active < 2.0 {
            return 0;
        }
        (self.keys_ok as f32 / 5.0 / (self.active / 60.0)).round() as u32
    }

    pub fn accuracy(&self) -> u32 {
        let total = self.keys_ok + self.keys_bad;
        if total == 0 {
            return 100;
        }
        (self.keys_ok as f32 * 100.0 / total as f32).round() as u32
    }

    /// Partida nova no modo `mode`. Fica o que passa de uma pra outra:
    /// velocidade, recordes, escolhas do treino e o nvim já aberto.
    fn fresh(&mut self, mode: Mode) {
        let rng = Rng::from_seed(self.rng.next_u64());
        *self = Self {
            screen: Screen::Playing,
            mode,
            speed: self.speed,
            practice: std::mem::take(&mut self.practice),
            vim: self.vim.take(),
            vim_record: self.vim_record,
            vim_levels: std::mem::take(&mut self.vim_levels),
            vim_langs: std::mem::take(&mut self.vim_langs),
            ..Self::new(rng, self.record)
        };
    }

    pub fn start(&mut self) -> Vec<Cue> {
        self.fresh(Mode::Arcade);
        let mut cues = vec![Cue::Started];
        self.load(&mut cues, None, false);
        cues
    }

    /// Começa o treino com os golpes de `practice`. Sem nenhuma edição que use
    /// esses golpes, fica na escolha.
    pub fn start_practice(&mut self) -> Vec<Cue> {
        self.fresh(Mode::Practice);
        self.run.clear();
        self.top_up();
        if self.run.is_empty() {
            self.screen = Screen::PracticeSetup;
            return Vec::new();
        }
        let mut cues = vec![Cue::Started];
        self.load(&mut cues, None, false);
        cues
    }

    /// Começa a partida do modo vim. Sobe o nvim na primeira vez (ele fica
    /// rodando pras próximas). Sem nvim, devolve o motivo pra mostrar.
    pub fn start_vim(&mut self) -> Result<Vec<Cue>, String> {
        self.open_vim()?;
        self.fresh(Mode::Vim);
        self.run = levels::vim_run(&mut self.rng);
        let mut cues = vec![Cue::Started];
        self.load(&mut cues, None, false);
        Ok(cues)
    }

    /// Treino vim com os níveis e linguagens marcados. Sem nenhum desafio
    /// que bata, fica na escolha (e devolve nada).
    pub fn start_vim_practice(&mut self) -> Result<Vec<Cue>, String> {
        if crate::vimlevels::practice_size(&self.vim_levels, &self.vim_langs) == 0 {
            self.screen = Screen::VimPracticeSetup;
            return Ok(Vec::new());
        }
        self.open_vim()?;
        self.fresh(Mode::VimPractice);
        self.run.clear();
        self.top_up();
        let mut cues = vec![Cue::Started];
        self.load(&mut cues, None, false);
        Ok(cues)
    }

    /// Sobe o nvim se ainda não está de pé. Sem nvim, devolve o motivo.
    fn open_vim(&mut self) -> Result<(), String> {
        if self.vim.is_none() {
            self.vim = Some(Vim::spawn().map_err(|e| nvim_error(&e))?);
        }
        Ok(())
    }

    /// Põe o texto do desafio no nvim. Se o nvim caiu, sobe outro.
    fn vim_load(&mut self, start: &str) {
        let ok = self.vim.as_mut().is_some_and(|v| v.load(start).is_ok());
        if !ok {
            self.vim = Vim::spawn().ok();
            if let Some(v) = self.vim.as_mut() {
                let _ = v.load(start);
            }
        }
    }

    /// Sai do treino pro resumo. O recorde não muda: treino não vale ponto de verdade.
    pub fn finish_practice(&mut self) -> Vec<Cue> {
        self.screen = Screen::Summary;
        self.paused = false;
        self.line.clear();
        vec![Cue::Summary]
    }

    /// Treino não acaba: quando a fila está no fim, embaralha outra volta.
    fn top_up(&mut self) {
        while self.run.len() < self.index + 4 {
            let mut more = if self.vim_mode() {
                levels::vim_practice_run(&self.vim_levels, &self.vim_langs, &mut self.rng)
            } else {
                levels::practice_run(&self.practice, &mut self.rng)
            };
            if more.is_empty() {
                return;
            }
            // não repete o último logo de cara
            if let Some(last) = self.run.last()
                && more.len() > 1
                && more[0].target == last.target
            {
                let n = more.len() - 1;
                more.swap(0, n);
            }
            self.run.extend(more);
        }
    }

    pub fn toggle_pause(&mut self) {
        if self.screen == Screen::Playing {
            self.paused = !self.paused;
        }
    }

    fn load(&mut self, cues: &mut Vec<Cue>, prev_level: Option<usize>, after_hit: bool) {
        let ch = *self.current();
        match ch.vim {
            Some(ed) => {
                self.line.clear();
                self.vim_load(ed.start);
            }
            None => self.line.set(ch.start()),
        }
        self.vim_keys = 0;
        self.vim_credited.clear();
        self.credited.clear();
        self.clean = true;
        self.fixed = false;
        self.elapsed = 0.0;
        self.time_left = self.time_limit();
        // o treino mistura os níveis: o banner só aparece na entrada
        let new_level = match prev_level {
            None => true,
            Some(p) => p != ch.level && !self.practicing(),
        };
        if new_level {
            // passar de nível devolve uma vida
            let life = prev_level.is_some() && self.lives < MAX_LIVES;
            if life {
                self.lives += 1;
            }
            self.banner = BANNER_SECS;
            self.banner_life = life;
            cues.push(Cue::LevelUp { life });
        } else {
            cues.push(Cue::Shown { after_hit });
        }
    }

    fn advance(&mut self, cues: &mut Vec<Cue>, after_hit: bool) {
        let prev = self.current().level;
        self.index += 1;
        if self.practicing() {
            self.top_up();
        }
        if self.index >= self.run.len() {
            self.line.clear();
            self.finish(Screen::Won, cues);
            return;
        }
        self.load(cues, Some(prev), after_hit);
    }

    fn finish(&mut self, screen: Screen, cues: &mut Vec<Cue>) {
        self.screen = screen;
        self.paused = false;
        let best = if self.vim_mode() {
            &mut self.vim_record
        } else {
            &mut self.record
        };
        if self.score > *best {
            *best = self.score;
            self.new_record = true;
        }
        cues.push(if screen == Screen::Won {
            Cue::Won
        } else {
            Cue::GameOver
        });
    }

    /// Sobe o combo. Devolve se passou de um múltiplo de 5 (o multiplicador subiu).
    fn bump(&mut self, n: u32) -> bool {
        let before = self.combo / 5;
        self.combo += n;
        self.best_combo = self.best_combo.max(self.combo);
        self.combo / 5 > before
    }

    fn on_track(&self) -> bool {
        self.current().target.starts_with(&self.line.text())
    }

    pub fn press(&mut self, input: Input) -> Vec<Cue> {
        let mut cues = Vec::new();
        if self.screen != Screen::Playing || self.paused || self.banner > 0.0 {
            return cues;
        }
        match input {
            Input::Enter => self.submit(&mut cues),
            Input::Op(op) => {
                let change = self.line.apply(op);
                if let (Op::Insert(_), Some(_)) = (op, change.touched) {
                    let (prefix, _) = matched(self.line.chars(), self.current().target, false);
                    let ok = prefix > change.from;
                    if ok {
                        self.keys_ok += 1;
                    } else {
                        self.keys_bad += 1;
                        self.clean = false;
                    }
                    cues.push(Cue::Typed { change, ok });
                } else if change.did_something() {
                    cues.push(Cue::Edited { change });
                }
            }
            Input::Bind(bind) => self.use_bind(bind, &mut cues),
            Input::Skip if self.practicing() => self.skip(&mut cues),
            Input::Skip => {}
            Input::Vim(key) => self.vim_key(key, &mut cues),
        }
        cues
    }

    /// Modo vim: manda a tecla pro nvim, dá combo pro comando da receita e
    /// acerta sozinho quando o texto fica igual ao alvo no modo normal.
    fn vim_key(&mut self, key: VimKey, cues: &mut Vec<Cue>) {
        let Some(ed) = self.current().vim else { return };
        let practicing = self.practicing();
        let Some(vim) = self.vim.as_mut() else { return };
        // no treino, Tab no modo normal pula (no insert é Tab mesmo)
        if key == VimKey::Tab && practicing && vim.snap.mode == "n" && !vim.snap.blocking {
            self.skip(cues);
            return;
        }
        let before = vim.snap.lines.clone();
        let errors = vim.errors;
        let was_cmd = vim.snap.mode.starts_with('c');
        let Ok(out) = vim.send(&key.notation()) else {
            // o nvim travou ou caiu: o desafio recomeça num nvim novo
            self.vim_load(ed.start);
            cues.push(Cue::Shown { after_hit: false });
            return;
        };
        let snap = &vim.snap;
        let done = snap.mode == "n"
            && !snap.blocking
            && snap
                .lines
                .iter()
                .map(String::as_str)
                .eq(ed.target.split('\n'));
        let changed = (before != snap.lines).then(|| diff_lines(&before, &snap.lines));
        let errored = vim.errors != errors;
        if !was_cmd && vim.snap.mode.starts_with('c') {
            self.cmd_mark = self.vim_keys;
        }
        self.vim_keys += 1;

        let recipe = ed.commands();
        for cmd in out.commands {
            self.vim_cmds += 1;
            match self.cmd_uses.iter_mut().find(|(c, _)| *c == cmd) {
                Some((_, n)) => *n += 1,
                None => self.cmd_uses.push((cmd.clone(), 1)),
            }
            let credited = recipe.contains(&cmd) && !self.vim_credited.contains(&cmd);
            let mut milestone = false;
            if credited {
                self.vim_credited.push(cmd.clone());
                milestone = self.bump(1);
                self.score +=
                    (BIND_POINTS * self.multiplier() as f32 * self.speed_bonus()).round() as u64;
            }
            cues.push(Cue::VimCmd {
                cmd,
                credited,
                milestone,
            });
        }
        if let Some((removed, rows)) = changed {
            cues.push(Cue::VimChanged { removed, rows });
        }
        if errored {
            cues.push(Cue::VimError);
        }
        if out.quit {
            // `:q` no jogo é pausa, e as teclas dele não contam pro par
            self.vim_keys = self.cmd_mark;
            self.paused = true;
            return;
        }
        if out.skip {
            self.vim_keys = self.cmd_mark;
            if self.practicing() {
                self.skip(cues);
            }
            return;
        }
        if out.reset {
            self.vim_reset(cues);
            return;
        }
        if done {
            let (keys, par) = (self.vim_keys, ed.par());
            let clean = keys <= par;
            if clean {
                self.pars += 1;
            }
            let extra = if keys < par { BIRDIE_BONUS } else { 1.0 };
            self.score_hit(cues, clean, extra, Some((keys, par)));
        }
    }

    /// `:e!`: o texto volta como começou. No treino é uma tentativa nova
    /// (teclas e combo da receita zeram); valendo, o relógio e as teclas
    /// continuam contando, senão virava jeito de ganhar o par de novo.
    fn vim_reset(&mut self, cues: &mut Vec<Cue>) {
        let Some(ed) = self.current().vim else { return };
        self.vim_load(ed.start);
        self.resets += 1;
        if self.practicing() {
            self.vim_keys = 0;
            self.vim_credited.clear();
        }
        self.feedback = Feedback::Reset;
        cues.push(Cue::Shown { after_hit: false });
    }

    fn skip(&mut self, cues: &mut Vec<Cue>) {
        self.skips += 1;
        self.feedback = Feedback::Skipped {
            target: self.current().target,
        };
        cues.push(Cue::Skipped { at: self.index });
        self.advance(cues, false);
    }

    fn use_bind(&mut self, bind: Bind, cues: &mut Vec<Cue>) {
        self.bind_uses[bind.index()] += 1;
        let was_on_track = self.on_track();
        let change = self.line.apply(bind.op());
        let ch = *self.current();

        let credited = ch.edit.is_some()
            && change.did_something()
            && ch.binds().contains(&bind)
            && !self.credited.contains(&bind);
        let mut milestone = false;
        if credited {
            self.credited.push(bind);
            milestone = self.bump(1);
            self.score +=
                (BIND_POINTS * self.multiplier() as f32 * self.speed_bonus()).round() as u64;
        }
        cues.push(Cue::Bind {
            bind,
            change,
            credited,
            milestone,
        });

        let fixer = matches!(bind, Bind::CtrlW | Bind::AltBackspace | Bind::CtrlU);
        if fixer && ch.edit.is_none() && !self.fixed && !was_on_track && self.on_track() {
            self.fixed = true;
            let milestone = self.bump(1);
            self.score +=
                (FIX_POINTS * self.multiplier() as f32 * self.speed_bonus()).round() as u64;
            cues.push(Cue::Fixed { bind, milestone });
        }
    }

    fn submit(&mut self, cues: &mut Vec<Cue>) {
        let text = self.line.text();
        let text = text.trim();
        if text.is_empty() {
            return;
        }
        let ch = *self.current();
        if text != ch.target {
            self.miss(cues, false);
            return;
        }
        let clean = self.clean;
        self.score_hit(cues, clean, 1.0, None);
    }

    /// Acertou: pontos (com crítico, limpo e o bônus `extra`), combo e o próximo.
    fn score_hit(
        &mut self,
        cues: &mut Vec<Cue>,
        clean: bool,
        extra: f32,
        golf: Option<(u32, u32)>,
    ) {
        let ch = *self.current();
        self.hits += 1;
        let milestone = self.bump(1);
        // sem relógio não tem bônus de rapidez nem crítico
        let frac = if self.timed() { self.time_frac() } else { 0.0 };
        let crit = self.timed() && frac >= CRIT_FRAC;
        let mut points =
            ch.base_points() * (1.0 + frac) * self.multiplier() as f32 * self.speed_bonus() * extra;
        if crit {
            points *= CRIT_BONUS;
        }
        if clean {
            points *= CLEAN_BONUS;
        }
        let points = points.round() as u64;
        self.score += points;
        self.last_secs = self.elapsed;
        self.hit_secs += self.elapsed;
        self.feedback = Feedback::Hit {
            points,
            crit,
            clean,
            milestone: milestone.then_some(self.combo),
            golf,
        };
        cues.push(Cue::Hit {
            at: self.index,
            points,
            crit,
            clean,
            milestone,
        });
        self.advance(cues, true);
    }

    fn miss(&mut self, cues: &mut Vec<Cue>, timeout: bool) {
        let broke = self.combo;
        self.combo = 0;
        self.feedback = Feedback::Miss {
            target: self.current().target,
            timeout,
        };
        cues.push(Cue::Miss {
            at: self.index,
            broke,
            timeout,
        });
        if self.practicing() {
            // sem castigo: a linha volta como começou e tenta de novo
            self.misses += 1;
            let ch = *self.current();
            self.line.set(ch.start());
            self.credited.clear();
            self.clean = true;
            self.fixed = false;
            cues.push(Cue::Shown { after_hit: false });
            return;
        }
        self.lives = self.lives.saturating_sub(1);
        if self.lives == 0 {
            self.finish(Screen::GameOver, cues);
        } else {
            self.advance(cues, false);
        }
    }

    pub fn tick(&mut self, dt: f32) -> Vec<Cue> {
        let mut cues = Vec::new();
        if self.screen != Screen::Playing || self.paused {
            return cues;
        }
        if self.banner > 0.0 {
            self.banner -= dt;
            if self.banner <= 0.0 {
                self.banner = 0.0;
                cues.push(Cue::Shown { after_hit: false });
            }
            return cues;
        }
        self.active += dt;
        self.elapsed += dt;
        if !self.timed() {
            return cues;
        }
        self.time_left -= dt;
        if self.time_left <= 0.0 {
            self.time_left = 0.0;
            self.miss(&mut cues, true);
        }
        cues
    }
}

/// Por que o modo vim não abriu.
fn nvim_error(e: &std::io::Error) -> String {
    if e.kind() == std::io::ErrorKind::NotFound {
        "o modo vim precisa do neovim instalado (nvim no PATH)".into()
    } else {
        format!("não deu pra abrir o nvim: {e}")
    }
}

/// Pedaços de texto que saíram: (linha, coluna, texto).
pub type Removed = Vec<(usize, usize, String)>;

/// O que mudou entre dois textos, linha a linha: (linha, coluna, texto que
/// saiu) no de antes e a faixa de linhas mexidas no de depois. Compara o
/// começo e o fim; é aproximado, e pra animar basta.
pub fn diff_lines(before: &[String], after: &[String]) -> (Removed, (usize, usize)) {
    let top = before.iter().zip(after).take_while(|(a, b)| a == b).count();
    let room = before.len().min(after.len()) - top;
    let bottom = before
        .iter()
        .rev()
        .zip(after.iter().rev())
        .take(room)
        .take_while(|(a, b)| a == b)
        .count();
    let old = &before[top..before.len() - bottom];
    let new = &after[top..after.len() - bottom];
    let mut removed = Vec::new();
    for (i, o) in old.iter().enumerate() {
        let oc: Vec<char> = o.chars().collect();
        match new.get(i) {
            Some(n) => {
                let nc: Vec<char> = n.chars().collect();
                let p = oc.iter().zip(&nc).take_while(|(a, b)| a == b).count();
                let room = oc.len().min(nc.len()) - p;
                let s = oc
                    .iter()
                    .rev()
                    .zip(nc.iter().rev())
                    .take(room)
                    .take_while(|(a, b)| a == b)
                    .count();
                if oc.len() > p + s {
                    removed.push((top + i, p, oc[p..oc.len() - s].iter().collect()));
                }
            }
            None if !o.is_empty() => removed.push((top + i, 0, o.clone())),
            None => {}
        }
    }
    (removed, (top, after.len() - bottom))
}

/// Quantos desafios a partida tem (pra tela de título e de fim).
pub fn run_length() -> usize {
    levels::run_length()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        levels::{Edit, Step},
        vimlevels::{VIM_LEVELS, VimEdit},
    };

    fn game() -> Game {
        let mut g = Game::new(Rng::from_seed(1), 0);
        g.start();
        g
    }

    /// Partida com os desafios escolhidos, já sem banner.
    fn with(run: Vec<Challenge>) -> Game {
        let mut g = game();
        g.run = run;
        g.index = 0;
        let level = g.current().level;
        g.load(&mut Vec::new(), Some(level), false);
        g.banner = 0.0;
        g
    }

    fn typing(level: usize, target: &'static str) -> Challenge {
        Challenge {
            level,
            target,
            edit: None,
            vim: None,
        }
    }

    fn type_str(g: &mut Game, s: &str) -> Vec<Cue> {
        s.chars()
            .flat_map(|c| g.press(Input::Op(Op::Insert(c))))
            .collect()
    }

    static SUDO: Edit = Edit {
        start: "cat log.txt",
        target: "sudo cat log.txt",
        steps: &[Step::K(Bind::CtrlA), Step::T("sudo ")],
        tier: 0,
    };

    #[test]
    fn start_shows_banner_and_ignores_keys_meanwhile() {
        let mut g = game();
        assert!(g.banner > 0.0);
        assert!(g.press(Input::Op(Op::Insert('l'))).is_empty());
        assert!(g.line.is_empty());
        assert_eq!(
            g.tick(BANNER_SECS + 0.1),
            vec![Cue::Shown { after_hit: false }]
        );
    }

    #[test]
    fn typing_the_command_is_a_clean_crit_hit() {
        let mut g = with(vec![typing(0, "ls -la"), typing(0, "pwd")]);
        let cues = type_str(&mut g, "ls -la");
        assert!(
            cues.iter()
                .all(|c| matches!(c, Cue::Typed { ok: true, .. }))
        );
        let cues = g.press(Input::Enter);
        let Cue::Hit {
            points,
            crit,
            clean,
            ..
        } = cues[0]
        else {
            panic!("{cues:?}")
        };
        assert!(crit && clean);
        let ch = typing(0, "ls -la");
        let expected = (ch.base_points() * 2.0 * CRIT_BONUS * CLEAN_BONUS).round() as u64;
        assert_eq!(points, expected);
        assert_eq!((g.combo, g.index, g.hits), (1, 1, 1));
        assert_eq!(cues[1], Cue::Shown { after_hit: true });
    }

    #[test]
    fn typo_is_counted_and_ctrl_w_fix_is_combo() {
        let mut g = with(vec![typing(0, "cd ~/Downloads"), typing(0, "ls")]);
        type_str(&mut g, "cd ~/Dwn");
        assert!(!g.clean);
        assert!(g.keys_bad >= 1);
        let cues = g.press(Input::Bind(Bind::CtrlW));
        assert!(
            cues.iter().any(|c| matches!(c, Cue::Fixed { .. })),
            "{cues:?}"
        );
        assert_eq!(g.combo, 1);
        // o mesmo conserto de novo não vale outra vez
        type_str(&mut g, "x");
        let cues = g.press(Input::Bind(Bind::CtrlW));
        assert!(!cues.iter().any(|c| matches!(c, Cue::Fixed { .. })));
        type_str(&mut g, "~/Downloads");
        let cues = g.press(Input::Enter);
        assert!(matches!(cues[0], Cue::Hit { clean: false, .. }));
        assert_eq!(g.combo, 2);
    }

    #[test]
    fn edit_recipe_binds_are_combo_once_each() {
        let edit = Challenge {
            level: 2,
            target: SUDO.target,
            edit: Some(&SUDO),
            vim: None,
        };
        let mut g = with(vec![edit, typing(2, "ls")]);
        assert_eq!(g.line.text(), "cat log.txt");
        // golpe fora da receita funciona mas não vale combo
        let cues = g.press(Input::Bind(Bind::CtrlB));
        assert!(matches!(
            cues[0],
            Cue::Bind {
                credited: false,
                ..
            }
        ));
        let cues = g.press(Input::Bind(Bind::CtrlA));
        assert!(matches!(cues[0], Cue::Bind { credited: true, .. }));
        assert_eq!(g.combo, 1);
        // no lugar e repetido: não vale de novo
        let cues = g.press(Input::Bind(Bind::CtrlA));
        assert!(matches!(
            cues[0],
            Cue::Bind {
                credited: false,
                ..
            }
        ));
        type_str(&mut g, "sudo ");
        assert!(g.clean, "digitar no meio da linha certo não é erro");
        let cues = g.press(Input::Enter);
        assert!(matches!(cues[0], Cue::Hit { .. }), "{cues:?}");
        assert_eq!(g.combo, 2);
        assert_eq!(g.bind_uses[Bind::CtrlA.index()], 2);
    }

    #[test]
    fn wrong_enter_is_a_miss_and_moves_on() {
        let mut g = with(vec![typing(0, "ls"), typing(0, "pwd"), typing(0, "cd")]);
        type_str(&mut g, "ls");
        g.press(Input::Enter);
        type_str(&mut g, "pdw");
        let cues = g.press(Input::Enter);
        assert!(matches!(
            cues[0],
            Cue::Miss {
                at: 1,
                broke: 1,
                timeout: false
            }
        ));
        assert_eq!((g.combo, g.lives, g.index), (0, MAX_LIVES - 1, 2));
        assert!(g.line.is_empty());
        assert!(matches!(g.feedback, Feedback::Miss { target: "pwd", .. }));
    }

    #[test]
    fn empty_enter_does_nothing() {
        let mut g = with(vec![typing(0, "ls")]);
        assert!(g.press(Input::Enter).is_empty());
        assert_eq!(g.lives, MAX_LIVES);
    }

    #[test]
    fn timeout_is_a_miss() {
        let mut g = with(vec![typing(0, "ls"), typing(0, "pwd")]);
        type_str(&mut g, "l");
        let cues = g.tick(g.time_limit() + 0.1);
        assert!(matches!(
            cues[0],
            Cue::Miss {
                at: 0,
                broke: 0,
                timeout: true
            }
        ));
        assert_eq!(g.index, 1);
    }

    #[test]
    fn three_misses_is_game_over_and_sets_record() {
        let mut g = with(vec![typing(0, "ls"); 5]);
        type_str(&mut g, "ls");
        g.press(Input::Enter);
        for _ in 0..3 {
            type_str(&mut g, "x");
            g.press(Input::Enter);
        }
        assert_eq!(g.screen, Screen::GameOver);
        assert!(g.new_record && g.record == g.score && g.score > 0);
    }

    #[test]
    fn clearing_the_run_wins_and_level_up_gives_a_life() {
        let mut g = game();
        g.tick(BANNER_SECS + 0.1);
        let mut lost = false;
        let mut got_life = false;
        while g.screen == Screen::Playing {
            g.banner = 0.0;
            let target = g.current().target;
            if !lost {
                // erra o primeiro pra ter vida pra ganhar de volta
                type_str(&mut g, "x");
                g.press(Input::Enter);
                lost = true;
                continue;
            }
            g.line.clear();
            type_str(&mut g, target);
            let cues = g.press(Input::Enter);
            got_life |= cues.contains(&Cue::LevelUp { life: true });
        }
        assert_eq!(g.screen, Screen::Won);
        assert!(got_life);
        assert_eq!(g.lives, MAX_LIVES);
        assert_eq!(g.hits as usize, run_length() - 1);
    }

    #[test]
    fn pause_freezes_time_and_keys() {
        let mut g = with(vec![typing(0, "ls")]);
        let t = g.time_left;
        g.toggle_pause();
        g.tick(5.0);
        assert!(g.press(Input::Op(Op::Insert('l'))).is_empty());
        assert_eq!(g.time_left, t);
        g.toggle_pause();
        g.tick(0.5);
        assert!(g.time_left < t);
    }

    #[test]
    fn speed_changes_time_and_points() {
        let mut g = with(vec![typing(0, "ls"), typing(0, "pwd")]);
        let normal = g.time_limit();
        assert_eq!(g.speed_name(), "normal");
        assert!(g.change_speed(1));
        assert!(g.time_limit() < normal);
        // no meio do comando, o tempo que sobra acompanha
        assert!((g.time_left - g.time_limit()).abs() < 1e-4);
        assert!(g.change_speed(10));
        assert_eq!(g.speed_name(), "insano");
        assert!(!g.change_speed(1), "não passa do último");
        type_str(&mut g, "ls");
        let fast = match g.press(Input::Enter)[0] {
            Cue::Hit { points, .. } => points,
            ref c => panic!("{c:?}"),
        };
        g.change_speed(-10);
        g.change_speed(1);
        assert_eq!(g.speed_name(), "tartaruga");
        assert!(g.time_limit() > normal * 1.9);
        g.time_left = g.time_limit();
        g.combo = 0;
        type_str(&mut g, "pwd");
        let slow = match g.press(Input::Enter)[0] {
            Cue::Hit { points, .. } => points,
            ref c => panic!("{c:?}"),
        };
        assert!(fast > slow * 2, "rápido vale mais: {fast} vs {slow}");
        // a velocidade escolhida passa pra próxima partida
        g.start();
        assert_eq!(g.speed_name(), "tartaruga");
    }

    #[test]
    fn no_time_never_times_out() {
        let mut g = with(vec![typing(0, "ls"), typing(0, "pwd"), typing(0, "cd")]);
        g.change_speed(-10);
        assert_eq!(g.speed_name(), "sem tempo");
        assert!(!g.timed());
        assert!(g.tick(10_000.0).is_empty(), "o relógio não corre");
        assert_eq!(g.lives, MAX_LIVES);
        type_str(&mut g, "ls");
        let cues = g.press(Input::Enter);
        assert!(matches!(cues[0], Cue::Hit { crit: false, .. }), "{cues:?}");
        // Enter errado ainda custa vida
        type_str(&mut g, "x");
        g.press(Input::Enter);
        assert_eq!(g.lives, MAX_LIVES - 1);
        // voltando pro relógio, o comando começa com o tempo cheio
        g.tick(500.0);
        g.change_speed(1);
        assert!(g.timed());
        assert!((g.time_left - g.time_limit()).abs() < 1e-4);
    }

    fn practice(binds: &[Bind]) -> Game {
        let mut g = Game::new(Rng::from_seed(2), 0);
        g.practice = binds.to_vec();
        g.start_practice();
        g.banner = 0.0;
        g
    }

    /// Resolve o desafio atual pela receita e dá Enter.
    fn solve(g: &mut Game) -> Vec<Cue> {
        let steps = g.current().edit.expect("edição").steps;
        for step in steps {
            match step {
                Step::K(b) => {
                    g.press(Input::Bind(*b));
                }
                Step::T(s) => {
                    type_str(g, s);
                }
            }
        }
        g.press(Input::Enter)
    }

    #[test]
    fn practice_only_brings_the_chosen_binds_and_never_ends() {
        let mut g = practice(&[Bind::CtrlT]);
        assert_eq!(g.screen, Screen::Playing);
        assert!(g.practicing() && !g.timed());
        for _ in 0..60 {
            assert!(g.current().edit.unwrap().uses(Bind::CtrlT));
            let cues = solve(&mut g);
            assert!(matches!(cues[0], Cue::Hit { crit: false, .. }), "{cues:?}");
        }
        assert_eq!(g.screen, Screen::Playing, "treino não acaba sozinho");
        assert_eq!(g.hits, 60);
        assert!(g.run.len() > g.index + 2, "sempre tem o que vem a seguir");
    }

    #[test]
    fn practice_miss_costs_nothing_and_retries() {
        let mut g = practice(&[Bind::AltD]);
        let start = g.current().start();
        let index = g.index;
        g.press(Input::Bind(Bind::AltD));
        type_str(&mut g, "zz");
        g.combo = 4;
        let cues = g.press(Input::Enter);
        assert!(
            matches!(cues[0], Cue::Miss { at, .. } if at == index),
            "{cues:?}"
        );
        assert_eq!(cues[1], Cue::Shown { after_hit: false });
        assert_eq!((g.index, g.lives, g.misses), (index, MAX_LIVES, 1));
        assert_eq!(g.line.text(), start.replace(crate::editor::CURSOR_MARK, ""));
        assert!(g.credited.is_empty(), "os golpes valem de novo");
        // o relógio não corre: esperar não custa nada
        assert!(g.tick(10_000.0).is_empty());
        assert_eq!(g.index, index);
        // e dá pra acertar na segunda
        let cues = solve(&mut g);
        assert!(matches!(cues[0], Cue::Hit { .. }), "{cues:?}");
        assert!(g.last_secs >= 10_000.0, "o tempo conta as tentativas");
    }

    #[test]
    fn tab_skips_only_in_practice() {
        let mut g = practice(&[Bind::CtrlK]);
        let cues = g.press(Input::Skip);
        assert_eq!(cues[0], Cue::Skipped { at: 0 });
        assert_eq!((g.index, g.skips), (1, 1));
        assert!(matches!(g.feedback, Feedback::Skipped { .. }));
        assert_eq!(g.finish_practice(), vec![Cue::Summary]);
        assert_eq!(g.screen, Screen::Summary);
        assert_eq!(g.record, 0, "treino não mexe no recorde");
        // a escolha fica pra próxima
        g.start();
        assert_eq!(g.practice, vec![Bind::CtrlK]);
        assert!(!g.practicing());
        g.banner = 0.0;
        assert!(g.press(Input::Skip).is_empty(), "valendo, Tab não pula");
    }

    #[test]
    fn practice_without_edits_stays_in_setup() {
        let g = practice(&[]);
        assert_eq!(g.screen, Screen::PracticeSetup);
    }

    #[test]
    fn multiplier_grows_every_five() {
        let mut g = game();
        g.combo = 4;
        assert_eq!(g.multiplier(), 1);
        assert!(g.bump(1));
        assert_eq!(g.multiplier(), 2);
        g.combo = 12;
        assert_eq!(g.multiplier(), 3);
    }

    #[test]
    fn matched_finds_prefix_and_suffix() {
        let line: Vec<char> = "cat log.txt".chars().collect();
        assert_eq!(matched(&line, "sudo cat log.txt", true), (0, 11));
        assert_eq!(matched(&line, "cat log.md", true), (8, 0));
        let line: Vec<char> = "ls -lla".chars().collect();
        assert_eq!(matched(&line, "ls -la", true), (5, 1));
        let line: Vec<char> = "cd .".chars().collect();
        assert_eq!(matched(&line, "cd ..", false), (4, 0));
    }

    fn vim_keys(keys: &[String]) -> Vec<VimKey> {
        keys.iter()
            .map(|k| match k.as_str() {
                "<Esc>" => VimKey::Esc,
                "<CR>" => VimKey::Enter,
                "<lt>" => VimKey::Char('<'),
                k if k.starts_with("<C-") => VimKey::Ctrl(k.chars().nth(3).unwrap()),
                k => VimKey::Char(k.chars().next().unwrap()),
            })
            .collect()
    }

    /// Partida vim com os desafios escolhidos. `None` sem nvim instalado.
    fn vim_with(edits: &[&'static VimEdit]) -> Option<Game> {
        let mut g = Game::new(Rng::from_seed(1), 0);
        if let Err(e) = g.start_vim() {
            eprintln!("sem nvim, pulando: {e}");
            return None;
        }
        g.run = edits
            .iter()
            .map(|&e| Challenge {
                level: 0,
                target: e.target,
                edit: None,
                vim: Some(e),
            })
            .collect();
        g.index = 0;
        g.load(&mut Vec::new(), Some(0), false);
        g.banner = 0.0;
        Some(g)
    }

    fn press_all(g: &mut Game, keys: &[VimKey]) -> Vec<Cue> {
        keys.iter().flat_map(|&k| g.press(Input::Vim(k))).collect()
    }

    #[test]
    fn vim_recipe_is_a_hit_on_par_with_combo() {
        let ci = &VIM_LEVELS[5].edits[0];
        let next = &VIM_LEVELS[0].edits[1];
        let Some(mut g) = vim_with(&[ci, next]) else {
            return;
        };
        assert_eq!(g.vim.as_ref().unwrap().snap.lines, ["print(\"ola mundo\")"]);
        let cues = press_all(&mut g, &vim_keys(&ci.keys()));
        assert!(
            cues.iter()
                .any(|c| matches!(c, Cue::VimCmd { credited: true, cmd, .. } if cmd == "ci\"")),
            "{cues:?}"
        );
        assert!(cues.iter().any(|c| matches!(c, Cue::VimChanged { .. })));
        assert!(
            cues.iter()
                .any(|c| matches!(c, Cue::Hit { clean: true, .. }))
        );
        assert!(matches!(g.feedback, Feedback::Hit { golf: Some((k, p)), .. } if k == p));
        assert_eq!((g.combo, g.index, g.pars, g.hits), (2, 1, 1, 1));
        assert_eq!(g.vim.as_ref().unwrap().snap.lines, ["let mut x = 10;"]);
        assert_eq!(g.vim_keys, 0, "o próximo começa do zero");
    }

    #[test]
    fn vim_extra_keys_lose_par_and_timeout_costs_a_life() {
        let r9 = &VIM_LEVELS[0].edits[1];
        let Some(mut g) = vim_with(&[r9, r9, r9]) else {
            return;
        };
        let keys = vim_keys(&["l".into(), "h".into(), "r".into(), "9".into()]);
        let cues = press_all(&mut g, &keys);
        assert!(
            cues.iter()
                .any(|c| matches!(c, Cue::Hit { clean: false, .. }))
        );
        assert!(matches!(
            g.feedback,
            Feedback::Hit {
                golf: Some((4, 2)),
                ..
            }
        ));
        assert_eq!(g.pars, 0);
        let cues = g.tick(g.time_limit() + 0.1);
        assert!(
            cues.iter()
                .any(|c| matches!(c, Cue::Miss { timeout: true, .. }))
        );
        assert_eq!((g.lives, g.index), (MAX_LIVES - 1, 2));
    }

    #[test]
    fn vim_colon_q_pauses_and_esc_goes_to_nvim() {
        let r9 = &VIM_LEVELS[0].edits[1];
        let Some(mut g) = vim_with(&[r9, r9]) else {
            return;
        };
        press_all(&mut g, &vim_keys(&["a".into(), "<Esc>".into()]));
        assert!(!g.paused, "Esc é do vim");
        press_all(&mut g, &vim_keys(&[":".into(), "q".into(), "<CR>".into()]));
        assert!(g.paused);
        assert_eq!(g.vim_keys, 2, "o :q não conta tecla");
        assert!(
            g.press(Input::Vim(VimKey::Char('x'))).is_empty(),
            "pausado não digita"
        );
        g.toggle_pause();
        press_all(&mut g, &vim_keys(&["r".into(), "9".into()]));
        assert_eq!(g.index, 1);
    }

    fn vim_str(keys: &str) -> Vec<VimKey> {
        vim_keys(&crate::vim::split_keys(keys))
    }

    #[test]
    fn vim_e_bang_in_the_run_keeps_counting() {
        let r9 = &VIM_LEVELS[0].edits[1];
        let Some(mut g) = vim_with(&[r9, r9]) else {
            return;
        };
        press_all(&mut g, &vim_str("r8:e!<CR>"));
        assert_eq!(g.vim.as_ref().unwrap().snap.lines, ["let mut x = 10;"]);
        assert_eq!(g.feedback, Feedback::Reset);
        assert_eq!(
            (g.vim_keys, g.resets),
            (6, 1),
            "valendo, as teclas continuam"
        );
        press_all(&mut g, &vim_str(":pula<CR>"));
        assert_eq!((g.index, g.vim_keys), (0, 6), "valendo, :pula não pula");
        press_all(&mut g, &vim_str("r9"));
        assert!(matches!(
            g.feedback,
            Feedback::Hit {
                golf: Some((8, 2)),
                ..
            }
        ));
    }

    /// Treino vim com os níveis e linguagens escolhidos. `None` sem nvim.
    fn vim_practice(levels: &[usize], langs: &[Lang]) -> Option<Game> {
        let mut g = Game::new(Rng::from_seed(2), 0);
        g.vim_levels = levels.to_vec();
        g.vim_langs = langs.to_vec();
        if let Err(e) = g.start_vim_practice() {
            eprintln!("sem nvim, pulando: {e}");
            return None;
        }
        g.banner = 0.0;
        Some(g)
    }

    #[test]
    fn vim_practice_without_anything_stays_in_setup() {
        let mut g = Game::new(Rng::from_seed(2), 0);
        g.vim_langs.clear();
        assert_eq!(g.start_vim_practice(), Ok(vec![]));
        assert_eq!(g.screen, Screen::VimPracticeSetup);
        assert!(g.vim.is_none(), "nem sobe o nvim");
    }

    #[test]
    fn vim_practice_brings_only_the_choice_and_never_ends() {
        let Some(mut g) = vim_practice(&[0, 3], &[Lang::Py]) else {
            return;
        };
        assert!(g.practicing() && g.vim_mode() && !g.timed());
        for _ in 0..30 {
            let ch = *g.current();
            let ed = ch.vim.unwrap();
            assert!([0, 3].contains(&ch.level) && ed.lang == Lang::Py);
            press_all(&mut g, &vim_keys(&ed.keys()));
            assert_eq!(g.banner, 0.0, "o treino mistura os níveis sem banner");
        }
        assert_eq!((g.hits, g.pars, g.screen), (30, 30, Screen::Playing));
        assert!(g.tick(10_000.0).is_empty(), "sem relógio");
        assert_eq!(g.lives, MAX_LIVES);
        assert!(g.cmd_uses.iter().map(|(_, n)| n).sum::<u32>() >= 30);
    }

    #[test]
    fn vim_practice_tab_and_pula_skip_and_e_bang_starts_over() {
        let Some(mut g) = vim_practice(&[2], &LANGS) else {
            return;
        };
        let cues = g.press(Input::Vim(VimKey::Tab));
        assert!(cues.iter().any(|c| matches!(c, Cue::Skipped { .. })));
        assert_eq!((g.index, g.skips), (1, 1), "Tab no normal pula");
        press_all(&mut g, &vim_str("i"));
        g.press(Input::Vim(VimKey::Tab));
        assert_eq!(g.skips, 1, "no insert, Tab é Tab");
        press_all(&mut g, &vim_str("<Esc>"));
        let start = crate::vim::parse_marked(g.current().vim.unwrap().start).0;
        assert_ne!(g.vim.as_ref().unwrap().snap.lines, start);
        press_all(&mut g, &vim_str(":e!<CR>"));
        assert_eq!(g.vim.as_ref().unwrap().snap.lines, start);
        assert_eq!((g.index, g.vim_keys, g.resets), (1, 0, 1), "tentativa nova");
        press_all(&mut g, &vim_str(":pula<CR>"));
        assert_eq!((g.index, g.skips), (2, 2));
        assert_eq!(g.vim.as_ref().unwrap().snap.mode, "n");
        g.score = 5_000;
        assert_eq!(g.finish_practice(), vec![Cue::Summary]);
        assert_eq!(g.vim_record, 0, "treino não mexe no recorde");
    }

    #[test]
    fn vim_record_is_separate() {
        let r9 = &VIM_LEVELS[0].edits[1];
        let Some(mut g) = vim_with(&[r9]) else { return };
        g.record = 999_999;
        press_all(&mut g, &vim_keys(&["r".into(), "9".into()]));
        assert_eq!(g.screen, Screen::Won);
        assert!(g.new_record && g.vim_record == g.score && g.record == 999_999);
    }

    #[test]
    fn diff_finds_what_left() {
        let s = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        let (rm, rows) = diff_lines(&s(&["let mut x = 1;"]), &s(&["let x = 1;"]));
        assert_eq!(rm, [(0, 4, "mut ".to_string())]);
        assert_eq!(rows, (0, 1));
        let (rm, rows) = diff_lines(&s(&["a", "b", "c", "d"]), &s(&["a", "d"]));
        assert_eq!(rm, [(1, 0, "b".to_string()), (2, 0, "c".to_string())]);
        assert_eq!(rows, (1, 1));
        let (rm, _) = diff_lines(&s(&["a"]), &s(&["a", "b"]));
        assert!(rm.is_empty());
    }
}
