//! "Juice": o que faz parecer jogo. Cores, partículas em braille, tremida de
//! tela e o gerador aleatório.

use ratatui::{buffer::Buffer, layout::Rect, style::Color};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rgb(pub u8, pub u8, pub u8);

impl Rgb {
    pub fn lerp(self, other: Rgb, t: f32) -> Rgb {
        let t = t.clamp(0.0, 1.0);
        let mix = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * t).round() as u8;
        Rgb(
            mix(self.0, other.0),
            mix(self.1, other.1),
            mix(self.2, other.2),
        )
    }

    pub fn color(self) -> Color {
        Color::Rgb(self.0, self.1, self.2)
    }
}

pub const BG: Rgb = Rgb(12, 13, 22);
pub const PANEL: Rgb = Rgb(24, 26, 42);
pub const BORDER: Rgb = Rgb(58, 62, 92);
pub const TRACK: Rgb = Rgb(38, 40, 60);
pub const TEXT: Rgb = Rgb(222, 226, 240);
pub const DIM: Rgb = Rgb(112, 118, 148);
pub const GREEN: Rgb = Rgb(90, 232, 140);
pub const RED: Rgb = Rgb(255, 84, 104);
pub const YELLOW: Rgb = Rgb(255, 208, 92);
pub const ORANGE: Rgb = Rgb(255, 140, 60);
pub const CYAN: Rgb = Rgb(86, 204, 255);
pub const MAGENTA: Rgb = Rgb(212, 108, 255);
pub const WHITE: Rgb = Rgb(255, 255, 255);

/// Cinza parado, azul no começo, roxo no 10, vermelho no 20; daí pra cima pulsa dourado.
pub fn combo_color(combo: u32, time: f32) -> Rgb {
    const STOPS: [(f32, Rgb); 4] = [
        (0.0, Rgb(110, 118, 150)),
        (1.0, Rgb(80, 175, 255)),
        (10.0, Rgb(185, 95, 255)),
        (20.0, Rgb(255, 70, 115)),
    ];
    let c = combo as f32;
    let mut out = STOPS[STOPS.len() - 1].1;
    for pair in STOPS.windows(2) {
        let ((a, ca), (b, cb)) = (pair[0], pair[1]);
        if c <= b {
            out = ca.lerp(cb, (c - a) / (b - a));
            break;
        }
    }
    if combo >= 20 {
        let pulse = (time * 8.0).sin() * 0.5 + 0.5;
        out = out.lerp(Rgb(255, 210, 90), pulse * 0.5);
    }
    out
}

/// Verde com tempo sobrando, amarelo no meio, vermelho piscando no fim.
pub fn timer_color(frac: f32, time: f32) -> Rgb {
    let c = if frac > 0.5 {
        YELLOW.lerp(GREEN, (frac - 0.5) * 2.0)
    } else {
        RED.lerp(YELLOW, frac * 2.0)
    };
    if frac < 0.25 {
        let pulse = (time * 12.0).sin() * 0.5 + 0.5;
        c.lerp(WHITE, pulse * 0.35)
    } else {
        c
    }
}

/// Arco-íris: `h` de 0 a 1 dá a volta nas cores.
pub fn hue(h: f32) -> Rgb {
    let h = h.rem_euclid(1.0) * 6.0;
    let x = 1.0 - (h % 2.0 - 1.0).abs();
    let (r, g, b) = match h as u32 {
        0 => (1.0, x, 0.0),
        1 => (x, 1.0, 0.0),
        2 => (0.0, 1.0, x),
        3 => (0.0, x, 1.0),
        4 => (x, 0.0, 1.0),
        _ => (1.0, 0.0, x),
    };
    let channel = |v: f32| (80.0 + v * 175.0) as u8;
    Rgb(channel(r), channel(g), channel(b))
}

/// xorshift: pequeno, rápido e bom o bastante pra partícula.
pub struct Rng(u64);

impl Rng {
    pub fn seeded() -> Self {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0x9E37_79B9_7F4A_7C15);
        Self(nanos | 1)
    }

    pub fn from_seed(seed: u64) -> Self {
        Self(seed | 1)
    }

    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }

    /// De 0 a 1.
    pub fn f32(&mut self) -> f32 {
        (self.next_u64() >> 40) as f32 / (1u64 << 24) as f32
    }

    pub fn range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.f32()
    }
}

