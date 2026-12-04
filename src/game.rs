//! Regras do jogo: combo, pontos, vidas, tempo. Não desenha nada; devolve
//! "deixas" (`Cue`) que o app transforma em efeito visual.

use crate::challenges::{CHALLENGES, Challenge};

pub const MAX_LIVES: u8 = 3;
pub const BANNER_SECS: f32 = 1.6;
/// Responder com pelo menos 60% do tempo sobrando é acerto crítico.
pub const CRIT_FRAC: f32 = 0.6;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    Title,
    Playing,
    GameOver,
    Won,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Feedback {
    None,
    Hit {
        points: u64,
        crit: bool,
        milestone: Option<u32>,
        lesson: &'static str,
    },
    Miss {
        answer: &'static str,
        timeout: bool,
    },
    Retyped {
        lesson: &'static str,
    },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cue {
    Started,
    /// Nível novo: mostra o banner (o desafio aparece quando ele some).
    LevelUp,
    /// Desafio novo na tela. `after_hit`: o anterior foi acertado de primeira.
    Shown {
        after_hit: bool,
    },
    Hit {
        solved: usize,
        crit: bool,
        milestone: bool,
    },
    /// Errou ou o tempo acabou. `broke`: o combo que se perdeu.
    Miss {
        broke: u32,
    },
    /// Errou de novo enquanto redigitava a resposta.
    WrongAgain,
    Retyped,
    GameOver,
    Won,
}

pub struct Game {
    pub screen: Screen,
    pub index: usize,
    pub input: String,
    /// O último comando enviado (o app solta as partículas de onde ele terminou).
    pub last_input: String,
    pub score: u64,
    pub combo: u32,
    pub best_combo: u32,
    pub lives: u8,
    pub hits: u32,
    pub time_left: f32,
    /// Errou: tem que redigitar a resposta pra seguir, sem tempo e sem pontos.
    pub retry: bool,
    pub banner: f32,
    pub feedback: Feedback,
}

impl Default for Game {
    fn default() -> Self {
        Self::new()
    }
}

impl Game {
    pub fn new() -> Self {
        Self {
            screen: Screen::Title,
            index: 0,
            input: String::new(),
            last_input: String::new(),
            score: 0,
            combo: 0,
            best_combo: 0,
            lives: MAX_LIVES,
            hits: 0,
            time_left: 0.0,
            retry: false,
            banner: 0.0,
            feedback: Feedback::None,
        }
    }

    pub fn challenge(&self) -> &'static Challenge {
        &CHALLENGES[self.index.min(CHALLENGES.len() - 1)]
    }

    pub fn multiplier(&self) -> u32 {
        1 + self.combo / 5
    }

    pub fn time_frac(&self) -> f32 {
        (self.time_left / self.challenge().time_limit()).clamp(0.0, 1.0)
    }

    pub fn start(&mut self) -> Vec<Cue> {
        *self = Self {
            screen: Screen::Playing,
            ..Self::new()
        };
        let mut cues = vec![Cue::Started];
        self.load(&mut cues, None, false);
        cues
    }

    fn load(&mut self, cues: &mut Vec<Cue>, prev_level: Option<usize>, after_hit: bool) {
        self.input.clear();
        self.retry = false;
        self.time_left = self.challenge().time_limit();
        if prev_level != Some(self.challenge().level) {
            self.banner = BANNER_SECS;
            cues.push(Cue::LevelUp);
        } else {
            cues.push(Cue::Shown { after_hit });
        }
    }

    fn advance(&mut self, cues: &mut Vec<Cue>, after_hit: bool) {
        let prev = self.challenge().level;
        self.index += 1;
        if self.index >= CHALLENGES.len() {
            self.input.clear();
            self.screen = Screen::Won;
            cues.push(Cue::Won);
            return;
        }
        self.load(cues, Some(prev), after_hit);
    }

    pub fn submit(&mut self) -> Vec<Cue> {
        let mut cues = Vec::new();
        if self.screen != Screen::Playing || self.banner > 0.0 || self.input.trim().is_empty() {
            return cues;
        }
        let ch = self.challenge();
        self.last_input = self.input.clone();
        if ch.accepts(&self.input) {
            if self.retry {
                self.feedback = Feedback::Retyped { lesson: ch.lesson };
                cues.push(Cue::Retyped);
                self.advance(&mut cues, false);
            } else {
                self.combo += 1;
                self.best_combo = self.best_combo.max(self.combo);
                self.hits += 1;
                let frac = self.time_frac();
                let crit = frac >= CRIT_FRAC;
                let base = 100.0 + 100.0 * frac;
                let bonus = if crit { 1.5 } else { 1.0 };
                let points = (base * self.multiplier() as f32 * bonus).round() as u64;
                self.score += points;
                let milestone = self.combo.is_multiple_of(5);
                self.feedback = Feedback::Hit {
                    points,
                    crit,
                    milestone: milestone.then_some(self.combo),
                    lesson: ch.lesson,
                };
                cues.push(Cue::Hit {
                    solved: self.index,
                    crit,
                    milestone,
                });
                self.advance(&mut cues, true);
            }
        } else if self.retry {
            self.input.clear();
            cues.push(Cue::WrongAgain);
        } else {
            self.input.clear();
            self.miss(&mut cues, false);
        }
        cues
    }

    fn miss(&mut self, cues: &mut Vec<Cue>, timeout: bool) {
        let broke = self.combo;
        self.combo = 0;
        self.lives = self.lives.saturating_sub(1);
        self.retry = true;
        self.feedback = Feedback::Miss {
            answer: self.challenge().answer(),
            timeout,
        };
        cues.push(Cue::Miss { broke });
        if self.lives == 0 {
            self.screen = Screen::GameOver;
            cues.push(Cue::GameOver);
        }
    }

    pub fn tick(&mut self, dt: f32) -> Vec<Cue> {
        let mut cues = Vec::new();
        if self.screen != Screen::Playing {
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
        if !self.retry {
            self.time_left -= dt;
            if self.time_left <= 0.0 {
                self.time_left = 0.0;
                self.input.clear();
                self.miss(&mut cues, true);
            }
        }
        cues
    }

    pub fn type_char(&mut self, c: char) {
        if self.screen == Screen::Playing && self.input.chars().count() < 80 {
            self.input.push(c);
        }
    }

    pub fn backspace(&mut self) {
        self.input.pop();
    }

    /// Ctrl+U, igual no bash.
    pub fn clear_line(&mut self) {
        self.input.clear();
    }

    /// Ctrl+W, igual no bash: apaga a palavra antes do cursor.
    pub fn delete_word(&mut self) {
        let trimmed = self.input.trim_end().len();
        self.input.truncate(trimmed);
        while let Some(c) = self.input.chars().last() {
            if c == ' ' {
                break;
            }
            self.input.pop();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn playing() -> Game {
        let mut g = Game::new();
        g.start();
        g.tick(BANNER_SECS + 0.1);
        g
    }

    fn answer(g: &mut Game, text: &str) -> Vec<Cue> {
        g.input = text.to_string();
        g.submit()
    }

    #[test]
    fn start_shows_level_banner_then_challenge() {
        let mut g = Game::new();
        let cues = g.start();
        assert_eq!(cues, vec![Cue::Started, Cue::LevelUp]);
        assert!(g.banner > 0.0);
        assert!(
            answer(&mut g, "echo ola mundo").is_empty(),
            "não vale responder com o banner na tela"
        );
        g.input.clear();
        assert_eq!(
            g.tick(BANNER_SECS + 0.1),
            vec![Cue::Shown { after_hit: false }]
        );
    }

    #[test]
    fn fast_hit_is_crit_and_builds_combo() {
        let mut g = playing();
        let cues = answer(&mut g, "echo ola mundo");
        assert_eq!(
            cues[0],
            Cue::Hit {
                solved: 0,
                crit: true,
                milestone: false
            }
        );
        assert_eq!(cues[1], Cue::Shown { after_hit: true });
        assert_eq!(g.combo, 1);
        assert_eq!(g.index, 1);
        assert_eq!(g.score, 300, "(100 + 100) x1 x1.5");
    }

    #[test]
    fn miss_costs_a_life_and_needs_retype() {
        let mut g = playing();
        answer(&mut g, "echo ola mundo");
        let cues = answer(&mut g, "echo errado");
        assert_eq!(cues, vec![Cue::Miss { broke: 1 }]);
        assert_eq!((g.combo, g.lives, g.retry), (0, 2, true));
        assert_eq!(answer(&mut g, "echo errado de novo"), vec![Cue::WrongAgain]);
        assert_eq!(g.lives, 2, "errar no redigitar não tira vida");
        let score = g.score;
        let cues = answer(&mut g, "echo shell > nota.txt");
        assert_eq!(cues[0], Cue::Retyped);
        assert_eq!(g.score, score, "redigitar não dá ponto");
        assert!(!g.retry);
    }

    #[test]
    fn timeout_is_a_miss() {
        let mut g = playing();
        g.input = "echo ol".into();
        let cues = g.tick(g.challenge().time_limit() + 0.1);
        assert_eq!(cues, vec![Cue::Miss { broke: 0 }]);
        assert!(g.input.is_empty());
        assert!(matches!(g.feedback, Feedback::Miss { timeout: true, .. }));
    }

    #[test]
    fn three_misses_is_game_over() {
        let mut g = playing();
        for _ in 0..3 {
            answer(&mut g, "nada");
            g.retry = false;
        }
        assert_eq!(g.screen, Screen::GameOver);
    }

    #[test]
    fn clearing_everything_wins() {
        let mut g = playing();
        for ch in CHALLENGES {
            g.banner = 0.0;
            answer(&mut g, ch.answers[0]);
        }
        assert_eq!(g.screen, Screen::Won);
        assert_eq!(g.hits as usize, CHALLENGES.len());
        assert_eq!(g.best_combo as usize, CHALLENGES.len());
    }

    #[test]
    fn multiplier_grows_every_five() {
        let mut g = playing();
        g.combo = 4;
        assert_eq!(g.multiplier(), 1);
        g.combo = 5;
        assert_eq!(g.multiplier(), 2);
        g.combo = 12;
        assert_eq!(g.multiplier(), 3);
    }

    #[test]
    fn ctrl_w_deletes_last_word() {
        let mut g = playing();
        g.input = "grep ERRO log.txt  ".into();
        g.delete_word();
        assert_eq!(g.input, "grep ERRO ");
        g.delete_word();
        assert_eq!(g.input, "grep ");
    }
}
