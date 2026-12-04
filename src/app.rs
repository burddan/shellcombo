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
    challenges::CHALLENGES,
    game::{Cue, Game, Screen},
    juice::{
        self, BG, Burst, CYAN, DIM, GREEN, MAGENTA, ORANGE, Particle, Particles, RED, Rgb, Rng,
        Shake, TEXT, WHITE, YELLOW,
    },
    ui,
};

/// Quanto tempo o desafio acertado fica na tela explodindo.
const OUTGOING_SECS: f32 = 0.28;
/// Congelada do acerto crítico (hit-stop).
const HIT_STOP_SECS: f32 = 0.09;

pub struct App {
    pub game: Game,
    pub effects: EffectManager<&'static str>,
    pub particles: Particles,
    pub shake: Shake,
    pub rng: Rng,
    pub freeze: f32,
    pub time: f32,
    pub size: Rect,
    pub shown_score: f64,
    /// (desafio, segundos) que está saindo da tela depois de um acerto.
    pub outgoing: Option<(usize, f32)>,
    pub quit: bool,
    spawn_timer: f32,
}

impl Default for App {
    fn default() -> Self {
        Self::new()
    }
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
            game: Game::new(),
            effects,
            particles: Particles::default(),
            shake: Shake::default(),
            rng: Rng::seeded(),
            freeze: 0.0,
            time: 0.0,
            size: Rect::new(0, 0, 80, 24),
            shown_score: 0.0,
            outgoing: None,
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
        self.shake.update(real);

        if let Some((_, left)) = self.outgoing.as_mut() {
            *left -= dt;
        }
        if self.outgoing.is_some_and(|(_, left)| left <= 0.0) {
            self.outgoing = None;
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
        // o que já foi digitado nunca fica coberto por partícula
        let mut protect = None;
        match self.game.screen {
            Screen::Title => ui::title(frame, area, self),
            Screen::Playing => {
                let l = ui::layout(area, dx, dy);
                ui::playing(frame, &l, self);
                let inner = ui::panel_inner(l.input);
                let (cursor_x, _) = ui::cursor_cell(&l, &self.game.input);
                protect = Some(Rect {
                    width: (cursor_x as u16 + 1).saturating_sub(inner.x),
                    height: 1,
                    ..inner
                });
            }
            Screen::GameOver => ui::end_screen(frame, area, self, false),
            Screen::Won => ui::end_screen(frame, area, self, true),
        }
        self.effects.process_effects(dt, frame.buffer_mut(), area);
        self.particles.render(frame.buffer_mut(), area, protect);
        if self.freeze > 0.0 {
            frame
                .buffer_mut()
                .set_style(area, Style::new().add_modifier(Modifier::REVERSED));
        }
    }

    pub fn key(&mut self, key: KeyEvent) {
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        let alt = key.modifiers.contains(KeyModifiers::ALT);
        if ctrl && key.code == KeyCode::Char('c') {
            self.quit = true;
            return;
        }
        match self.game.screen {
            Screen::Title => match key.code {
                KeyCode::Enter => self.start(),
                KeyCode::Esc | KeyCode::Char('q') => self.quit = true,
                _ => {}
            },
            Screen::GameOver | Screen::Won => match key.code {
                KeyCode::Enter => self.start(),
                KeyCode::Esc => self.back_to_title(),
                _ => {}
            },
            Screen::Playing => match key.code {
                KeyCode::Esc => self.back_to_title(),
                KeyCode::Enter => {
                    let cues = self.game.submit();
                    self.handle(cues);
                }
                KeyCode::Backspace => self.game.backspace(),
                KeyCode::Char('u') if ctrl && !alt => self.game.clear_line(),
                KeyCode::Char('w') if ctrl && !alt => self.game.delete_word(),
                // Ctrl+Alt passa: é o AltGr de teclado ABNT no Windows.
                KeyCode::Char(c) if !ctrl || alt => {
                    self.game.type_char(c);
                    self.typing_sparks();
                }
                _ => {}
            },
        }
    }

    fn start(&mut self) {
        self.particles.clear();
        self.outgoing = None;
        self.freeze = 0.0;
        self.shown_score = 0.0;
        let cues = self.game.start();
        self.handle(cues);
    }

    fn back_to_title(&mut self) {
        self.game.screen = Screen::Title;
        self.particles.clear();
        self.outgoing = None;
        self.effects
            .add_unique_effect("screen", fx::coalesce((700, Interpolation::ExpoOut)));
    }

