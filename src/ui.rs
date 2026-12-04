//! Desenho das telas. Só lê o estado; quem anima é o app.

use std::borrow::Cow;

use ratatui::{
    Frame,
    buffer::Buffer,
    layout::{Constraint, Layout, Margin, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Clear, Paragraph, Wrap},
};

use crate::{
    app::App,
    bigtext,
    challenges::{self, CHALLENGES, LEVELS},
    game::{Feedback, MAX_LIVES},
    juice::{self, BG, BORDER, CYAN, DIM, GREEN, MAGENTA, PANEL, RED, Rgb, TEXT, TRACK, YELLOW},
};

pub const MIN_W: u16 = 70;
pub const MIN_H: u16 = 22;

pub struct PlayLayout {
    pub hud: Rect,
    pub combo: Rect,
    pub stats: Rect,
    pub challenge: Rect,
    pub files: Rect,
    pub timer: Rect,
    pub input: Rect,
    pub feedback: Rect,
    pub footer: Rect,
}

/// Layout da partida. (dx, dy) é a tremida: tudo anda junto dentro de uma margem.
pub fn layout(area: Rect, dx: i16, dy: i16) -> PlayLayout {
    let inner = Rect {
        x: (area.x as i16 + 2 + dx).max(0) as u16,
        y: (area.y as i16 + 1 + dy).max(0) as u16,
        width: area.width.saturating_sub(4),
        height: area.height.saturating_sub(2),
    };
    let [hud, mid, timer, input, feedback, footer] = Layout::vertical([
        Constraint::Length(7),
        Constraint::Min(6),
        Constraint::Length(1),
        Constraint::Length(3),
        Constraint::Length(1),
        Constraint::Length(1),
    ])
    .areas(inner);
    let [challenge, files] =
        Layout::horizontal([Constraint::Percentage(58), Constraint::Percentage(42)]).areas(mid);
    let [combo, stats] = Layout::horizontal([Constraint::Length(28), Constraint::Min(10)])
        .areas(hud.inner(Margin::new(1, 1)));
    PlayLayout {
        hud,
        combo,
        stats,
        challenge,
        files,
        timer,
        input,
        feedback,
        footer,
    }
}

pub fn centered(area: Rect, w: u16, h: u16) -> Rect {
    let (w, h) = (w.min(area.width), h.min(area.height));
    Rect {
        x: area.x + (area.width - w) / 2,
        y: area.y + (area.height - h) / 2,
        width: w,
        height: h,
    }
}

pub fn banner_rect(l: &PlayLayout) -> Rect {
    centered(l.challenge.union(l.files), 46, 5)
}

pub fn panel_inner(r: Rect) -> Rect {
    r.inner(Margin::new(1, 1))
}

/// O fim do que foi digitado, cortado pra caber na caixa.
pub fn visible_input(input: &str, inner: Rect) -> &str {
    let avail = inner.width.saturating_sub(3) as usize;
    let skip = input.chars().count().saturating_sub(avail);
    match input.char_indices().nth(skip) {
        Some((i, _)) => &input[i..],
        None if skip == 0 => input,
        None => "",
    }
}

/// Célula logo depois do texto digitado (onde fica o cursor).
pub fn cursor_cell(l: &PlayLayout, input: &str) -> (f32, f32) {
    let inner = panel_inner(l.input);
    let shown = visible_input(input, inner).chars().count() as u16;
    ((inner.x + 2 + shown) as f32, inner.y as f32)
}

pub fn thousands(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push('.');
        }
        out.push(c);
    }
    out
}

fn span<'a>(text: impl Into<Cow<'a, str>>, c: Rgb) -> Span<'a> {
    Span::styled(text, Style::new().fg(c.color()))
}

fn bold<'a>(text: impl Into<Cow<'a, str>>, c: Rgb) -> Span<'a> {
    Span::styled(
        text,
        Style::new().fg(c.color()).add_modifier(Modifier::BOLD),
    )
}

