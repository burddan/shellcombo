//! Desenho das telas. Só lê o estado; quem anima é o app.

use std::borrow::Cow;

use ratatui::{
    Frame,
    buffer::Buffer,
    layout::{Constraint, Layout, Margin, Position, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Clear, Paragraph, Wrap},
};

use crate::{
    app::{App, PICK_ROWS},
    bigtext,
    editor::Bind,
    game::{self, Feedback, MAX_LIVES},
    juice::{
        self, BG, BORDER, CYAN, DIM, GREEN, MAGENTA, PANEL, RED, Rgb, TEXT, TRACK, WHITE, YELLOW,
    },
    levels::{self, Challenge, LEVELS, Step},
    vimlevels,
};

pub const MIN_W: u16 = 70;
pub const MIN_H: u16 = 22;

pub struct PlayLayout {
    pub hud: Rect,
    pub combo: Rect,
    pub stats: Rect,
    pub target: Rect,
    pub moves: Rect,
    pub timer: Rect,
    pub input: Rect,
    pub footer: Rect,
}

/// Layout da partida. (dx, dy) é a tremida: tudo anda junto dentro de uma margem.
/// O shell fica no topo, como num terminal de verdade, e o alvo logo embaixo
/// dele: o olho não precisa ficar subindo e descendo.
pub fn layout(area: Rect, dx: i16, dy: i16) -> PlayLayout {
    let inner = Rect {
        x: (area.x as i16 + 2 + dx).max(0) as u16,
        y: (area.y as i16 + 1 + dy).max(0) as u16,
        width: area.width.saturating_sub(4),
        height: area.height.saturating_sub(2),
    };
    let [input, timer, mid, hud, footer] = Layout::vertical([
        Constraint::Length(3),
        Constraint::Length(1),
        Constraint::Min(6),
        Constraint::Length(7),
        Constraint::Length(1),
    ])
    .areas(inner);
    let [target, moves] =
        Layout::horizontal([Constraint::Percentage(60), Constraint::Percentage(40)]).areas(mid);
    let [combo, stats] = Layout::horizontal([Constraint::Length(28), Constraint::Min(10)])
        .areas(hud.inner(Margin::new(1, 1)));
    PlayLayout {
        hud,
        combo,
        stats,
        target,
        moves,
        timer,
        input,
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
    centered(l.target.union(l.moves), 46, 6)
}

pub fn panel_inner(r: Rect) -> Rect {
    r.inner(Margin::new(1, 1))
}

/// Quantas letras da linha cabem depois do `$ `.
pub fn input_room(l: &PlayLayout) -> usize {
    panel_inner(l.input).width.saturating_sub(3) as usize
}

/// Primeira letra visível da linha: rola pra manter o cursor à vista.
pub fn view_start(len: usize, cursor: usize, room: usize) -> usize {
    if len < room {
        0
    } else {
        (cursor + 1).saturating_sub(room)
    }
}

/// Célula (x, y) da letra `i` da linha, com a linha rolada a partir de `view`.
pub fn char_cell(l: &PlayLayout, view: usize, i: usize) -> (f32, f32) {
    let inner = panel_inner(l.input);
    let col = i.saturating_sub(view) as u16;
    ((inner.x + 2 + col) as f32, inner.y as f32)
}

/// Célula da letra `i` do alvo (primeira linha do painel; quebra aproximada).
pub fn target_cell(l: &PlayLayout, i: usize) -> (f32, f32) {
    let inner = panel_inner(l.target);
    let w = inner.width.max(1) as usize;
    (
        (inner.x as usize + i % w) as f32,
        (inner.y as usize + i / w) as f32,
    )
}

/// Faixa de células da linha entre as letras `a` e `b` (pra efeito).
pub fn char_span(l: &PlayLayout, view: usize, a: usize, b: usize) -> Rect {
    let (lo, hi) = (a.min(b), a.max(b).max(a.min(b) + 1));
    let (x0, y) = char_cell(l, view, lo);
    let (x1, _) = char_cell(l, view, hi);
    let inner = panel_inner(l.input);
    Rect::new(x0 as u16, y as u16, (x1 - x0).max(1.0) as u16, 1).intersection(inner)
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

pub(crate) fn span<'a>(text: impl Into<Cow<'a, str>>, c: Rgb) -> Span<'a> {
    Span::styled(text, Style::new().fg(c.color()))
}