    fn handle(&mut self, cues: Vec<Cue>) {
        use Interpolation::*;
        let l = ui::layout(self.size, 0, 0);
        for cue in cues {
            match cue {
                Cue::Started => self.effects.add_unique_effect(
                    "screen",
                    fx::sweep_in(Motion::LeftToRight, 30, 0, BG.color(), (450, QuadOut)),
                ),
                Cue::LevelUp => {
                    let banner = fx::sequence(&[
                        fx::coalesce((450, QuadOut)),
                        fx::sleep(800),
                        fx::dissolve((350, QuadIn)),
                    ]);
                    self.effects
                        .add_unique_effect("banner", banner.with_area(ui::banner_rect(&l)));
                }
                Cue::Shown { after_hit } => {
                    let exploding = after_hit && self.outgoing.is_some();
                    let prompt = if exploding {
                        // o desafio acertado fica verde e se desfaz (as faíscas saem no Hit)
                        fx::sequence(&[
                            fx::parallel(&[
                                fx::fade_to_fg(GREEN.color(), (140, QuadOut)),
                                fx::dissolve((280, QuadIn)),
                            ]),
                            fx::coalesce((320, QuadOut)),
                        ])
                    } else {
                        fx::coalesce((380, QuadOut))
                    };
                    let files = if exploding {
                        fx::sequence(&[fx::dissolve(280), fx::coalesce((320, QuadOut))])
                    } else {
                        fx::coalesce((380, QuadOut))
                    };
                    self.effects.add_unique_effect(
                        "challenge",
                        prompt.with_area(ui::panel_inner(l.challenge)),
                    );
                    self.effects
                        .add_unique_effect("files", files.with_area(ui::panel_inner(l.files)));
                }
                Cue::Hit {
                    solved,
                    crit,
                    milestone,
                } => {
                    if self.game.banner <= 0.0 {
                        self.outgoing = Some((solved, OUTGOING_SECS));
                        self.shatter_prompt(&l, solved);
                    }
                    let (x, y) = ui::cursor_cell(&l, &self.game.last_input);
                    let c = juice::combo_color(self.game.combo, self.time);
                    let colors = [c, c.lerp(WHITE, 0.5), YELLOW];
                    self.particles.burst(
                        &mut self.rng,
                        &Burst {
                            x,
                            y,
                            count: if crit { 110 } else { 50 },
                            speed: if crit { 120.0 } else { 80.0 },
                            life: (0.4, 0.9),
                            gravity: 70.0,
                            up: 25.0,
                            colors: &colors,
                        },
                    );
                    self.effects.add_unique_effect(
                        "combo",
                        fx::fade_from_fg(WHITE.color(), (350, QuadOut)).with_area(l.combo),
                    );
                    if crit {
                        self.freeze = HIT_STOP_SECS;
                    }
                    if milestone {
                        let rainbow: Vec<Rgb> =
                            (0..12).map(|i| juice::hue(i as f32 / 12.0)).collect();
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
                            fx::fade_from_fg(YELLOW.color(), (700, QuadOut)).with_area(l.hud),
                        );
                    }
                }
                Cue::Miss { broke } => {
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
                Cue::WrongAgain => self.shake.add(0.5),
                Cue::Retyped => {
                    let (x, y) = ui::cursor_cell(&l, &self.game.last_input);
                    self.particles.burst(
                        &mut self.rng,
                        &Burst {
                            x,
                            y,
                            count: 25,
                            speed: 50.0,
                            life: (0.3, 0.6),
                            gravity: 60.0,
                            up: 15.0,
                            colors: &[GREEN, WHITE],
                        },
                    );
                }
                Cue::GameOver | Cue::Won => {
                    self.particles.clear();
                    self.effects
                        .add_unique_effect("screen", fx::coalesce((900, ExpoOut)));
                }
            }
        }
    }

    /// Uma faísca por letra do desafio acertado, saindo de onde a letra está.
    /// A posição ignora a quebra de linha por palavra: é aproximada, e pra faísca basta.
    fn shatter_prompt(&mut self, l: &ui::PlayLayout, solved: usize) {
        let inner = ui::panel_inner(l.challenge);
        let width = inner.width.max(1) as usize;
        let prompt = CHALLENGES[solved].prompt;
        for (i, ch) in prompt.chars().enumerate() {
            if ch == ' ' {
                continue;
            }
            let (col, row) = ((i % width) as f32, (i / width) as f32);
            let color = if self.rng.f32() < 0.7 { GREEN } else { WHITE };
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

    fn typing_sparks(&mut self) {
        let l = ui::layout(self.size, 0, 0);
        let (x, y) = ui::cursor_cell(&l, &self.game.input);
        let c = juice::combo_color(self.game.combo, self.time);
        self.particles.burst(
            &mut self.rng,
            &Burst {
                x,
                y,
                count: 4,
                speed: 30.0,
                life: (0.15, 0.3),
                gravity: 40.0,
                up: 8.0,
                colors: &[c, c.lerp(WHITE, 0.4)],
            },
        );
    }

    /// Partículas de fundo: brasas subindo no título, fogos quando zera.
    fn ambient(&mut self, dt: f32) {
        let area = self.size;
        match self.game.screen {
            Screen::Title => {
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