fn panel(title: impl Into<Cow<'static, str>>, border: Rgb) -> Block<'static> {
    Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(Style::new().fg(border.color()))
        .title(Line::from(span(title, DIM)))
}

/// Barra de tempo com blocos de oitavo: anda suave, não pula de célula em célula.
fn timer_bar(buf: &mut Buffer, area: Rect, frac: f32, color: Rgb) {
    const EIGHTHS: [char; 8] = [' ', '▏', '▎', '▍', '▌', '▋', '▊', '▉'];
    let total = area.width as f32 * frac.clamp(0.0, 1.0);
    let full = total.floor() as u16;
    let rest = ((total - full as f32) * 8.0) as usize;
    for i in 0..area.width {
        let Some(cell) = buf.cell_mut((area.x + i, area.y)) else {
            continue;
        };
        if i < full {
            cell.set_char('█').fg = color.color();
        } else if i == full && rest > 0 {
            cell.set_char(EIGHTHS[rest]).fg = color.color();
        } else {
            cell.set_char('─').fg = TRACK.color();
        }
    }
}

pub fn too_small(frame: &mut Frame, area: Rect) {
    let msg = format!(
        "aumenta o terminal: mínimo {MIN_W}x{MIN_H} (agora {}x{})",
        area.width, area.height
    );
    let rect = centered(area, area.width, 1);
    frame.render_widget(
        Paragraph::new(Line::from(span(msg, YELLOW)).centered()),
        rect,
    );
}

pub fn title(frame: &mut Frame, area: Rect, app: &App) {
    let word = "SHELLCOMBO";
    let scale = if bigtext::width(word, 2) + 6 <= area.width {
        2
    } else {
        1
    };
    let x = area.x + area.width.saturating_sub(bigtext::width(word, scale)) / 2;
    let y = area.y + (area.height / 2).saturating_sub(7);
    let t = app.time;
    bigtext::draw(frame.buffer_mut(), area, x, y, word, scale, |col| {
        let k = (col as f32 * 0.07 - t * 1.6).sin() * 0.5 + 0.5;
        CYAN.lerp(MAGENTA, k).color()
    });
    let blink = (t * 1.8).fract() < 0.65;
    let lines = vec![
        Line::from(span("o shell no modo arcade", TEXT)).centered(),
        Line::raw(""),
        Line::from(span(
            format!(
                "{} níveis · {} desafios · {} vidas",
                LEVELS.len(),
                CHALLENGES.len(),
                MAX_LIVES
            ),
            DIM,
        ))
        .centered(),
        Line::raw(""),
        Line::from(if blink {
            bold("[ Enter ] começar", YELLOW)
        } else {
            span("", DIM)
        })
        .centered(),
        Line::from(span("Esc sai", DIM)).centered(),
    ];
    let rect = Rect {
        x: area.x,
        y: y + bigtext::HEIGHT + 2,
        width: area.width,
        height: 6,
    }
    .intersection(area);
    frame.render_widget(Paragraph::new(lines), rect);
}

pub fn playing(frame: &mut Frame, l: &PlayLayout, app: &App) {
    let g = &app.game;
    let combo = juice::combo_color(g.combo, app.time);
    let digits = if g.combo == 0 { DIM } else { combo };
    let current = g.challenge();
    let level = &LEVELS[current.level];
    // Logo depois de um acerto, o desafio velho fica na tela enquanto explode.
    let shown = app.outgoing.map(|(i, _)| &CHALLENGES[i]).unwrap_or(current);

    // placar
    frame.render_widget(panel(" shellcombo ", combo.lerp(BORDER, 0.55)), l.hud);
    bigtext::draw(
        frame.buffer_mut(),
        l.combo,
        l.combo.x + 1,
        l.combo.y,
        &format!("x{}", g.combo),
        2,
        |_| digits.color(),
    );
    let hearts: String = (0..MAX_LIVES)
        .map(|i| if i < g.lives { "♥ " } else { "♡ " })
        .collect();
    let stats = vec![
        Line::from(vec![
            span("PONTOS   ", DIM),
            bold(thousands(app.shown_score.round() as u64), TEXT),
        ]),
        Line::from(vec![
            span("NÍVEL    ", DIM),
            span(format!("{}/{}  ", current.level + 1, LEVELS.len()), TEXT),
            bold(level.name, CYAN),
        ]),
        Line::from(vec![span("VIDAS    ", DIM), bold(hearts, RED)]),
        Line::from(vec![
            span("MULT     ", DIM),
            bold(format!("x{}", g.multiplier()), digits),
        ]),
        Line::from(vec![
            span("RECORDE  ", DIM),
            span(format!("combo {}", g.best_combo), TEXT),
        ]),
    ];
    frame.render_widget(Paragraph::new(stats), l.stats);

    // desafio e arquivos
    let number = (g.index + 1).min(CHALLENGES.len());
    frame.render_widget(
        panel(format!(" desafio {number}/{} ", CHALLENGES.len()), BORDER),
        l.challenge,
    );
    frame.render_widget(panel(" arquivos ", BORDER), l.files);
    if g.banner <= 0.0 {
        let mut lines = vec![Line::from(bold(shown.prompt, TEXT))];
        if g.retry && app.outgoing.is_none() {
            lines.push(Line::raw(""));
            lines.push(Line::from(vec![
                span("resposta  ", DIM),
                bold(shown.answer(), YELLOW),
            ]));
        }
        frame.render_widget(
            Paragraph::new(lines).wrap(Wrap { trim: true }),
            panel_inner(l.challenge),
        );

        let mut files = Vec::new();
        for name in shown.files {
            files.push(Line::from(vec![span("▍", CYAN), bold(*name, CYAN)]));
            files.extend(
                challenges::file(name)
                    .lines()
                    .map(|row| Line::from(span(format!("  {row}"), DIM))),
            );
        }
        if files.is_empty() {
            files.push(Line::from(span("(nenhum arquivo)", DIM)));
        }
        frame.render_widget(Paragraph::new(files), panel_inner(l.files));
    }

    // tempo
    if g.banner > 0.0 {
        timer_bar(frame.buffer_mut(), l.timer, 1.0, DIM);
    } else if g.retry {
        timer_bar(frame.buffer_mut(), l.timer, 0.0, DIM);
        let label = Line::from(span(" sem tempo · sem pontos nesse ", DIM)).centered();
        frame.render_widget(Paragraph::new(label), l.timer);
    } else {
        let f = g.time_frac();
        timer_bar(
            frame.buffer_mut(),
            l.timer,
            f,
            juice::timer_color(f, app.time),
        );
    }

    // linha de comando
    let border = if g.retry {
        YELLOW
    } else if g.combo == 0 {
        GREEN
    } else {
        combo
    };
    let input = panel(" shell ", border);
    let inner = input.inner(l.input);
    frame.render_widget(input, l.input);
    let mut spans = vec![
        bold("$ ", GREEN),
        span(visible_input(&g.input, inner), TEXT),
    ];
    if (app.time * 2.5).fract() < 0.6 {
        spans.push(span("▌", border));
    }
    frame.render_widget(Paragraph::new(Line::from(spans)), inner);

    // o que aconteceu
    let feedback = match &g.feedback {
        Feedback::None => Line::from(span("digita o comando e aperta Enter", DIM)),
        Feedback::Hit {
            points,
            crit,
            milestone,
            lesson,
        } => {
            let mut spans = vec![bold(format!("+{}", thousands(*points)), combo)];
            if *crit {
                spans.push(bold("  CRÍTICO!", YELLOW));
            }
            if let Some(n) = milestone {
                spans.push(bold(format!("  COMBO x{n}!"), MAGENTA));
            }
            spans.push(span(format!("   {lesson}"), DIM));
            Line::from(spans)
        }
        Feedback::Miss { answer, timeout } => Line::from(vec![
            bold(
                if *timeout {
                    "✗ tempo esgotado"
                } else {
                    "✗ errou"
                },
                RED,
            ),
            span("  era: ", DIM),
            bold(*answer, YELLOW),
            span("  · digita ela pra seguir", DIM),
        ]),
        Feedback::Retyped { lesson } => Line::from(vec![
            bold("✓ isso", GREEN),
            span(format!("   {lesson}"), DIM),
        ]),
    };
    frame.render_widget(Paragraph::new(feedback), l.feedback);

    let help = "Enter envia · Ctrl+U limpa · Ctrl+W apaga palavra · Esc menu";
    frame.render_widget(
        Paragraph::new(Line::from(span(help, DIM)).centered()),
        l.footer,
    );

    // banner de nível por cima de tudo
    if g.banner > 0.0 {
        let r = banner_rect(l);
        frame.render_widget(Clear, r);
        let block = Block::bordered()
            .border_type(BorderType::Thick)
            .border_style(Style::new().fg(MAGENTA.color()))
            .style(Style::new().bg(PANEL.color()));
        let inner = block.inner(r);
        frame.render_widget(block, r);
        let lines = vec![
            Line::from(bold(format!("NÍVEL {}", current.level + 1), MAGENTA)).centered(),
            Line::from(bold(level.name, CYAN)).centered(),
            Line::from(span(level.tagline, DIM)).centered(),
        ];
        frame.render_widget(Paragraph::new(lines), inner);
    }
}

pub fn end_screen(frame: &mut Frame, area: Rect, app: &App, won: bool) {
    let word = if won { "ZEROU" } else { "GAME OVER" };
    let scale = if bigtext::width(word, 2) + 6 <= area.width {
        2
    } else {
        1
    };
    let x = area.x + area.width.saturating_sub(bigtext::width(word, scale)) / 2;
    let y = area.y + (area.height / 2).saturating_sub(6);
    let t = app.time;
    bigtext::draw(frame.buffer_mut(), area, x, y, word, scale, |col| {
        if won {
            juice::hue(col as f32 * 0.02 - t * 0.4).color()
        } else {
            let k = (col as f32 * 0.1 + t * 2.0).sin() * 0.5 + 0.5;
            RED.lerp(Rgb(120, 20, 40), k).color()
        }
    });
    let g = &app.game;
    let blink = (t * 1.8).fract() < 0.65;
    let lines = vec![
        Line::from(vec![
            span("pontos ", DIM),
            bold(thousands(g.score), TEXT),
            span("   combo máximo ", DIM),
            bold(g.best_combo.to_string(), TEXT),
            span("   acertos ", DIM),
            bold(format!("{}/{}", g.hits, CHALLENGES.len()), TEXT),
        ])
        .centered(),
        Line::raw(""),
        Line::from(if blink {
            bold("[ Enter ] de novo", YELLOW)
        } else {
            span("", BG)
        })
        .centered(),
        Line::from(span("Esc menu", DIM)).centered(),
    ];
    let rect = Rect {
        x: area.x,
        y: y + bigtext::HEIGHT + 2,
        width: area.width,
        height: 4,
    }
    .intersection(area);
    frame.render_widget(Paragraph::new(lines), rect);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thousands_uses_dots() {
        assert_eq!(thousands(0), "0");
        assert_eq!(thousands(999), "999");
        assert_eq!(thousands(1250), "1.250");
        assert_eq!(thousands(1234567), "1.234.567");
    }

    #[test]
    fn long_input_shows_the_end() {
        let inner = Rect::new(0, 0, 10, 1);
        assert_eq!(visible_input("cat log.txt", inner), "log.txt");
        assert_eq!(visible_input("cat", inner), "cat");
        assert_eq!(visible_input("", inner), "");
    }

    #[test]
    fn layout_fits_minimum_terminal() {
        let area = Rect::new(0, 0, MIN_W, MIN_H);
        for (dx, dy) in [(0, 0), (-2, -1), (2, 1)] {
            let l = layout(area, dx, dy);
            for r in [
                l.hud,
                l.challenge,
                l.files,
                l.timer,
                l.input,
                l.feedback,
                l.footer,
            ] {
                assert!(area.contains(r.as_position()), "{r:?} fora da tela");
                assert!(
                    r.right() <= area.right() && r.bottom() <= area.bottom(),
                    "{r:?} vaza"
                );
            }
            assert!(l.challenge.height >= 6);
        }
    }
}