/// Tremida de tela com "trauma": sobe no erro e cai sozinho. O deslocamento
/// usa trauma², então tremidas fracas quase não aparecem e as fortes chacoalham.
#[derive(Default)]
pub struct Shake {
    trauma: f32,
}

impl Shake {
    pub fn add(&mut self, amount: f32) {
        self.trauma = (self.trauma + amount).min(1.0);
    }

    pub fn update(&mut self, dt: f32) {
        self.trauma = (self.trauma - dt * 2.2).max(0.0);
    }

    /// Até 2 colunas e 1 linha pra cada lado.
    pub fn offset(&self, rng: &mut Rng) -> (i16, i16) {
        if self.trauma <= 0.0 {
            return (0, 0);
        }
        let s = self.trauma * self.trauma;
        let dx = (rng.range(-1.0, 1.0) * 2.0 * s).round() as i16;
        let dy = (rng.range(-1.0, 1.0) * s).round() as i16;
        (dx, dy)
    }
}

/// Uma partícula. Posição e velocidade em "pontos" de braille: cada célula do
/// terminal tem 2 pontos de largura e 4 de altura.
#[derive(Clone, Copy)]
pub struct Particle {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub age: f32,
    pub life: f32,
    pub gravity: f32,
    pub color: Rgb,
}

/// Uma explosão de partículas saindo de uma célula.
pub struct Burst<'a> {
    pub x: f32,
    pub y: f32,
    pub count: usize,
    pub speed: f32,
    pub life: (f32, f32),
    pub gravity: f32,
    /// Empurrão extra pra cima.
    pub up: f32,
    pub colors: &'a [Rgb],
}

const MAX_PARTICLES: usize = 4000;

/// Bit de cada ponto dentro do caractere braille (U+2800), por [coluna][linha].
const BRAILLE: [[u8; 4]; 2] = [[0x01, 0x02, 0x04, 0x40], [0x08, 0x10, 0x20, 0x80]];

#[derive(Default)]
pub struct Particles {
    list: Vec<Particle>,
}

impl Particles {
    pub fn push(&mut self, p: Particle) {
        if self.list.len() < MAX_PARTICLES {
            self.list.push(p);
        }
    }

    pub fn burst(&mut self, rng: &mut Rng, b: &Burst) {
        if b.colors.is_empty() {
            return;
        }
        let (ox, oy) = (b.x * 2.0 + 1.0, b.y * 4.0 + 2.0);
        for i in 0..b.count {
            let angle = rng.range(0.0, std::f32::consts::TAU);
            let speed = b.speed * rng.range(0.25, 1.0);
            self.push(Particle {
                x: ox,
                y: oy,
                vx: angle.cos() * speed,
                vy: angle.sin() * speed * 0.9 - b.up,
                age: 0.0,
                life: rng.range(b.life.0, b.life.1),
                gravity: b.gravity,
                color: b.colors[i % b.colors.len()],
            });
        }
    }

    pub fn clear(&mut self) {
        self.list.clear();
    }

    pub fn update(&mut self, dt: f32) {
        if dt <= 0.0 {
            return;
        }
        let drag = (-1.8 * dt).exp();
        for p in &mut self.list {
            p.age += dt;
            p.vy += p.gravity * dt;
            p.vx *= drag;
            p.vy *= drag;
            p.x += p.vx * dt;
            p.y += p.vy * dt;
        }
        self.list.retain(|p| p.age < p.life);
    }

