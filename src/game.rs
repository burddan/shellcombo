//! Regras: digitar e editar comandos, combo, golpes, pontos, vidas, tempo.
//! Não desenha nada; devolve "deixas" (`Cue`) que o app transforma em efeito.

use crate::{
    editor::{Bind, Change, Editor, Op},
    juice::Rng,
    levels::{self, Challenge},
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
    Playing,
    GameOver,
    Won,
}

/// Uma tecla que chega na partida.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Input {
    /// Tecla comum: letra, setas, Backspace, Delete, Home, End.
    Op(Op),
    /// Atalho do readline: vale combo quando é golpe da receita.
    Bind(Bind),
    Enter,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Feedback {
    None,
    Hit {
        points: u64,
        crit: bool,
        clean: bool,
        milestone: Option<u32>,
    },
    Miss {
        target: &'static str,
        timeout: bool,
    },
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
    GameOver,
    Won,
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
            rng,
        }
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

    /// O relógio corre? Na velocidade "sem tempo", não.
    pub fn timed(&self) -> bool {
        SPEEDS[self.speed].time.is_some()
    }

    pub fn time_frac(&self) -> f32 {
        (self.time_left / self.time_limit()).clamp(0.0, 1.0)
    }

    pub fn speed_name(&self) -> &'static str {
        SPEEDS[self.speed].name
    }

    fn speed_bonus(&self) -> f32 {
        SPEEDS[self.speed].points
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

    pub fn start(&mut self) -> Vec<Cue> {
        let rng = Rng::from_seed(self.rng.next_u64());
        *self = Self {
            screen: Screen::Playing,
            speed: self.speed,
            ..Self::new(rng, self.record)
        };
        let mut cues = vec![Cue::Started];
        self.load(&mut cues, None, false);
        cues
    }

    pub fn toggle_pause(&mut self) {
        if self.screen == Screen::Playing {
            self.paused = !self.paused;
        }
    }

    fn load(&mut self, cues: &mut Vec<Cue>, prev_level: Option<usize>, after_hit: bool) {
        let ch = *self.current();
        self.line.set(ch.start());
        self.credited.clear();
        self.clean = true;
        self.fixed = false;
        self.time_left = self.time_limit();
        if prev_level != Some(ch.level) {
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
        if self.score > self.record {
            self.record = self.score;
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
        }
        cues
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
        self.hits += 1;
        let milestone = self.bump(1);
        // sem relógio não tem bônus de rapidez nem crítico
        let frac = if self.timed() { self.time_frac() } else { 0.0 };
        let crit = self.timed() && frac >= CRIT_FRAC;
        let clean = self.clean;
        let mut points =
            ch.base_points() * (1.0 + frac) * self.multiplier() as f32 * self.speed_bonus();
        if crit {
            points *= CRIT_BONUS;
        }
        if clean {
            points *= CLEAN_BONUS;
        }
        let points = points.round() as u64;
        self.score += points;
        self.feedback = Feedback::Hit {
            points,
            crit,
            clean,
            milestone: milestone.then_some(self.combo),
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
        self.lives = self.lives.saturating_sub(1);
        self.feedback = Feedback::Miss {
            target: self.current().target,
            timeout,
        };
        cues.push(Cue::Miss {
            at: self.index,
            broke,
            timeout,
        });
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

/// Quantos desafios a partida tem (pra tela de título e de fim).
pub fn run_length() -> usize {
    levels::run_length()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::levels::{Edit, Step};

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
}
