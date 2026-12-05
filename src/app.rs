//! Junta regra, efeitos e partículas. Cada `Cue` do jogo vira animação aqui.

use std::time::Duration as StdDuration;

use ratatui::{
    Frame,
    crossterm::event::{KeyCode, KeyEvent, KeyModifiers},
    layout::Rect,
    style::{Modifier, Style},
    widgets::Block,
};
use tachyonfx::{Duration, EffectManager, Interpolation, Motion, fx};

use crate::{
    editor::{Bind, Change, Op},
    game::{Cue, Game, Input, SPEEDS, Screen},
    juice::{
        self, BG, Burst, CYAN, DIM, Floaters, GREEN, MAGENTA, ORANGE, Particle, Particles, RED,
        Rgb, Rng, Shake, TEXT, TRACK, WHITE, YELLOW,
    },
    levels::Challenge,
    record, ui,
    vim::{self, VimKey},
    vimlevels::{LANGS, Lang, VIM_LEVELS},
    vimui,
};

/// Quanto tempo o comando que acabou de sair fica na tela se desfazendo.
const OUTGOING_SECS: f32 = 0.28;
/// Congelada do acerto crítico (hit-stop).
const HIT_STOP_SECS: f32 = 0.09;

/// O comando que acabou de sair (acertado, errado ou pulado), ainda na tela.
pub struct Outgoing {
    pub ch: Challenge,
    pub left: f32,
    pub color: Rgb,
}

/// Linhas da grade de golpes na escolha do treino (2 colunas).
pub const PICK_ROWS: usize = 9;

/// Opções do título: jogar, treino, vim, treino vim.
const MENU: usize = 4;