    /// Junta as partículas de cada célula num caractere braille. Só desenha em
    /// célula vazia e fora de `protect`: as partículas ficam por trás do texto
    /// e não atrapalham a leitura.
    pub fn render(&self, buf: &mut Buffer, area: Rect, protect: &[Rect]) {
        let (w, h) = (area.width as usize, area.height as usize);
        if w == 0 || h == 0 || self.list.is_empty() {
            return;
        }
        let mut cells: Vec<Option<(u8, Rgb, f32)>> = vec![None; w * h];
        for p in &self.list {
            if p.x < 0.0 || p.y < 0.0 {
                continue;
            }
            let (dx, dy) = (p.x as usize, p.y as usize);
            let (cx, cy) = (dx / 2, dy / 4);
            let (Some(lx), Some(ly)) = (
                cx.checked_sub(area.x as usize),
                cy.checked_sub(area.y as usize),
            ) else {
                continue;
            };
            if lx >= w || ly >= h {
                continue;
            }
            let bit = BRAILLE[dx % 2][dy % 4];
            let t = p.age / p.life;
            match &mut cells[ly * w + lx] {
                Some((mask, color, freshest)) => {
                    *mask |= bit;
                    if t < *freshest {
                        *freshest = t;
                        *color = p.color;
                    }
                }
                slot @ None => *slot = Some((bit, p.color, t)),
            }
        }
        for (i, slot) in cells.iter().enumerate() {
            let Some((mask, color, t)) = slot else {
                continue;
            };
            let pos =
                ratatui::layout::Position::new(area.x + (i % w) as u16, area.y + (i / w) as u16);
            if protect.iter().any(|r| r.contains(pos)) {
                continue;
            }
            let Some(cell) = buf.cell_mut(pos) else {
                continue;
            };
            let sym = cell.symbol();
            let empty = sym == " "
                || sym
                    .chars()
                    .next()
                    .is_some_and(|c| ('\u{2800}'..='\u{28FF}').contains(&c));
            if !empty {
                continue;
            }
            let fade = ((t - 0.55) / 0.45).clamp(0.0, 1.0);
            if let Some(ch) = char::from_u32(0x2800 + *mask as u32) {
                cell.set_char(ch);
                cell.fg = color.lerp(BG, fade).color();
            }
        }
    }
}

/// Texto que pula na tela ("CTRL+A!", "+340"), sobe um pouco e some.
pub struct Floater {
    pub text: String,
    pub x: f32,
    pub y: f32,
    pub age: f32,
    pub life: f32,
    pub color: Rgb,
    /// Quantas linhas sobe (negativo: cai) e quantas colunas anda de lado, na vida toda.
    pub rise: f32,
    pub drift: f32,
}

#[derive(Default)]
pub struct Floaters {
    list: Vec<Floater>,
}

impl Floaters {
    /// Solta um texto com o começo em (x, y), em células. Se já tem outro
    /// nascendo ali, empilha em cima pra não sobrepor.
    pub fn spawn(&mut self, text: impl Into<String>, x: f32, y: f32, color: Rgb) {
        let young = self
            .list
            .iter()
            .filter(|f| f.age < 0.25 && f.drift == 0.0)
            .count() as f32;
        self.list.push(Floater {
            text: text.into(),
            x,
            y: y - young,
            age: 0.0,
            life: 0.85,
            color,
            rise: 2.0,
            drift: 0.0,
        });
    }

    /// Texto que pula no lugar, na mesma linha, e anda um pouco pro lado.
    /// Vários seguidos fazem fila em vez de se cobrir. `max_x`: onde a linha acaba.
    pub fn pop(&mut self, text: impl Into<String>, x: f32, y: f32, max_x: f32, color: Rgb) {
        let text = text.into();
        let width = text.chars().count() as f32;
        let x = self
            .list
            .iter()
            .filter(|f| f.age < 0.4 && f.rise == 0.0 && f.y == y)
            .map(|f| f.x + f.drift + f.text.chars().count() as f32 + 2.0)
            .fold(x, f32::max)
            .min(max_x - width - 2.0)
            .max(0.0);
        self.list.push(Floater {
            text,
            x,
            y,
            age: 0.0,
            life: 0.8,
            color,
            rise: 0.0,
            drift: 2.0,
        });
    }

    /// Uma letra arrancada da linha: voa pro lado e cai.
    pub fn debris(&mut self, ch: char, x: f32, y: f32, color: Rgb, rng: &mut Rng) {
        self.list.push(Floater {
            text: ch.to_string(),
            x,
            y,
            age: 0.0,
            life: rng.range(0.35, 0.6),
            color,
            rise: -rng.range(1.0, 2.6),
            drift: rng.range(-4.0, 4.0),
        });
    }