pub(crate) fn bold<'a>(text: impl Into<Cow<'a, str>>, c: Rgb) -> Span<'a> {
    Span::styled(
        text,
        Style::new().fg(c.color()).add_modifier(Modifier::BOLD),
    )
}

pub(crate) fn panel(title: impl Into<Cow<'static, str>>, border: Rgb) -> Block<'static> {
    Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(Style::new().fg(border.color()))
        .title(Line::from(span(title, DIM)))
}

/// Barra de tempo com blocos de oitavo: anda suave, não pula de célula em célula.
pub(crate) fn timer_bar(buf: &mut Buffer, area: Rect, frac: f32, color: Rgb) {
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

/// `velocidade  ◀ normal ▶`, com a cor da velocidade; pisca quando muda.
pub(crate) fn speed_line(app: &App, label: &'static str) -> Line<'static> {
    let g = &app.game;
    let colors = [MAGENTA, GREEN, CYAN, TEXT, YELLOW, RED];
    let flash = (1.0 - (app.time - app.speed_flash) / 0.4).clamp(0.0, 1.0);
    let c = colors[g.speed.min(colors.len() - 1)].lerp(WHITE, flash);
    let arrow = |on: bool, s: &'static str| span(s, if on { TEXT } else { TRACK });
    Line::from(vec![
        span(label, DIM),
        arrow(g.speed > 0, "◀ "),
        bold(g.speed_name(), c),
        arrow(g.speed + 1 < game::SPEEDS.len(), " ▶"),
        span("  (← →)", DIM),
    ])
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
    let record = if app.menu >= 2 {
        app.game.vim_record
    } else {
        app.game.record
    };
    // as opções com a mesma largura, pra ficarem alinhadas no centro
    let item = |i: usize, name: &'static str, desc: String| -> Line<'static> {
        let on = app.menu == i;
        Line::from(vec![
            bold(if on && blink { "▶ " } else { "  " }, YELLOW),
            bold(format!("{name:<12}"), if on { YELLOW } else { TEXT }),
            span(format!("{desc:<44}"), if on { TEXT } else { DIM }),
        ])
        .centered()
    };
    let lines = vec![
        Line::from(span(
            "digita os comandos, edita com os atalhos do bash, segura o combo",
            TEXT,
        ))
        .centered(),
        Line::raw(""),
        item(
            0,
            "JOGAR",
            format!(
                "{} níveis · {} desafios · {} vidas",
                LEVELS.len(),
                game::run_length(),
                MAX_LIVES
            ),
        ),
        item(
            1,
            "TREINO",
            "escolhe os golpes · sem vida, sem relógio".into(),
        ),
        item(
            2,
            "VIM",
            format!(
                "neovim de verdade · {} desafios · py rs c sh",
                vimlevels::vim_run_length()
            ),
        ),
        item(
            3,
            "VIM TREINO",
            "níveis e linguagens · sem vida nem relógio".into(),
        ),
        match &app.vim_error {
            Some(e) if t - app.vim_err_at < 5.0 => Line::from(bold(e.clone(), RED)).centered(),
            _ => Line::raw(""),
        },
        speed_line(app, "velocidade  ").centered(),
        Line::from(if record > 0 {
            vec![span("recorde ", DIM), bold(thousands(record), YELLOW)]
        } else {
            vec![]
        })
        .centered(),
        Line::raw(""),
        Line::from(span("↑↓ escolhe · Enter vai · Esc sai", DIM)).centered(),
    ];
    let rect = Rect {
        x: area.x,
        y: y + bigtext::HEIGHT + 2,
        width: area.width,
        height: 11,
    }
    .intersection(area);
    frame.render_widget(Paragraph::new(lines), rect);
}

/// O alvo, colorido pelo quanto a linha já bate: verde o que está certo,
/// amarelo o que falta mudar (edição), sublinhada a próxima letra (digitação).
fn target_line(ch: &Challenge, line: &[char], edit: bool) -> Line<'static> {
    let t: Vec<char> = ch.target.chars().collect();
    let (prefix, suffix) = game::matched(line, ch.target, edit);
    let mid_end = t.len() - suffix;
    let mut spans = Vec::new();
    let seg = |a: usize, b: usize| -> String { t[a..b].iter().collect() };
    spans.push(bold(seg(0, prefix), GREEN));
    if edit {
        if prefix < mid_end {
            spans.push(Span::styled(
                seg(prefix, mid_end),
                Style::new()
                    .fg(YELLOW.color())
                    .add_modifier(Modifier::BOLD | Modifier::UNDERLINED),
            ));
        }
        spans.push(bold(seg(mid_end, t.len()), GREEN));
    } else if prefix < t.len() {
        spans.push(Span::styled(
            seg(prefix, prefix + 1),
            Style::new()
                .fg(WHITE.color())
                .add_modifier(Modifier::BOLD | Modifier::UNDERLINED),
        ));
        spans.push(bold(seg(prefix + 1, t.len()), TEXT));
    }
    Line::from(spans)
}

/// A receita da edição como sequência de golpe: `Ctrl+A → "sudo "`.
fn recipe_line(ch: &Challenge, credited: &[Bind]) -> Line<'static> {
    let mut spans = Vec::new();
    for (i, step) in ch.edit.map(|e| e.steps).unwrap_or(&[]).iter().enumerate() {
        if i > 0 {
            spans.push(span(" → ", DIM));
        }
        match step {
            Step::K(b) if credited.contains(b) => {
                spans.push(bold(format!("✓{}", b.label()), GREEN))
            }
            Step::K(b) => spans.push(bold(b.label(), YELLOW)),
            Step::T(s) => spans.push(span(format!("\"{s}\""), TEXT)),
        }
    }
    Line::from(spans)
}

pub fn playing(frame: &mut Frame, l: &PlayLayout, app: &App) {
    let g = &app.game;
    let combo = juice::combo_color(g.combo, app.time);
    let digits = if g.combo == 0 { DIM } else { combo };
    let current = *g.current();
    let level = &LEVELS[current.level];
    let edit = current.edit.is_some();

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
    let pad = |s: String, w: usize| format!("{s:<w$}");
    let stats = if g.practicing() {
        vec![
            Line::from(vec![
                span("PONTOS   ", DIM),
                bold(thousands(app.shown_score.round() as u64), TEXT),
            ]),
            Line::from(vec![
                span("MODO     ", DIM),
                bold("treino", CYAN),
                span(format!("  {} golpes", g.practice.len()), DIM),
            ]),
            Line::from(vec![
                span("VIDAS    ", DIM),
                bold(pad("∞".into(), 9), RED),
                span("MULT ", DIM),
                bold(format!("x{}", g.multiplier()), digits),
            ]),
            Line::from(vec![
                span("WPM      ", DIM),
                span(pad(g.wpm().to_string(), 9), TEXT),
                span("PREC ", DIM),
                span(format!("{}%", g.accuracy()), TEXT),
            ]),
            Line::from(vec![
                span("ACERTOS  ", DIM),
                span(pad(g.hits.to_string(), 9), TEXT),
                span("ERRO ", DIM),
                span(format!("{}  ", g.misses), TEXT),
                span("PULO ", DIM),
                span(g.skips.to_string(), TEXT),
            ]),
        ]
    } else {
        vec![
            Line::from(vec![
                span("PONTOS   ", DIM),
                bold(thousands(app.shown_score.round() as u64), TEXT),
            ]),
            Line::from(vec![
                span("NÍVEL    ", DIM),
                span(format!("{}/{}  ", current.level + 1, LEVELS.len()), TEXT),
                bold(level.name, CYAN),
            ]),
            Line::from(vec![
                span("VIDAS    ", DIM),
                bold(pad(hearts, 9), RED),
                span("MULT ", DIM),
                bold(format!("x{}", g.multiplier()), digits),
            ]),
            Line::from(vec![
                span("WPM      ", DIM),
                span(pad(g.wpm().to_string(), 9), TEXT),
                span("PREC ", DIM),
                span(format!("{}%", g.accuracy()), TEXT),
            ]),
            Line::from(vec![
                span("RECORDE  ", DIM),
                span(pad(thousands(g.best().max(g.score)), 9), TEXT),
                span("VEL  ", DIM),
                span(g.speed_name(), TEXT),
            ]),
        ]
    };
    frame.render_widget(Paragraph::new(stats), l.stats);

    // alvo, colado embaixo do shell: o texto vem logo na primeira linha
    let number = (g.index + 1).min(g.run.len());
    // no treino a fila não tem fim: só conta
    let count = if g.practicing() {
        format!("#{number}")
    } else {
        format!("{number}/{}", g.run.len())
    };
    let kind = if g.banner > 0.0 {
        Line::from(span(
            if g.practicing() {
                format!(" treino {count} ")
            } else {
                format!(" {count} ")
            },
            DIM,
        ))
    } else if edit {
        Line::from(vec![
            bold(" ✎ EDITA ", YELLOW),
            span(format!("deixa a linha assim · {count} "), DIM),
        ])
    } else {
        Line::from(vec![
            bold(" ▸ DIGITA ", CYAN),
            span(format!("{count} "), DIM),
        ])
    };
    frame.render_widget(
        Block::bordered()
            .border_type(BorderType::Rounded)
            .border_style(Style::new().fg(BORDER.color()))
            .title(kind),
        l.target,
    );
    let target_inner = panel_inner(l.target);
    if g.banner <= 0.0 {
        let mut lines = Vec::new();
        match &app.outgoing {
            // o que acabou de sair fica um instante na tela enquanto se desfaz
            Some(out) => {
                lines.push(Line::from(bold(out.ch.target, out.color)));
            }
            None => {
                lines.push(target_line(&current, g.line.chars(), edit));
                if edit {
                    lines.push(recipe_line(&current, &g.credited));
                }
            }
        }
        lines.push(Line::raw(""));
        let next: Vec<&Challenge> = g.run.iter().skip(g.index + 1).take(2).collect();
        if !next.is_empty() {
            lines.push(Line::from(span("a seguir", Rgb(70, 75, 102))));
            for n in next {
                let mark = if n.edit.is_some() { "✎ " } else { "  " };
                lines.push(Line::from(span(
                    format!("{mark}{}", n.target),
                    Rgb(70, 75, 102),
                )));
            }
        }
        frame.render_widget(
            Paragraph::new(lines).wrap(Wrap { trim: false }),
            target_inner,
        );
    }

    moves_panel(frame, l, app, &current);

    // tempo
    if g.banner > 0.0 || g.paused {
        timer_bar(frame.buffer_mut(), l.timer, 1.0, DIM);
    } else if g.practicing() {
        // treino: cronômetro em vez de relógio correndo contra
        timer_bar(frame.buffer_mut(), l.timer, 1.0, TRACK);
        let label = Line::from(vec![
            bold(format!(" ⏱ {:.1}s ", g.elapsed), CYAN),
            span("sem relógio · Tab pula ", DIM),
        ])
        .centered();
        frame.render_widget(Paragraph::new(label), l.timer);
    } else if !g.timed() {
        timer_bar(frame.buffer_mut(), l.timer, 1.0, TRACK);
        let label = Line::from(span(" ∞ sem tempo ", DIM)).centered();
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

    // o que aconteceu: vai na borda de baixo do shell, perto do olho
    let feedback = match &g.feedback {
        Feedback::None if g.practicing() => {
            Line::from(span("treino: erra à vontade · Tab pula o desafio", DIM))
        }
        Feedback::None => Line::from(span(
            "digita e dá Enter · os atalhos do bash valem combo",
            DIM,
        )),
        Feedback::Hit {
            points,
            crit,
            clean,
            milestone,
            ..
        } => {
            let mut spans = vec![bold(format!("+{}", thousands(*points)), combo)];
            if *crit {
                spans.push(bold("  CRÍTICO!", YELLOW));
            }
            if *clean {
                spans.push(bold("  LIMPO", GREEN));
            }
            if let Some(n) = milestone {
                spans.push(bold(format!("  COMBO x{n}!"), MAGENTA));
            }
            if g.practicing() {
                spans.push(span(format!("  em {:.1}s", g.last_secs), DIM));
            }
            Line::from(spans)
        }
        Feedback::Miss { .. } if g.practicing() => Line::from(vec![
            bold("✗ não é isso", RED),
            span("  a linha voltou: tenta de novo", DIM),
        ]),
        Feedback::Miss { target, timeout } => Line::from(vec![
            bold(
                if *timeout {
                    "✗ tempo esgotado"
                } else {
                    "✗ errou"
                },
                RED,
            ),
            span("  era: ", DIM),
            bold(*target, YELLOW),
        ]),
        Feedback::Skipped { target } => Line::from(vec![
            bold("↷ pulou", TEXT),
            span("  era: ", DIM),
            bold(*target, YELLOW),
        ]),
        Feedback::Reset => Line::from(bold("↺ do começo", TEXT)),
    };

    let mut feedback = feedback;
    feedback.spans.insert(0, Span::raw(" "));
    feedback.spans.push(Span::raw(" "));

    // linha de comando, no topo
    let border = if g.combo == 0 { GREEN } else { combo };
    let input = panel(" shell ", border).title_bottom(feedback);
    let inner = input.inner(l.input);
    frame.render_widget(input, l.input);
    draw_line(frame.buffer_mut(), inner, app, border);

    let help = if g.practicing() {
        "Enter roda · Tab pula · Esc pausa · Ctrl+C sai"
    } else {
        "Enter roda · Esc pausa · Ctrl+C sai"
    };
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
        let mut lines = if g.practicing() {
            vec![
                Line::from(bold("TREINO", MAGENTA)).centered(),
                Line::from(bold(
                    format!(
                        "{} golpes · {} desafios",
                        g.practice.len(),
                        levels::practice_size(&g.practice)
                    ),
                    CYAN,
                ))
                .centered(),
                Line::from(span("sem vida, sem relógio · Tab pula", DIM)).centered(),
            ]
        } else {
            vec![
                Line::from(bold(format!("NÍVEL {}", current.level + 1), MAGENTA)).centered(),
                Line::from(bold(level.name, CYAN)).centered(),
                Line::from(span(level.tagline, DIM)).centered(),
            ]
        };
        if g.banner_life {
            lines.push(Line::from(bold("+1 vida ♥", RED)).centered());
        }
        frame.render_widget(Paragraph::new(lines), inner);
    }

    if g.paused {
        let r = centered(l.target.union(l.moves), 40, 8);
        frame.render_widget(Clear, r);
        let block = Block::bordered()
            .border_type(BorderType::Thick)
            .border_style(Style::new().fg(CYAN.color()))
            .style(Style::new().bg(PANEL.color()));
        let inner = block.inner(r);
        frame.render_widget(block, r);
        let lines = if g.practicing() {
            vec![
                Line::from(bold("PAUSA", CYAN)).centered(),
                Line::raw(""),
                Line::from(span("Enter ou Esc volta", TEXT)).centered(),
                Line::from(span("q termina o treino", DIM)).centered(),
            ]
        } else {
            vec![
                Line::from(bold("PAUSA", CYAN)).centered(),
                Line::raw(""),
                speed_line(app, "").centered(),
                Line::raw(""),
                Line::from(span("Enter ou Esc volta", TEXT)).centered(),
                Line::from(span("q sai pro menu", DIM)).centered(),
            ]
        };
        frame.render_widget(Paragraph::new(lines), inner);
    }
}

/// O `$ ` e a linha: o trecho que não bate com o alvo fica vermelho e o
/// cursor é um bloco piscando em cima da letra.
fn draw_line(buf: &mut Buffer, inner: Rect, app: &App, cursor_color: Rgb) {
    let g = &app.game;
    let chars = g.line.chars();
    let cursor = g.line.cursor();
    let room = inner.width.saturating_sub(3) as usize;
    let view = view_start(chars.len(), cursor, room);
    let (prefix, suffix) = game::matched(chars, g.current().target, g.is_edit());
    let wrong = prefix..chars.len() - suffix;
    buf.set_string(
        inner.x,
        inner.y,
        "$ ",
        Style::new().fg(GREEN.color()).add_modifier(Modifier::BOLD),
    );
    let blink_on = (app.time * 2.5).fract() < 0.6 && g.banner <= 0.0 && !g.paused;
    for col in 0..=room {
        let i = view + col;
        let pos = Position::new(inner.x + 2 + col as u16, inner.y);
        if !inner.contains(pos) {
            break;
        }
        let Some(cell) = buf.cell_mut(pos) else {
            break;
        };
        if let Some(&c) = chars.get(i) {
            cell.set_char(c);
            cell.fg = if wrong.contains(&i) { RED } else { TEXT }.color();
            if wrong.contains(&i) {
                cell.modifier.insert(Modifier::BOLD);
            }
        }
        if i == cursor && blink_on {
            cell.bg = cursor_color.color();
            cell.fg = BG.color();
        }
        if i >= chars.len() && i != cursor {
            break;
        }
    }
}

/// Painel de golpes: os da receita primeiro, acende quando usa.
fn moves_panel(frame: &mut Frame, l: &PlayLayout, app: &App, current: &Challenge) {
    let g = &app.game;
    frame.render_widget(panel(" golpes ", BORDER), l.moves);
    let inner = panel_inner(l.moves);
    let recipe = current.binds();
    let mut order: Vec<Bind> = recipe.clone();
    order.extend(Bind::ALL.iter().filter(|b| !recipe.contains(b)));
    let desc_w = (inner.width as usize).saturating_sub(1 + 7 + 4);
    let lines: Vec<Line> = order
        .iter()
        .map(|&b| {
            let since = app.time - app.bind_flash[b.index()];
            let flash = (1.0 - since / 0.5).clamp(0.0, 1.0);
            let in_recipe = recipe.contains(&b) && g.banner <= 0.0;
            let done = g.credited.contains(&b);
            let (mark, label_c, desc_c) = if done {
                ("✓", GREEN, GREEN.lerp(DIM, 0.4))
            } else if in_recipe {
                ("▶", YELLOW, TEXT)
            } else {
                (" ", TEXT.lerp(DIM, 0.3), DIM)
            };
            let label_c = label_c.lerp(WHITE, flash);
            let desc_c = desc_c.lerp(WHITE, flash * 0.7);
            let desc: String = b.desc().chars().take(desc_w).collect();
            let uses = g.bind_uses[b.index()];
            let count = if uses > 0 {
                format!("{uses:>3}")
            } else {
                "   ".into()
            };
            let fill = desc_w.saturating_sub(desc.chars().count());
            Line::from(vec![
                bold(mark, label_c),
                bold(format!("{:<7}", b.label()), label_c),
                span(format!("{desc}{}", " ".repeat(fill)), desc_c),
                span(format!(" {count}"), DIM),
            ])
        })
        .collect();
    frame.render_widget(Paragraph::new(lines), inner);
}

/// Palavra grande centrada no alto, com gradiente que anda.
pub(crate) fn big_word(frame: &mut Frame, area: Rect, y: u16, word: &str, t: f32) {
    let scale = if bigtext::width(word, 2) + 6 <= area.width {
        2
    } else {
        1
    };
    let x = area.x + area.width.saturating_sub(bigtext::width(word, scale)) / 2;
    bigtext::draw(frame.buffer_mut(), area, x, y, word, scale, |col| {
        let k = (col as f32 * 0.07 - t * 1.6).sin() * 0.5 + 0.5;
        GREEN.lerp(CYAN, k).color()
    });
}

/// Escolha dos golpes do treino: grade de 2 colunas com quantos desafios
/// cada golpe tem.
pub fn practice_setup(frame: &mut Frame, area: Rect, app: &App) {
    const COL_W: u16 = 30;
    const GAP: u16 = 3;
    let g = &app.game;
    let t = app.time;
    let total_h = bigtext::HEIGHT + 1 + PICK_ROWS as u16 + 2 + 4;
    let y = area.y + area.height.saturating_sub(total_h) / 2;
    big_word(frame, area, y, "TREINO", t);

    let grid = centered(
        Rect {
            y: y + bigtext::HEIGHT + 1,
            height: PICK_ROWS as u16 + 2,
            ..area
        },
        COL_W * 2 + GAP + 2,
        PICK_ROWS as u16 + 2,
    );
    frame.render_widget(panel(" golpes do treino ", BORDER), grid);
    let inner = panel_inner(grid);
    let buf = frame.buffer_mut();
    for (i, &b) in Bind::ALL.iter().enumerate() {
        let (row, col) = ((i % PICK_ROWS) as u16, (i / PICK_ROWS) as u16);
        let on = g.practice.contains(&b);
        let here = app.pick == i;
        let flash = (1.0 - (t - app.bind_flash[b.index()]) / 0.5).clamp(0.0, 1.0);
        let (label_c, desc_c) = if on {
            (GREEN, TEXT)
        } else {
            (TEXT.lerp(DIM, 0.5), DIM)
        };
        let line = Line::from(vec![
            bold(if on { "[x] " } else { "[ ] " }, label_c.lerp(WHITE, flash)),
            bold(format!("{:<7} ", b.label()), label_c.lerp(WHITE, flash)),
            span(format!("{:<15}", b.desc()), desc_c),
            span(format!("{:>3}", levels::edits_with(b)), DIM),
        ]);
        let cell =
            Rect::new(inner.x + col * (COL_W + GAP), inner.y + row, COL_W, 1).intersection(inner);
        if here {
            buf.set_style(cell, Style::new().bg(BORDER.color()));
        }
        buf.set_line(cell.x, cell.y, &line, cell.width);
    }

    let n = levels::practice_size(&g.practice);
    let empty_flash = (1.0 - (t - app.empty_flash) / 0.8).clamp(0.0, 1.0);
    let status = if g.practice.is_empty() {
        Line::from(bold(
            "marca pelo menos um golpe",
            YELLOW.lerp(RED, empty_flash),
        ))
    } else {
        Line::from(vec![
            bold(g.practice.len().to_string(), GREEN),
            span(" golpes marcados · ", DIM),
            bold(n.to_string(), GREEN),
            span(" desafios", DIM),
        ])
    };
    let lines = vec![
        status.centered(),
        Line::from(span(
            "↑↓←→ anda · Espaço marca · ou aperta o golpe (Ctrl+T, Alt+D...)",
            DIM,
        ))
        .centered(),
        Line::from(span(
            "a todos · n nenhum · p padrão · Enter treina · Esc volta",
            DIM,
        ))
        .centered(),
    ];
    let rect = Rect {
        y: grid.bottom() + 1,
        height: 3,
        ..area
    }
    .intersection(area);
    frame.render_widget(Paragraph::new(lines), rect);
}

/// Fim do treino: o que acertou, quanto levou e os golpes mais usados.
pub fn summary(frame: &mut Frame, area: Rect, app: &App) {
    let g = &app.game;
    let t = app.time;
    let y = area.y + (area.height / 2).saturating_sub(7);
    big_word(frame, area, y, "TREINO", t);
    let blink = (t * 1.8).fract() < 0.65;
    let avg = if g.hits > 0 {
        format!("{:.1}s", g.hit_secs / g.hits as f32)
    } else {
        "-".into()
    };
    let mut top: Vec<Bind> = Bind::ALL
        .into_iter()
        .filter(|b| g.bind_uses[b.index()] > 0)
        .collect();
    top.sort_by_key(|b| std::cmp::Reverse(g.bind_uses[b.index()]));
    let mut used = vec![span("mais usados  ", DIM)];
    for (i, b) in top.iter().take(4).enumerate() {
        if i > 0 {
            used.push(span(" · ", DIM));
        }
        used.push(bold(b.label(), CYAN));
        used.push(span(format!(" {}", g.bind_uses[b.index()]), TEXT));
    }
    if top.is_empty() {
        used.push(span("nenhum golpe", DIM));
    }
    let lines = vec![
        Line::from(vec![
            span("acertos ", DIM),
            bold(g.hits.to_string(), GREEN),
            span("   erros ", DIM),
            bold(g.misses.to_string(), TEXT),
            span("   pulos ", DIM),
            bold(g.skips.to_string(), TEXT),
        ])
        .centered(),
        Line::from(vec![
            span("média ", DIM),
            bold(avg, TEXT),
            span(" por desafio   combo máximo ", DIM),
            bold(g.best_combo.to_string(), TEXT),
            span("   wpm ", DIM),
            bold(g.wpm().to_string(), TEXT),
            span("   precisão ", DIM),
            bold(format!("{}%", g.accuracy()), TEXT),
        ])
        .centered(),
        Line::from(used).centered(),
        Line::raw(""),
        Line::from(if blink {
            bold("[ Enter ] treinar de novo", YELLOW)
        } else {
            span("", BG)
        })
        .centered(),
        Line::from(span("Tab muda os golpes · Esc menu", DIM)).centered(),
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

pub fn end_screen(frame: &mut Frame, area: Rect, app: &App, won: bool) {
    let word = if won { "ZEROU" } else { "GAME OVER" };
    let scale = if bigtext::width(word, 2) + 6 <= area.width {
        2
    } else {
        1
    };
    let x = area.x + area.width.saturating_sub(bigtext::width(word, scale)) / 2;
    let y = area.y + (area.height / 2).saturating_sub(7);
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
    let binds: u32 = g.bind_uses.iter().sum();
    let record = if g.new_record {
        Line::from(bold(
            "★ NOVO RECORDE ★",
            YELLOW.lerp(WHITE, (t * 6.0).sin() * 0.5 + 0.5),
        ))
    } else {
        Line::from(vec![span("recorde ", DIM), span(thousands(g.record), TEXT)])
    };
    let lines = vec![
        Line::from(vec![
            span("pontos ", DIM),
            bold(thousands(g.score), TEXT),
            span("   combo máximo ", DIM),
            bold(g.best_combo.to_string(), TEXT),
            span("   acertos ", DIM),
            bold(format!("{}/{}", g.hits, g.run.len()), TEXT),
        ])
        .centered(),
        if g.vim_mode() {
            Line::from(vec![
                span("comandos ", DIM),
                bold(g.vim_cmds.to_string(), TEXT),
                span("   no par ", DIM),
                bold(format!("{}/{}", g.pars, g.hits), TEXT),
            ])
            .centered()
        } else {
            Line::from(vec![
                span("wpm ", DIM),
                bold(g.wpm().to_string(), TEXT),
                span("   precisão ", DIM),
                bold(format!("{}%", g.accuracy()), TEXT),
                span("   golpes ", DIM),
                bold(binds.to_string(), TEXT),
            ])
            .centered()
        },
        record.centered(),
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
        height: 6,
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
    fn view_keeps_cursor_visible() {
        assert_eq!(view_start(5, 5, 10), 0);
        assert_eq!(view_start(30, 30, 10), 21);
        assert_eq!(view_start(30, 0, 10), 0);
        let (len, room) = (40, 12);
        for cursor in 0..=len {
            let v = view_start(len, cursor, room);
            assert!(cursor >= v && cursor < v + room, "cursor {cursor} fora");
        }
    }

    #[test]
    fn layout_fits_minimum_terminal() {
        let area = Rect::new(0, 0, MIN_W, MIN_H);
        for (dx, dy) in [(0, 0), (-2, -1), (2, 1)] {
            let l = layout(area, dx, dy);
            for r in [l.hud, l.target, l.moves, l.timer, l.input, l.footer] {
                assert!(area.contains(r.as_position()), "{r:?} fora da tela");
                assert!(
                    r.right() <= area.right() && r.bottom() <= area.bottom(),
                    "{r:?} vaza"
                );
            }
            assert!(l.target.height >= 6);
            assert!(l.input.y < l.target.y, "shell fica em cima do alvo");
            assert!(input_room(&l) >= 50, "comando longo cabe na linha");
        }
    }
}