/// Treino que vem marcado da primeira vez: os golpes menos óbvios (os de
/// andar e apagar grande, Ctrl+A/E/U/W e Alt+B/F, todo mundo já usa).
const DEFAULT_PRACTICE: [Bind; 12] = [
    Bind::CtrlB,
    Bind::CtrlF,
    Bind::CtrlK,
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

pub struct App {
    pub game: Game,
    pub effects: EffectManager<&'static str>,
    pub particles: Particles,
    pub floaters: Floaters,
    pub shake: Shake,
    pub rng: Rng,
    pub freeze: f32,
    pub time: f32,
    pub size: Rect,
    pub shown_score: f64,
    pub outgoing: Option<Outgoing>,
    /// Quando cada golpe foi usado pela última vez (pra acender no painel).
    pub bind_flash: [f32; Bind::ALL.len()],
    /// Primeira letra visível da linha no último quadro.
    pub view: usize,
    /// Quando a velocidade mudou (pra piscar o nome).
    pub speed_flash: f32,
    /// Opção marcada no título (0 jogar, 1 treino, 2 vim, 3 treino vim).
    pub menu: usize,
    /// Golpe sob o cursor na escolha do treino (índice em `Bind::ALL`).
    pub pick: usize,
    /// Quando tentou treinar sem golpe nenhum (pra piscar o aviso).
    pub empty_flash: f32,
    /// Por que o modo vim não abriu (sem nvim), pra mostrar no título.
    pub vim_error: Option<String>,
    /// Quando veio o último erro (do título ou do nvim na partida).
    pub vim_err_at: f32,
    /// Último comando vim que terminou, e quando (aparece na barra de status).
    pub last_cmd: Option<(String, f32)>,
    /// Cursor na escolha do treino vim: os níveis vêm primeiro (0..10), as
    /// linguagens depois (10..15).
    pub vim_pick: usize,
    /// O que acabou de ser marcado na escolha do treino vim, e quando.
    pub vim_flash: (usize, f32),
    pub quit: bool,
    spawn_timer: f32,
}

impl Default for App {
    fn default() -> Self {
        Self::new()
    }
}

/// Tecla → tecla do vim. Tudo vai pro nvim, inclusive Esc e Ctrl+C.
fn vim_key_for(key: KeyEvent) -> Option<VimKey> {
    let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
    let alt = key.modifiers.contains(KeyModifiers::ALT);
    Some(match key.code {
        KeyCode::Enter => VimKey::Enter,
        KeyCode::Esc => VimKey::Esc,
        KeyCode::Backspace => VimKey::Backspace,
        KeyCode::Tab => VimKey::Tab,
        KeyCode::Delete => VimKey::Delete,
        KeyCode::Left => VimKey::Left,
        KeyCode::Right => VimKey::Right,
        KeyCode::Up => VimKey::Up,
        KeyCode::Down => VimKey::Down,
        KeyCode::Home => VimKey::Home,
        KeyCode::End => VimKey::End,
        // Ctrl+Alt é o AltGr de teclado ABNT no Windows: vira letra.
        KeyCode::Char(c) if ctrl && alt => VimKey::Char(c),
        KeyCode::Char(c) if ctrl => VimKey::Ctrl(c),
        KeyCode::Char(c) if alt => VimKey::Alt(c),
        KeyCode::Char(c) => VimKey::Char(c),
        _ => return None,
    })
}

/// Tecla → o que ela faz na partida.
fn input_for(key: KeyEvent) -> Option<Input> {
    let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
    let alt = key.modifiers.contains(KeyModifiers::ALT);
    Some(match key.code {
        KeyCode::Enter => Input::Enter,
        KeyCode::Tab => Input::Skip,
        KeyCode::Backspace if alt => Input::Bind(Bind::AltBackspace),
        KeyCode::Backspace if ctrl => Input::Bind(Bind::CtrlH),
        KeyCode::Backspace => Input::Op(Op::Backspace),
        KeyCode::Delete => Input::Op(Op::Delete),
        KeyCode::Left if ctrl || alt => Input::Op(Op::WordLeft),
        KeyCode::Right if ctrl || alt => Input::Op(Op::WordRight),
        KeyCode::Left => Input::Op(Op::Left),
        KeyCode::Right => Input::Op(Op::Right),
        KeyCode::Home => Input::Op(Op::Home),
        KeyCode::End => Input::Op(Op::End),
        // Ctrl+Alt é o AltGr de teclado ABNT no Windows: vira letra.
        KeyCode::Char(c) if ctrl && alt => Input::Op(Op::Insert(c)),
        KeyCode::Char(c) if ctrl => Input::Bind(Bind::ctrl(c.to_ascii_lowercase())?),
        KeyCode::Char(c) if alt => Input::Bind(Bind::alt(c.to_ascii_lowercase())?),
        KeyCode::Char(c) => Input::Op(Op::Insert(c)),
        _ => return None,
    })
}

impl App {
    pub fn new() -> Self {
        let mut effects = EffectManager::default();
        effects.add_unique_effect(
            "screen",
            fx::sweep_in(
                Motion::UpToDown,
                12,
                4,
                BG.color(),
                (900, Interpolation::QuadOut),
            ),
        );
        Self {
            game: {
                let mut g = Game::new(Rng::seeded(), record::load());
                let saved = record::load_speed();
                if let Some(i) = SPEEDS.iter().position(|s| Some(s.name) == saved.as_deref()) {
                    g.speed = i;
                }
                g.vim_record = record::load_vim();
                g.practice = match record::load_practice() {
                    Some(labels) => Bind::ALL
                        .into_iter()
                        .filter(|b| labels.iter().any(|l| l == b.label()))
                        .collect(),
                    None => DEFAULT_PRACTICE.to_vec(),
                };
                // sem escolha salva, o treino vim vem com tudo marcado
                if let Some((levels, langs)) = record::load_vim_practice() {
                    g.vim_levels = levels
                        .into_iter()
                        .filter(|&l| l < VIM_LEVELS.len())
                        .collect();
                    g.vim_langs = langs.iter().filter_map(|s| Lang::from_short(s)).collect();
                }
                g
            },
            effects,
            particles: Particles::default(),
            floaters: Floaters::default(),
            shake: Shake::default(),
            rng: Rng::seeded(),
            freeze: 0.0,
            time: 0.0,
            size: Rect::new(0, 0, 80, 24),
            shown_score: 0.0,
            outgoing: None,
            bind_flash: [-10.0; Bind::ALL.len()],
            view: 0,
            speed_flash: -10.0,
            menu: 0,
            pick: Bind::CtrlB.index(),
            empty_flash: -10.0,
            vim_error: None,
            vim_err_at: -10.0,
            last_cmd: None,
            vim_pick: 0,
            vim_flash: (0, -10.0),
            quit: false,
            spawn_timer: 0.0,
        }
    }

    /// Avança um quadro. Devolve o tempo que os efeitos devem andar (zero no hit-stop).
    pub fn update(&mut self, elapsed: StdDuration) -> Duration {
        let real = elapsed.as_secs_f32().min(0.1);
        let dt = if self.freeze > 0.0 {
            self.freeze -= real;
            0.0
        } else {
            real
        };
        self.time += real;

        let cues = self.game.tick(dt);
        self.handle(cues);
        self.particles.update(dt);
        self.floaters.update(dt);
        self.shake.update(real);

        if let Some(out) = self.outgoing.as_mut() {
            out.left -= dt;
            if out.left <= 0.0 {
                self.outgoing = None;
            }
        }

        // o placar conta subindo em vez de pular
        let target = self.game.score as f64;
        self.shown_score += (target - self.shown_score) * (1.0 - (-(dt as f64) * 9.0).exp());
        if (target - self.shown_score).abs() < 1.0 {
            self.shown_score = target;
        }

        self.ambient(dt);
        Duration::from(StdDuration::from_secs_f32(dt))
    }

    pub fn draw(&mut self, frame: &mut Frame, dt: Duration) {
        let area = frame.area();
        self.size = area;
        frame.render_widget(
            Block::new().style(Style::new().bg(BG.color()).fg(TEXT.color())),
            area,
        );
        if area.width < ui::MIN_W || area.height < ui::MIN_H {
            ui::too_small(frame, area);
            return;
        }
        let (dx, dy) = self.shake.offset(&mut self.rng);
        // o que está escrito na linha nunca fica coberto por partícula
        let mut protect = Vec::new();
        match self.game.screen {
            Screen::Title => ui::title(frame, area, self),
            Screen::PracticeSetup => ui::practice_setup(frame, area, self),
            Screen::VimPracticeSetup => vimui::practice_setup(frame, area, self),
            Screen::Summary if self.game.vim_mode() => vimui::summary(frame, area, self),
            Screen::Summary => ui::summary(frame, area, self),
            Screen::Playing if self.game.vim_mode() => {
                let l = vimui::layout(area, dx, dy);
                vimui::playing(frame, &l, self);
                protect = vec![ui::panel_inner(l.input), ui::panel_inner(l.target)];
            }
            Screen::Playing => {
                let l = ui::layout(area, dx, dy);
                let line = &self.game.line;
                self.view = ui::view_start(line.len(), line.cursor(), ui::input_room(&l));
                ui::playing(frame, &l, self);
                // a linha do shell e a do alvo ficam sempre limpas: é onde o olho está
                let target = ui::panel_inner(l.target);
                protect = vec![
                    ui::panel_inner(l.input),
                    Rect {
                        y: l.target.y,
                        height: target.height.min(2) + 1,
                        ..l.target
                    },
                ];
            }
            Screen::GameOver => ui::end_screen(frame, area, self, false),
            Screen::Won => ui::end_screen(frame, area, self, true),
        }
        self.effects.process_effects(dt, frame.buffer_mut(), area);
        self.particles.render(frame.buffer_mut(), area, &protect);
        self.floaters.render(frame.buffer_mut(), area);
        if self.freeze > 0.0 {
            frame
                .buffer_mut()
                .set_style(area, Style::new().add_modifier(Modifier::REVERSED));
        }
    }

    pub fn key(&mut self, key: KeyEvent) {
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        // no vim o Ctrl+C é do nvim (sai do insert): o jogo fecha pela pausa
        let vim_live =
            self.game.screen == Screen::Playing && self.game.vim_mode() && !self.game.paused;
        if ctrl && key.code == KeyCode::Char('c') && !vim_live {
            self.quit = true;
            return;
        }
        match self.game.screen {
            Screen::Title => match key.code {
                KeyCode::Enter if self.menu == 0 => self.start(),
                KeyCode::Enter if self.menu == 2 => self.start_vim(),
                KeyCode::Enter if self.menu == 3 => self.open_vim_setup(),
                KeyCode::Enter | KeyCode::Char('t') => self.open_setup(),
                KeyCode::Char('v') => self.start_vim(),
                KeyCode::Char('V') => self.open_vim_setup(),
                KeyCode::Up | KeyCode::BackTab | KeyCode::Char('k') => {
                    self.menu = (self.menu + MENU - 1) % MENU
                }
                KeyCode::Down | KeyCode::Tab | KeyCode::Char('j') => {
                    self.menu = (self.menu + 1) % MENU
                }
                KeyCode::Esc | KeyCode::Char('q') => self.quit = true,
                KeyCode::Left | KeyCode::Char('h' | '-') => self.change_speed(-1),
                KeyCode::Right | KeyCode::Char('l' | '+' | '=') => self.change_speed(1),
                _ => {}
            },
            Screen::PracticeSetup => self.setup_key(key),
            Screen::VimPracticeSetup => self.vim_setup_key(key),
            Screen::GameOver | Screen::Won => match key.code {
                KeyCode::Enter if self.game.vim_mode() => self.start_vim(),
                KeyCode::Enter => self.start(),
                KeyCode::Esc => self.back_to_title(),
                _ => {}
            },
            Screen::Summary => {
                let vim = self.game.vim_mode();
                match key.code {
                    KeyCode::Enter if vim => self.start_vim_practice(),
                    KeyCode::Enter => self.start_practice(),
                    KeyCode::Tab | KeyCode::Char('e') if vim => self.open_vim_setup(),
                    KeyCode::Tab | KeyCode::Char('e') => self.open_setup(),
                    KeyCode::Esc => self.back_to_title(),
                    _ => {}
                }
            }
            Screen::Playing if self.game.paused && self.game.practicing() => match key.code {
                KeyCode::Esc | KeyCode::Enter => self.game.toggle_pause(),
                KeyCode::Char('q') => {
                    let cues = self.game.finish_practice();
                    self.handle(cues);
                }
                _ => {}
            },
            Screen::Playing if self.game.paused => match key.code {
                KeyCode::Esc | KeyCode::Enter => self.game.toggle_pause(),
                KeyCode::Char('q') => self.back_to_title(),
                KeyCode::Left | KeyCode::Char('h' | '-') => self.change_speed(-1),
                KeyCode::Right | KeyCode::Char('l' | '+' | '=') => self.change_speed(1),
                _ => {}
            },
            Screen::Playing if self.game.vim_mode() => {
                if let Some(k) = vim_key_for(key) {
                    let cues = self.game.press(Input::Vim(k));
                    self.handle(cues);
                }
            }
            Screen::Playing => match key.code {
                KeyCode::Esc => self.game.toggle_pause(),
                // Ctrl+L limpa a tela no bash: aqui só passa a vassoura
                KeyCode::Char('l') if ctrl => self.effects.add_unique_effect(
                    "screen",
                    fx::sweep_in(
                        Motion::UpToDown,
                        8,
                        0,
                        BG.color(),
                        (260, Interpolation::QuadOut),
                    ),
                ),
                _ => {
                    if let Some(input) = input_for(key) {
                        let cues = self.game.press(input);
                        self.handle(cues);
                    }
                }
            },
        }
    }

    /// ← → no título e na pausa. Fica salvo pra próxima vez.
    fn change_speed(&mut self, delta: i32) {
        if self.game.change_speed(delta) {
            record::save_speed(self.game.speed_name());
            self.speed_flash = self.time;
        }
    }

    /// Escolha do treino: anda na grade, marca e desmarca. Apertar o próprio
    /// golpe (Ctrl+T, Alt+D...) também marca.
    fn setup_key(&mut self, key: KeyEvent) {
        if let Some(Input::Bind(b)) = input_for(key) {
            self.pick = b.index();
            self.toggle_practice(b);
            return;
        }
        let (row, col) = (self.pick % PICK_ROWS, self.pick / PICK_ROWS);
        match key.code {
            KeyCode::Esc => self.back_to_title(),
            KeyCode::Enter => self.start_practice(),
            KeyCode::Up | KeyCode::Char('k') if row > 0 => self.pick -= 1,
            KeyCode::Down | KeyCode::Char('j') if row + 1 < PICK_ROWS => self.pick += 1,
            KeyCode::Left | KeyCode::Char('h') if col > 0 => self.pick -= PICK_ROWS,
            KeyCode::Right | KeyCode::Char('l') if self.pick + PICK_ROWS < Bind::ALL.len() => {
                self.pick += PICK_ROWS
            }
            KeyCode::Char(' ' | 'x') => self.toggle_practice(Bind::ALL[self.pick]),
            KeyCode::Char('a') => {
                self.game.practice = Bind::ALL.to_vec();
                self.save_practice();
            }
            KeyCode::Char('n') => {
                self.game.practice.clear();
                self.save_practice();
            }
            KeyCode::Char('p') => {
                self.game.practice = DEFAULT_PRACTICE.to_vec();
                self.save_practice();
            }
            _ => {}
        }
    }

    fn toggle_practice(&mut self, b: Bind) {
        let p = &mut self.game.practice;
        match p.iter().position(|&x| x == b) {
            Some(i) => {
                p.remove(i);
            }
            None => p.push(b),
        }
        self.bind_flash[b.index()] = self.time;
        self.save_practice();
    }

    fn save_practice(&mut self) {
        // na ordem do painel, pra ficar igual toda vez
        self.game.practice.sort_by_key(|b| b.index());
        let labels: Vec<&str> = self.game.practice.iter().map(|b| b.label()).collect();
        record::save_practice(&labels);
    }

    /// Escolha do treino vim: níveis numa coluna, linguagens na outra.
    /// Número marca o nível (0 é o 10), a inicial marca a linguagem.
    fn vim_setup_key(&mut self, key: KeyEvent) {
        let n = VIM_LEVELS.len();
        let on_langs = self.vim_pick >= n;
        if let KeyCode::Char(c) = key.code {
            if let Some(d) = c.to_digit(10) {
                let level = (d as usize + n - 1) % n;
                self.vim_pick = level;
                self.toggle_vim_level(level);
                return;
            }
            if let Some(i) = LANGS.iter().position(|l| l.name().starts_with(c)) {
                self.vim_pick = n + i;
                self.toggle_vim_lang(LANGS[i]);
                return;
            }
        }
        match key.code {
            KeyCode::Esc => self.back_to_title(),
            KeyCode::Enter => self.start_vim_practice(),
            KeyCode::Up | KeyCode::Char('k') if self.vim_pick != 0 && self.vim_pick != n => {
                self.vim_pick -= 1
            }
            KeyCode::Down | KeyCode::Char('j')
                if self.vim_pick != n - 1 && self.vim_pick != n + LANGS.len() - 1 =>
            {
                self.vim_pick += 1
            }
            KeyCode::Left | KeyCode::Char('h') if on_langs => {
                self.vim_pick = (self.vim_pick - n).min(n - 1)
            }
            KeyCode::Right | KeyCode::Char('l') if !on_langs => {
                self.vim_pick = n + self.vim_pick.min(LANGS.len() - 1)
            }
            KeyCode::Char(' ' | 'x') if on_langs => self.toggle_vim_lang(LANGS[self.vim_pick - n]),
            KeyCode::Char(' ' | 'x') => self.toggle_vim_level(self.vim_pick),
            KeyCode::Char('a') => {
                self.game.vim_levels = (0..n).collect();
                self.game.vim_langs = LANGS.to_vec();
                self.save_vim_practice();
            }
            KeyCode::Char('n') => {
                self.game.vim_levels.clear();
                self.game.vim_langs.clear();
                self.save_vim_practice();
            }
            _ => {}
        }
    }

    fn toggle_vim_level(&mut self, level: usize) {
        let v = &mut self.game.vim_levels;
        match v.iter().position(|&l| l == level) {
            Some(i) => {
                v.remove(i);
            }
            None => v.push(level),
        }
        self.vim_flash = (level, self.time);
        self.save_vim_practice();
    }

    fn toggle_vim_lang(&mut self, lang: Lang) {
        let v = &mut self.game.vim_langs;
        match v.iter().position(|&l| l == lang) {
            Some(i) => {
                v.remove(i);
            }
            None => v.push(lang),
        }
        let i = LANGS.iter().position(|&l| l == lang).unwrap_or(0);
        self.vim_flash = (VIM_LEVELS.len() + i, self.time);
        self.save_vim_practice();
    }

    fn save_vim_practice(&mut self) {
        // na ordem da tela, pra ficar igual toda vez
        self.game.vim_levels.sort_unstable();
        self.game
            .vim_langs
            .sort_by_key(|l| LANGS.iter().position(|x| x == l));
        let langs: Vec<&str> = self.game.vim_langs.iter().map(|l| l.short()).collect();
        record::save_vim_practice(&self.game.vim_levels, &langs);
    }

    fn open_vim_setup(&mut self) {
        self.game.screen = Screen::VimPracticeSetup;
        self.game.paused = false;
        self.menu = 3;
        self.particles.clear();
        self.floaters.clear();
        self.outgoing = None;
        self.vim_flash = (0, -10.0);
        self.effects
            .add_unique_effect("screen", fx::coalesce((500, Interpolation::ExpoOut)));
    }

    /// Treino vim. Sem nada marcado, pisca o aviso e fica na escolha; sem
    /// nvim, mostra o motivo lá.
    fn start_vim_practice(&mut self) {
        self.reset();
        match self.game.start_vim_practice() {
            Ok(cues) if cues.is_empty() => self.empty_flash = self.time,
            Ok(cues) => self.handle(cues),
            Err(e) => {
                self.vim_error = Some(e);
                self.vim_err_at = self.time;
            }
        }
    }

    fn open_setup(&mut self) {
        self.game.screen = Screen::PracticeSetup;
        self.game.paused = false;
        self.menu = 1;
        self.particles.clear();
        self.floaters.clear();
        self.outgoing = None;
        self.bind_flash = [-10.0; Bind::ALL.len()];
        self.effects
            .add_unique_effect("screen", fx::coalesce((500, Interpolation::ExpoOut)));
    }

    /// Limpa o que sobrou da partida anterior antes de começar outra.
    fn reset(&mut self) {
        self.particles.clear();
        self.floaters.clear();
        self.outgoing = None;
        self.freeze = 0.0;
        self.shown_score = 0.0;
        self.bind_flash = [-10.0; Bind::ALL.len()];
        self.last_cmd = None;
    }

    fn start(&mut self) {
        self.reset();
        let cues = self.game.start();
        self.handle(cues);
    }

    /// Modo vim. Sem nvim instalado, avisa no título e fica lá.
    fn start_vim(&mut self) {
        self.menu = 2;
        self.reset();
        match self.game.start_vim() {
            Ok(cues) => self.handle(cues),
            Err(e) => {
                self.vim_error = Some(e);
                self.vim_err_at = self.time;
            }
        }
    }

    fn layout(&self) -> ui::PlayLayout {
        if self.game.vim_mode() {
            vimui::layout(self.size, 0, 0)
        } else {
            ui::layout(self.size, 0, 0)
        }
    }

    fn start_practice(&mut self) {
        if self.game.practice.is_empty() {
            self.empty_flash = self.time;
            return;
        }
        self.reset();
        let cues = self.game.start_practice();
        self.handle(cues);
    }

    fn back_to_title(&mut self) {
        self.game.screen = Screen::Title;
        self.game.paused = false;
        self.particles.clear();
        self.floaters.clear();
        self.outgoing = None;
        self.effects
            .add_unique_effect("screen", fx::coalesce((700, Interpolation::ExpoOut)));
    }

    fn handle(&mut self, cues: Vec<Cue>) {
        use Interpolation::*;
        let l = self.layout();
        // onde o texto que pula pode nascer sem cobrir letra (nem as que estão caindo)
        let mut free_after = self.game.line.len();
        for cue in cues {
            match cue {
                Cue::Started => self.effects.add_unique_effect(
                    "screen",
                    fx::sweep_in(Motion::LeftToRight, 30, 0, BG.color(), (450, QuadOut)),
                ),
                Cue::LevelUp { life } => {
                    let banner = fx::sequence(&[
                        fx::coalesce((450, QuadOut)),
                        fx::sleep(800),
                        fx::dissolve((350, QuadIn)),
                    ]);
                    self.effects
                        .add_unique_effect("banner", banner.with_area(ui::banner_rect(&l)));
                    if life {
                        // coração subindo do VIDAS
                        let (x, y) = (l.stats.x as f32 + 10.0, l.stats.y as f32 + 2.0);
                        self.burst(x, y, 40, 60.0, &[RED, Rgb(255, 150, 170), WHITE]);
                        self.floaters.spawn("+1 ♥", x + 7.0, y, RED);
                    }
                }
                Cue::Shown { after_hit } => self.shown(&l, after_hit),
                Cue::Typed { change, ok } => {
                    // a faísca sai da letra do alvo, logo embaixo do shell
                    let (x, y) = ui::target_cell(&l, change.from);
                    if ok {
                        let c = juice::combo_color(self.game.combo, self.time);
                        self.burst(x, y, 4, 30.0, &[c, c.lerp(WHITE, 0.4)]);
                    } else {
                        // letra errada: pisca vermelho em cima dela e treme de leve
                        self.shake.add(0.25);
                        self.burst(x, y, 10, 45.0, &[RED, ORANGE]);
                        self.effects.add_unique_effect(
                            "typo",
                            fx::fade_from(WHITE.color(), RED.color(), (260, QuadOut))
                                .with_area(ui::char_span(&l, self.view, change.from, change.to)),
                        );
                    }
                }
                Cue::Edited { change } => self.line_fx(&l, &change, DIM),
                Cue::Bind {
                    bind,
                    change,
                    credited,
                    milestone,
                } => {
                    self.bind_flash[bind.index()] = self.time;
                    self.line_fx(&l, &change, CYAN);
                    if let Some((at, text)) = &change.removed {
                        free_after = free_after.max(at + text.chars().count());
                    }
                    if credited {
                        let c = juice::combo_color(self.game.combo, self.time);
                        let text = format!("{}!", bind.label().to_uppercase());
                        self.combo_pop(&l, free_after, &text, c);
                    }
                    if milestone {
                        self.milestone(&l);
                    }
                }
                Cue::Fixed { milestone, .. } => {
                    self.combo_pop(&l, free_after, "CONSERTOU!", GREEN);
                    if milestone {
                        self.milestone(&l);
                    }
                }
                Cue::Hit {
                    at,
                    points,
                    crit,
                    milestone,
                    ..
                } => {
                    let ch = self.game.run[at];
                    self.outgoing = Some(Outgoing {
                        ch,
                        left: OUTGOING_SECS,
                        color: GREEN,
                    });
                    self.shatter(&l, ch.target, &[GREEN, GREEN, WHITE]);
                    let first = ch.target.split('\n').next().unwrap_or("");
                    let len = first.chars().count();
                    let (x, y) = if ch.vim.is_some() {
                        vimui::target_cell(&l, 0, len)
                    } else {
                        ui::target_cell(&l, len)
                    };
                    let c = juice::combo_color(self.game.combo, self.time);
                    let (count, speed) = if crit { (110, 120.0) } else { (50, 80.0) };
                    self.burst(x, y, count, speed, &[c, c.lerp(WHITE, 0.5), YELLOW]);
                    let text = format!("+{}", ui::thousands(points));
                    let color = if crit { YELLOW } else { c };
                    if ch.vim.is_some() {
                        let right = ui::panel_inner(l.target).right() as f32;
                        self.floaters.pop(text, x + 2.0, y, right, color);
                    } else {
                        let after = len.max(self.game.line.len()).min(ui::input_room(&l));
                        self.pop(&l, after, &text, color);
                    }
                    self.effects.add_unique_effect(
                        "combo",
                        fx::fade_from_fg(WHITE.color(), (350, QuadOut)).with_area(l.combo),
                    );
                    if crit {
                        self.freeze = HIT_STOP_SECS;
                    }
                    if milestone {
                        self.milestone(&l);
                    }
                }
                Cue::Miss { at, broke, .. } => {
                    let ch = self.game.run[at];
                    self.outgoing = Some(Outgoing {
                        ch,
                        left: OUTGOING_SECS,
                        color: RED,
                    });
                    self.shatter(&l, ch.target, &[RED, Rgb(150, 40, 60)]);
                    self.shake.add(0.9);
                    self.effects.add_unique_effect(
                        "flash",
                        fx::fade_from(
                            Rgb(255, 90, 90).color(),
                            Rgb(110, 12, 24).color(),
                            (450, QuadOut),
                        ),
                    );
                    if broke >= 3 {
                        // o combo quebra em cacos que caem
                        let shards = [DIM, Rgb(80, 84, 110), RED];
                        self.particles.burst(
                            &mut self.rng,
                            &Burst {
                                x: l.combo.x as f32 + 10.0,
                                y: l.combo.y as f32 + 2.0,
                                count: 70,
                                speed: 60.0,
                                life: (0.6, 1.1),
                                gravity: 160.0,
                                up: 30.0,
                                colors: &shards,
                            },
                        );
                    }
                }
                Cue::Skipped { at } => {
                    // pulado: sai cinza, sem tremer
                    let ch = self.game.run[at];
                    self.outgoing = Some(Outgoing {
                        ch,
                        left: OUTGOING_SECS,
                        color: DIM,
                    });
                    self.shatter(&l, ch.target, &[DIM, TRACK]);
                }
                Cue::VimCmd {
                    cmd,
                    credited,
                    milestone,
                } => {
                    if credited {
                        let c = juice::combo_color(self.game.combo, self.time);
                        let text = format!("{}!", vim::pretty(&cmd));
                        self.vim_pop(&l, &text, c);
                    }
                    self.last_cmd = Some((cmd, self.time));
                    if milestone {
                        self.milestone(&l);
                    }
                }
                Cue::VimChanged { removed, rows } => {
                    // o que saiu voa em pedaços; as linhas mexidas acendem
                    for (row, col, text) in removed {
                        for (k, ch) in text.chars().enumerate() {
                            if ch == ' ' {
                                continue;
                            }
                            let (x, y) = vimui::cell(&l, self, row, col + k);
                            let color = if self.rng.f32() < 0.6 { RED } else { ORANGE };
                            self.floaters.debris(ch, x, y, color, &mut self.rng);
                        }
                    }
                    if rows.1 > rows.0 {
                        self.effects.add_unique_effect(
                            "touch",
                            fx::fade_from(BG.color(), CYAN.lerp(BG, 0.3).color(), (300, QuadOut))
                                .with_area(vimui::rows_rect(&l, self, rows.0, rows.1)),
                        );
                    }
                }
                Cue::VimError => {
                    self.vim_err_at = self.time;
                    self.shake.add(0.2);
                }
                Cue::GameOver | Cue::Won | Cue::Summary => {
                    self.particles.clear();
                    self.floaters.clear();
                    if self.game.new_record && self.game.vim_mode() {
                        record::save_vim(self.game.vim_record);
                    } else if self.game.new_record {
                        record::save(self.game.record);
                    }
                    self.effects
                        .add_unique_effect("screen", fx::coalesce((900, ExpoOut)));
                }
            }
        }
    }

    /// Comando novo entrando: o velho (se tiver) fica verde ou vermelho e se
    /// desfaz, e o novo se monta. Na edição, a linha pronta se monta também.
    fn shown(&mut self, l: &ui::PlayLayout, after_hit: bool) {
        use Interpolation::*;
        let target = match &self.outgoing {
            Some(out) => {
                let c = if after_hit { GREEN } else { out.color };
                fx::sequence(&[
                    fx::parallel(&[
                        fx::fade_to_fg(c.color(), (140, QuadOut)),
                        fx::dissolve((280, QuadIn)),
                    ]),
                    fx::coalesce((320, QuadOut)),
                ])
            }
            None => fx::coalesce((380, QuadOut)),
        };
        self.effects
            .add_unique_effect("target", target.with_area(ui::panel_inner(l.target)));
        if self.game.is_edit() || self.game.vim_mode() {
            let delay = if self.outgoing.is_some() { 280 } else { 0 };
            self.effects.add_unique_effect(
                "line",
                fx::sequence(&[fx::sleep(delay), fx::coalesce((420, QuadOut))])
                    .with_area(ui::panel_inner(l.input)),
            );
        }
    }

    /// Efeito do que uma tecla fez na linha: letras apagadas voam, o cursor
    /// que pulou deixa rastro, o que mudou (colar, trocar, maiúscula) acende.
    fn line_fx(&mut self, l: &ui::PlayLayout, change: &Change, trail: Rgb) {
        use Interpolation::*;
        if let Some((at, text)) = &change.removed {
            for (k, ch) in text.chars().enumerate() {
                if ch == ' ' {
                    continue;
                }
                let (x, y) = ui::char_cell(l, self.view, at + k);
                let color = if self.rng.f32() < 0.6 { RED } else { ORANGE };
                self.floaters.debris(ch, x, y, color, &mut self.rng);
            }
        } else if let Some((a, b)) = change.touched {
            self.effects.add_unique_effect(
                "touch",
                fx::fade_from(BG.color(), GREEN.color(), (380, QuadOut))
                    .with_area(ui::char_span(l, self.view, a, b)),
            );
            let (x, y) = ui::target_cell(l, b);
            self.burst(x, y, 12, 40.0, &[GREEN, YELLOW]);
        } else if change.from != change.to {
            // rastro de onde o cursor saiu até onde chegou
            let span = ui::char_span(l, self.view, change.from, change.to);
            self.effects.add_unique_effect(
                "move",
                fx::fade_from(WHITE.color(), trail.lerp(BG, 0.35).color(), (300, QuadOut))
                    .with_area(span),
            );
        }
    }

    /// Texto pulando do cursor do editor (modo vim) + o combo piscando.
    fn vim_pop(&mut self, l: &ui::PlayLayout, text: &str, color: Rgb) {
        let (row, col) = self
            .game
            .vim
            .as_ref()
            .map(|v| (v.snap.row, v.snap.col))
            .unwrap_or((0, 0));
        let (x, y) = vimui::cell(l, self, row, col);
        let right = ui::panel_inner(l.input).right() as f32;
        self.floaters.pop(text, x + 2.0, y, right, color);
        self.effects.add_unique_effect(
            "combo",
            fx::fade_from_fg(WHITE.color(), (300, Interpolation::QuadOut)).with_area(l.combo),
        );
        self.burst(x, y, 16, 50.0, &[color, WHITE]);
    }

    /// Faísca de cada letra do que saiu: no vim, o alvo de várias linhas.
    fn shatter(&mut self, l: &ui::PlayLayout, target: &str, colors: &[Rgb]) {
        if !self.game.vim_mode() {
            self.shatter_target(l, target, colors);
            return;
        }
        for (r, line) in target.split('\n').enumerate() {
            for (i, ch) in line.chars().enumerate() {
                if ch == ' ' {
                    continue;
                }
                let (x, y) = vimui::target_cell(l, r, i);
                let color = colors[self.rng.next_u64() as usize % colors.len()];
                let p = Particle {
                    x: x * 2.0 + 1.0,
                    y: y * 4.0 + 2.0,
                    vx: self.rng.range(-35.0, 35.0),
                    vy: self.rng.range(-45.0, 5.0),
                    age: 0.0,
                    life: self.rng.range(0.35, 0.75),
                    gravity: 90.0,
                    color,
                };
                self.particles.push(p);
            }
        }
    }

    /// Texto grande pulando da linha + o número do combo piscando.
    fn combo_pop(&mut self, l: &ui::PlayLayout, after: usize, text: &str, color: Rgb) {
        self.pop(l, after, text, color);
        self.effects.add_unique_effect(
            "combo",
            fx::fade_from_fg(WHITE.color(), (300, Interpolation::QuadOut)).with_area(l.combo),
        );
        let (cx, cy) = (l.combo.x as f32 + 10.0, l.combo.y as f32 + 2.0);
        self.burst(cx, cy, 24, 70.0, &[color, WHITE]);
    }

    /// Texto pulando na linha do shell, logo depois da letra `after`.
    fn pop(&mut self, l: &ui::PlayLayout, after: usize, text: &str, color: Rgb) {
        let inner = ui::panel_inner(l.input);
        let (x, y) = ui::char_cell(l, self.view, after);
        self.floaters
            .pop(text, x + 2.0, y, inner.right() as f32, color);
    }

    fn milestone(&mut self, l: &ui::PlayLayout) {
        let rainbow: Vec<Rgb> = (0..12).map(|i| juice::hue(i as f32 / 12.0)).collect();
        let (cx, cy) = (l.combo.x as f32 + 10.0, l.combo.y as f32 + 2.0);
        self.particles.burst(
            &mut self.rng,
            &Burst {
                x: cx,
                y: cy,
                count: 180,
                speed: 130.0,
                life: (0.6, 1.3),
                gravity: 60.0,
                up: 20.0,
                colors: &rainbow,
            },
        );
        self.effects.add_unique_effect(
            "hud",
            fx::fade_from_fg(YELLOW.color(), (700, Interpolation::QuadOut)).with_area(l.hud),
        );
    }

    fn burst(&mut self, x: f32, y: f32, count: usize, speed: f32, colors: &[Rgb]) {
        self.particles.burst(
            &mut self.rng,
            &Burst {
                x,
                y,
                count,
                speed,
                life: (0.2, 0.55),
                gravity: 60.0,
                up: 12.0,
                colors,
            },
        );
    }

    /// Uma faísca por letra do comando que saiu, de onde a letra está.
    /// A posição ignora a quebra de linha por palavra: é aproximada, e pra faísca basta.
    fn shatter_target(&mut self, l: &ui::PlayLayout, target: &str, colors: &[Rgb]) {
        let inner = ui::panel_inner(l.target);
        let width = inner.width.max(1) as usize;
        for (i, ch) in target.chars().enumerate() {
            if ch == ' ' {
                continue;
            }
            let (col, row) = ((i % width) as f32, (i / width) as f32);
            let color = colors[self.rng.next_u64() as usize % colors.len()];
            let p = Particle {
                x: (inner.x as f32 + col) * 2.0 + 1.0,
                y: (inner.y as f32 + row) * 4.0 + 2.0,
                vx: self.rng.range(-35.0, 35.0),
                vy: self.rng.range(-45.0, 5.0),
                age: 0.0,
                life: self.rng.range(0.35, 0.75),
                gravity: 90.0,
                color,
            };
            self.particles.push(p);
        }
    }

    /// Partículas de fundo: brasas subindo no título, fogos quando zera.
    fn ambient(&mut self, dt: f32) {
        let area = self.size;
        match self.game.screen {
            Screen::Title | Screen::PracticeSetup | Screen::VimPracticeSetup => {
                self.spawn_timer += dt * 28.0;
                while self.spawn_timer >= 1.0 {
                    self.spawn_timer -= 1.0;
                    let color = ORANGE.lerp(MAGENTA, self.rng.f32());
                    let p = Particle {
                        x: self.rng.range(area.x as f32, area.right() as f32) * 2.0,
                        y: area.bottom() as f32 * 4.0 - 1.0,
                        vx: self.rng.range(-5.0, 5.0),
                        vy: -self.rng.range(10.0, 26.0),
                        age: 0.0,
                        life: self.rng.range(1.6, 3.2),
                        gravity: -3.0,
                        color,
                    };
                    self.particles.push(p);
                }
            }
            Screen::Won => {
                self.spawn_timer += dt;
                if self.spawn_timer >= 0.45 {
                    self.spawn_timer = 0.0;
                    let base = juice::hue(self.rng.f32());
                    let colors = [base, base.lerp(WHITE, 0.5), YELLOW, CYAN];
                    let x = self
                        .rng
                        .range(area.width as f32 * 0.1, area.width as f32 * 0.9);
                    let y = self
                        .rng
                        .range(area.height as f32 * 0.12, area.height as f32 * 0.5);
                    self.particles.burst(
                        &mut self.rng,
                        &Burst {
                            x,
                            y,
                            count: 90,
                            speed: 95.0,
                            life: (0.7, 1.4),
                            gravity: 50.0,
                            up: 10.0,
                            colors: &colors,
                        },
                    );
                }
            }
            _ => self.spawn_timer = 0.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(code: KeyCode, mods: KeyModifiers) -> KeyEvent {
        KeyEvent::new(code, mods)
    }

    #[test]
    fn keys_map_to_binds() {
        let none = KeyModifiers::NONE;
        let ctrl = KeyModifiers::CONTROL;
        let alt = KeyModifiers::ALT;
        assert_eq!(
            input_for(key(KeyCode::Char('a'), ctrl)),
            Some(Input::Bind(Bind::CtrlA))
        );
        assert_eq!(
            input_for(key(KeyCode::Char('b'), alt)),
            Some(Input::Bind(Bind::AltB))
        );
        assert_eq!(
            input_for(key(KeyCode::Backspace, alt)),
            Some(Input::Bind(Bind::AltBackspace))
        );
        // Ctrl+H chega como Ctrl+h no terminal
        assert_eq!(
            input_for(key(KeyCode::Char('h'), ctrl)),
            Some(Input::Bind(Bind::CtrlH))
        );
        assert_eq!(
            input_for(key(KeyCode::Char('/'), ctrl | alt)),
            Some(Input::Op(Op::Insert('/'))),
            "AltGr vira letra"
        );
        assert_eq!(
            input_for(key(KeyCode::Char('A'), KeyModifiers::SHIFT)),
            Some(Input::Op(Op::Insert('A')))
        );
        assert_eq!(input_for(key(KeyCode::Char('z'), ctrl)), None);
        assert_eq!(input_for(key(KeyCode::Tab, none)), Some(Input::Skip));
        assert_eq!(
            input_for(key(KeyCode::Left, none)),
            Some(Input::Op(Op::Left))
        );
    }

    #[test]
    fn vim_gets_every_key() {
        let none = KeyModifiers::NONE;
        let ctrl = KeyModifiers::CONTROL;
        assert_eq!(vim_key_for(key(KeyCode::Esc, none)), Some(VimKey::Esc));
        assert_eq!(
            vim_key_for(key(KeyCode::Char('c'), ctrl)),
            Some(VimKey::Ctrl('c'))
        );
        assert_eq!(
            vim_key_for(key(KeyCode::Char('a'), ctrl)).map(VimKey::notation),
            Some("<C-a>".to_string())
        );
        assert_eq!(
            vim_key_for(key(KeyCode::Char('<'), KeyModifiers::SHIFT)).map(VimKey::notation),
            Some("<lt>".to_string())
        );
        assert_eq!(
            vim_key_for(key(KeyCode::Char('{'), ctrl | KeyModifiers::ALT)),
            Some(VimKey::Char('{')),
            "AltGr vira letra"
        );
    }
}