    pub fn update(&mut self, dt: f32) {
        for f in &mut self.list {
            f.age += dt;
        }
        self.list.retain(|f| f.age < f.life);
    }

    pub fn clear(&mut self) {
        self.list.clear();
    }

    #[cfg(test)]
    pub fn len(&self) -> usize {
        self.list.len()
    }

    /// Por cima de tudo: nasce branco, assume a cor e apaga no fim.
    pub fn render(&self, buf: &mut Buffer, area: Rect) {
        for f in &self.list {
            let t = (f.age / f.life).clamp(0.0, 1.0);
            // sai rápido e desacelera: a letra apagada deixa a linha na hora
            let ease = 1.0 - (1.0 - t) * (1.0 - t);
            let y = (f.y - f.rise * ease).round();
            if y < area.y as f32 || y >= area.bottom() as f32 {
                continue;
            }
            let color = if f.age < 0.06 {
                WHITE
            } else {
                f.color.lerp(BG, ((t - 0.6) / 0.4).clamp(0.0, 1.0))
            };
            let x0 = (f.x + f.drift * ease).round() as i32;
            for (x, ch) in (x0..).zip(f.text.chars()) {
                if x < area.x as i32 || x >= area.right() as i32 {
                    continue;
                }
                let pos = ratatui::layout::Position::new(x as u16, y as u16);
                if let Some(cell) = buf.cell_mut(pos) {
                    cell.set_char(ch);
                    cell.fg = color.color();
                    cell.modifier.insert(ratatui::style::Modifier::BOLD);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn floater_rises_and_dies() {
        let area = Rect::new(0, 0, 20, 10);
        let mut fl = Floaters::default();
        fl.spawn("OI", 3.0, 8.0, YELLOW);
        let mut buf = Buffer::empty(area);
        fl.render(&mut buf, area);
        assert_eq!(buf[(3, 8)].symbol(), "O");
        fl.update(0.6);
        let mut buf = Buffer::empty(area);
        fl.render(&mut buf, area);
        assert_ne!(buf[(3, 8)].symbol(), "O", "subiu");
        fl.update(1.0);
        assert_eq!(fl.len(), 0);
    }

    #[test]
    fn combo_color_goes_blue_to_red() {
        assert_eq!(combo_color(1, 0.0), Rgb(80, 175, 255));
        assert_eq!(combo_color(10, 0.0), Rgb(185, 95, 255));
        assert_eq!(
            combo_color(20, 0.0).0,
            Rgb(255, 70, 115).lerp(Rgb(255, 210, 90), 0.25).0
        );
    }

    #[test]
    fn rng_stays_in_range() {
        let mut rng = Rng(42);
        for _ in 0..10_000 {
            let v = rng.range(-3.0, 5.0);
            assert!((-3.0..5.0).contains(&v));
        }
    }

    #[test]
    fn particle_draws_braille_only_on_empty_cells() {
        let area = Rect::new(0, 0, 4, 2);
        let mut buf = Buffer::empty(area);
        buf[(1, 0)].set_char('A');
        let mut ps = Particles::default();
        for (x, y) in [(0.0, 0.0), (1.0, 0.0)] {
            ps.push(Particle {
                x: x * 2.0,
                y: y * 4.0,
                vx: 0.0,
                vy: 0.0,
                age: 0.0,
                life: 1.0,
                gravity: 0.0,
                color: WHITE,
            });
        }
        ps.push(Particle {
            x: 4.0,
            y: 4.0,
            vx: 0.0,
            vy: 0.0,
            age: 0.0,
            life: 1.0,
            gravity: 0.0,
            color: WHITE,
        });
        ps.render(&mut buf, area, &[Rect::new(2, 1, 1, 1)]);
        assert_eq!(buf[(0, 0)].symbol(), "\u{2801}");
        assert_eq!(buf[(1, 0)].symbol(), "A", "texto não é coberto");
        assert_eq!(buf[(2, 1)].symbol(), " ", "área protegida fica limpa");
    }
}
