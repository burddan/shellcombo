//! Desenho do modo vim: o editor em cima (números relativos, cor de
//! sintaxe, seleção, barra de status do neovim) e o alvo embaixo, com o
//! que falta mudar em amarelo.

use ratatui::{
    Frame,
    buffer::Buffer,
    layout::{Constraint, Layout, Margin, Position, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Clear, Paragraph},
};

use crate::{
    app::App,
    bigtext,
    game::{Feedback, MAX_LIVES},
    juice::{
        self, BG, BORDER, CYAN, DIM, GREEN, MAGENTA, ORANGE, PANEL, RED, Rgb, TEXT, TRACK, WHITE,
        YELLOW,
    },
    ui::{self, PlayLayout, bold, centered, panel, panel_inner, span, speed_line, thousands},
    vim::{self, Snap, split_keys},
    vimlevels::{LANGS, Lang, VIM_LEVELS, VStep, VimEdit, practice_size},
};

/// Linhas visíveis do trecho (o maior desafio tem 6).
pub const ROWS: u16 = 6;
/// Sinal (1) + número (2) + espaço.
pub const GUTTER: u16 = 4;

/// Layout do modo vim: editor, tempo, alvo, placar, rodapé. No terminal
/// baixo o placar vira uma faixa de duas linhas.
pub fn layout(area: Rect, dx: i16, dy: i16) -> PlayLayout {
    let inner = Rect {
        x: (area.x as i16 + 2 + dx).max(0) as u16,
        y: (area.y as i16 + 1 + dy).max(0) as u16,
        width: area.width.saturating_sub(4),
        height: area.height.saturating_sub(2),
    };
    // em tela larga o código não precisa ir de ponta a ponta
    let w = inner.width.min(104);
    let inner = Rect {
        x: inner.x + (inner.width - w) / 2,
        width: w,
        ..inner
    };
    let [input, timer, target, rest, footer] = Layout::vertical([
        Constraint::Length(ROWS + 2),
        Constraint::Length(1),
        Constraint::Length(ROWS + 2),
        Constraint::Min(2),
        Constraint::Length(1),
    ])
    .areas(inner);
    let tall = rest.height >= 7;
    let hud = if tall {
        Rect { height: 7, ..rest }
    } else {
        rest
    };
    let [combo, stats] = if tall {
        Layout::horizontal([Constraint::Length(28), Constraint::Min(10)])
            .areas(hud.inner(Margin::new(1, 1)))
    } else {
        Layout::horizontal([Constraint::Length(10), Constraint::Min(10)]).areas(hud)
    };
    PlayLayout {
        hud,
        combo,
        stats,
        target,
        // sem painel de golpes: a receita vai na borda do alvo
        moves: target,
        timer,
        input,
        footer,
    }
}

/// Primeira linha e primeira coluna visíveis, pra o cursor ficar à vista.
fn scroll(snap: &Snap, inner: Rect) -> (usize, usize) {
    let h = inner.height.max(1) as usize;
    let w = inner.width.saturating_sub(GUTTER).max(2) as usize;
    let top = (snap.row + 1).saturating_sub(h);
    let left = (snap.col + 2).saturating_sub(w);
    (top, left)
}

/// Célula de tela da letra (linha, coluna) do editor, com a rolagem atual.
pub fn cell(l: &PlayLayout, app: &App, row: usize, col: usize) -> (f32, f32) {
    let inner = panel_inner(l.input);
    let (top, left) = app
        .game
        .vim
        .as_ref()
        .map(|v| scroll(&v.snap, inner))
        .unwrap_or((0, 0));
    (
        (inner.x + GUTTER) as f32 + col.saturating_sub(left) as f32,
        inner.y as f32 + row.saturating_sub(top) as f32,
    )
}

/// Faixa de linhas do editor (pra acender o que mudou).
pub fn rows_rect(l: &PlayLayout, app: &App, from: usize, to: usize) -> Rect {
    let inner = panel_inner(l.input);
    let (_, y0) = cell(l, app, from, 0);
    let (_, y1) = cell(l, app, to.max(from + 1) - 1, 0);
    Rect::new(
        inner.x + GUTTER,
        y0 as u16,
        inner.width.saturating_sub(GUTTER),
        (y1 - y0) as u16 + 1,
    )
    .intersection(inner)
}

/// Célula da letra (linha, coluna) do alvo.
pub fn target_cell(l: &PlayLayout, row: usize, col: usize) -> (f32, f32) {
    let inner = panel_inner(l.target);
    (
        (inner.x + GUTTER) as f32 + col as f32,
        inner.y as f32 + row as f32,
    )
}

const KEYWORDS_PY: &[&str] = &[
    "def", "return", "if", "elif", "else", "for", "while", "in", "import", "from", "as", "class",
    "with", "try", "except", "finally", "None", "True", "False", "and", "or", "not", "pass",
    "lambda", "is", "break", "continue",
];
const KEYWORDS_RS: &[&str] = &[
    "fn", "let", "mut", "pub", "struct", "enum", "impl", "use", "mod", "match", "if", "else",
    "for", "while", "loop", "return", "const", "static", "ref", "self", "Self", "true", "false",
    "as", "where", "trait", "type", "move", "in", "unsafe",
];
const KEYWORDS_C: &[&str] = &[
    "int", "char", "void", "return", "if", "else", "for", "while", "do", "struct", "static",
    "const", "unsigned", "long", "short", "float", "double", "typedef", "sizeof", "break",
    "continue", "switch", "case", "default",
];
const KEYWORDS_SH: &[&str] = &[
    "if", "then", "else", "elif", "fi", "for", "in", "do", "done", "while", "case", "esac",
    "function", "export", "local", "return",
];

/// Cor de cada letra da linha: palavra-chave, texto entre aspas, número,
/// comentário e chamada de função.
pub fn highlight(lang: Lang, line: &str) -> Vec<Rgb> {
    let c: Vec<char> = line.chars().collect();
    let mut out = vec![TEXT; c.len()];
    if lang == Lang::Txt {
        if c.first() == Some(&'-') {
            out[0] = MAGENTA;
        }
        return out;
    }
    let keywords = match lang {
        Lang::Py => KEYWORDS_PY,
        Lang::Rs => KEYWORDS_RS,
        Lang::C => KEYWORDS_C,
        _ => KEYWORDS_SH,
    };
    let hash_comment = matches!(lang, Lang::Py | Lang::Sh);
    let mut i = 0;
    while i < c.len() {
        let ch = c[i];
        let rest_from = |out: &mut Vec<Rgb>, color: Rgb, from: usize| {
            for x in out.iter_mut().skip(from) {
                *x = color;
            }
        };
        if hash_comment && ch == '#' && (i == 0 || c[i - 1] == ' ') {
            rest_from(&mut out, DIM, i);
            break;
        }
        if !hash_comment && ch == '/' && c.get(i + 1) == Some(&'/') {
            rest_from(&mut out, DIM, i);
            break;
        }
        if lang == Lang::C && ch == '#' && i == 0 {
            let end = c.iter().position(|&x| x == ' ').unwrap_or(c.len());
            for x in &mut out[..end] {
                *x = MAGENTA;
            }
            i = end;
            continue;
        }
        let quote = ch == '"' || (ch == '\'' && lang != Lang::Rs);
        if quote {
            let mut j = i + 1;
            while j < c.len() && c[j] != ch {
                j += if c[j] == '\\' { 2 } else { 1 };
            }
            let end = (j + 1).min(c.len());
            for x in &mut out[i..end] {
                *x = GREEN;
            }
            i = end;
            continue;
        }
        if lang == Lang::Sh && ch == '$' {
            let mut j = i + 1;
            while j < c.len() && (c[j].is_alphanumeric() || c[j] == '_') {
                j += 1;
            }
            for x in &mut out[i..j.max(i + 1)] {
                *x = CYAN;
            }
            i = j.max(i + 1);
            continue;
        }
        if ch.is_ascii_digit() {
            let mut j = i;
            while j < c.len() && (c[j].is_ascii_alphanumeric() || c[j] == '.') {
                j += 1;
            }
            for x in &mut out[i..j] {
                *x = ORANGE;
            }
            i = j;
            continue;
        }
        if ch.is_alphabetic() || ch == '_' {
            let mut j = i;
            while j < c.len() && (c[j].is_alphanumeric() || c[j] == '_') {
                j += 1;
            }
            let word: String = c[i..j].iter().collect();
            let color = if keywords.contains(&word.as_str()) {
                MAGENTA
            } else if matches!(c.get(j), Some('(') | Some('!')) {
                CYAN
            } else if lang == Lang::Rs && ch.is_uppercase() {
                YELLOW
            } else {
                TEXT
            };
            for x in &mut out[i..j] {
                *x = color;
            }
            i = j;
            continue;
        }
        i += 1;
    }
    out
}

/// Nome e cor do modo, como na barra do neovim.
fn mode_pill(mode: &str) -> (&'static str, Rgb) {
    match mode {
        m if m.starts_with('i') => ("INSERT", GREEN),
        m if m.starts_with('R') => ("REPLACE", RED),
        "v" => ("VISUAL", MAGENTA),
        "V" => ("V-LINE", MAGENTA),
        "\u{16}" => ("V-BLOCK", MAGENTA),
        m if m.starts_with('c') => ("COMMAND", YELLOW),
        m if m.starts_with("no") => ("O-PENDING", ORANGE),
        _ => ("NORMAL", CYAN),
    }
}

/// O texto no editor: sinal (verde se a linha já bate com o alvo), número
/// relativo, cor de sintaxe, seleção visual e o cursor.
fn draw_editor(buf: &mut Buffer, inner: Rect, snap: &Snap, ed: &VimEdit, cursor: Rgb) {
    let (top, left) = scroll(snap, inner);
    let target = ed.target_lines();
    let text_w = inner.width.saturating_sub(GUTTER) as usize;
    let sel = |r: usize, col: usize| -> bool {
        let Some((vr, vc)) = snap.visual else {
            return false;
        };
        let (r0, r1) = (vr.min(snap.row), vr.max(snap.row));
        if r < r0 || r > r1 {
            return false;
        }
        match snap.mode.as_str() {
            "V" => true,
            "\u{16}" => {
                let (c0, c1) = (vc.min(snap.col), vc.max(snap.col));
                (c0..=c1).contains(&col)
            }
            _ => {
                let (a, b) = if (vr, vc) <= (snap.row, snap.col) {
                    ((vr, vc), (snap.row, snap.col))
                } else {
                    ((snap.row, snap.col), (vr, vc))
                };
                (r, col) >= a && (r, col) <= b
            }
        }
    };
    let in_cmdline = snap.cmdline.is_some();
    let insert = vim::is_insert(&snap.mode);
    for y in 0..inner.height {
        let r = top + y as usize;
        let sy = inner.y + y;
        let Some(line) = snap.lines.get(r) else {
            buf.set_string(inner.x + 1, sy, "~", Style::new().fg(TRACK.color()));
            continue;
        };
        let same = target.get(r) == Some(&line.as_str());
        buf.set_string(
            inner.x,
            sy,
            "▎",
            Style::new().fg(if same { GREEN.lerp(BG, 0.55) } else { YELLOW }.color()),
        );
        let (num, num_style) = if r == snap.row {
            (
                format!("{:<2}", r + 1),
                Style::new().fg(YELLOW.color()).add_modifier(Modifier::BOLD),
            )
        } else {
            (
                format!("{:>2}", r.abs_diff(snap.row)),
                Style::new().fg(DIM.color()),
            )
        };
        buf.set_string(inner.x + 1, sy, num, num_style);
        let chars: Vec<char> = line.chars().collect();
        let colors = highlight(ed.lang, line);
        // uma coluna a mais: o cursor pode ficar depois da última letra
        for k in 0..=text_w {
            let col = left + k;
            let pos = Position::new(inner.x + GUTTER + k as u16, sy);
            if !inner.contains(pos) {
                break;
            }
            let Some(cell) = buf.cell_mut(pos) else { break };
            if let Some(&ch) = chars.get(col) {
                cell.set_char(ch);
                cell.fg = colors[col].color();
            }
            let selected = sel(r, col) && (col < chars.len() || chars.is_empty() && col == 0);
            if selected {
                cell.bg = MAGENTA.lerp(BG, 0.55).color();
            }
            if r == snap.row && col == snap.col && !in_cmdline {
                if insert {
                    // no insert o cursor é uma barra: sublinha a letra
                    cell.bg = GREEN.lerp(BG, 0.45).color();
                    cell.modifier.insert(Modifier::UNDERLINED);
                } else {
                    cell.bg = cursor.color();
                    cell.fg = BG.color();
                }
            }
            if col >= chars.len() && !(r == snap.row && col == snap.col) {
                break;
            }
        }
    }
}

/// O alvo: o que já bate fica verde apagado, o pedaço que falta mudar fica
/// amarelo sublinhado.
fn target_lines(ed: &VimEdit, now: &[String]) -> Vec<Line<'static>> {
    let mut out = Vec::new();
    for (r, t) in ed.target_lines().into_iter().enumerate() {
        let tc: Vec<char> = t.chars().collect();
        let mut spans = vec![span(format!(" {:>2} ", r + 1), TRACK)];
        let cur: Vec<char> = now.get(r).map(|l| l.chars().collect()).unwrap_or_default();
        let ok = GREEN.lerp(BG, 0.25);
        if cur == tc {
            spans.push(span(t.to_string(), ok));
        } else {
            let p = tc.iter().zip(&cur).take_while(|(a, b)| a == b).count();
            let room = tc.len().min(cur.len()) - p;
            let s = tc
                .iter()
                .rev()
                .zip(cur.iter().rev())
                .take(room)
                .take_while(|(a, b)| a == b)
                .count();
            let seg = |a: usize, b: usize| -> String { tc[a..b].iter().collect() };
            spans.push(bold(seg(0, p), ok));
            let mid = seg(p, tc.len() - s);
            spans.push(Span::styled(
                if mid.is_empty() {
                    "◂".to_string()
                } else {
                    mid
                },
                Style::new()
                    .fg(YELLOW.color())
                    .add_modifier(Modifier::BOLD | Modifier::UNDERLINED),
            ));
            spans.push(bold(seg(tc.len() - s, tc.len()), ok));
        }
        out.push(Line::from(spans));
    }
    // linha que sobrou no editor e não existe no alvo
    if now.len() > ed.target_lines().len() {
        out.push(Line::from(vec![
            span("  ✗ ", RED),
            span(
                format!(
                    "apaga {} linha(s) a mais",
                    now.len() - ed.target_lines().len()
                ),
                RED,
            ),
        ]));
    }
    out
}

/// A receita na borda do alvo: `ciw → "nome" Esc`, com ✓ no que já usou.
pub fn recipe_line(ed: &VimEdit, credited: &[String]) -> Line<'static> {
    let mut spans = vec![Span::raw(" ")];
    for (i, step) in ed.steps.iter().enumerate() {
        if i > 0 {
            spans.push(span(" → ", DIM));
        }
        match step {
            VStep::K(s) | VStep::C(s) => {
                let key = match step {
                    VStep::K(_) => split_keys(s).concat(),
                    _ => s.to_string(),
                };
                let enter = if matches!(step, VStep::C(_)) {
                    "⏎"
                } else {
                    ""
                };
                let shown = format!("{}{enter}", vim::pretty(&key));
                if credited.contains(&key) {
                    spans.push(bold(format!("✓{shown}"), GREEN));
                } else {
                    spans.push(bold(shown, YELLOW));
                }
            }
            VStep::T(s) => {
                spans.push(span(format!("\"{}\"", s.replace('\n', "⏎")), TEXT));
                spans.push(span(" Esc", DIM));
            }
        }
    }
    spans.push(Span::raw(" "));
    Line::from(spans)
}

fn hud(frame: &mut Frame, l: &PlayLayout, app: &App) {
    let g = &app.game;
    let combo = juice::combo_color(g.combo, app.time);
    let digits = if g.combo == 0 { DIM } else { combo };
    let level = &VIM_LEVELS[g.current().level.min(VIM_LEVELS.len() - 1)];
    let practicing = g.practicing();
    let hearts: String = if practicing {
        "∞".into()
    } else {
        (0..MAX_LIVES)
            .map(|i| if i < g.lives { "♥ " } else { "♡ " })
            .collect()
    };
    let par = g.current().vim.map(|e| e.par()).unwrap_or(0);
    let keys_c = if g.vim_keys <= par { GREEN } else { ORANGE };
    // no treino a fila mistura os níveis: mostra de qual é o desafio
    let level_label = if practicing {
        "TREINO   "
    } else {
        "NÍVEL    "
    };
    let level_num = if practicing {
        String::new()
    } else {
        format!("{}/{}  ", g.current().level + 1, VIM_LEVELS.len())
    };
    if l.hud.height >= 7 {
        frame.render_widget(panel(" vim ", combo.lerp(BORDER, 0.55)), l.hud);
        bigtext::draw(
            frame.buffer_mut(),
            l.combo,
            l.combo.x + 1,
            l.combo.y,
            &format!("x{}", g.combo),
            2,
            |_| digits.color(),
        );
        let pad = |s: String, w: usize| format!("{s:<w$}");
        let stats = vec![
            Line::from(vec![
                span("PONTOS   ", DIM),
                bold(thousands(app.shown_score.round() as u64), TEXT),
            ]),
            Line::from(vec![
                span(level_label, DIM),
                span(level_num.clone(), TEXT),
                bold(level.name, CYAN),
            ]),
            Line::from(vec![
                span("VIDAS    ", DIM),
                bold(pad(hearts.clone(), 9), RED),
                span("MULT ", DIM),
                bold(format!("x{}", g.multiplier()), digits),
            ]),
            Line::from(vec![
                span("TECLAS   ", DIM),
                bold(pad(format!("{}/{par}", g.vim_keys), 9), keys_c),
                span("PARES ", DIM),
                span(g.pars.to_string(), TEXT),
            ]),
            if practicing {
                Line::from(vec![
                    span("ACERTOS  ", DIM),
                    span(pad(g.hits.to_string(), 9), TEXT),
                    span("PULO ", DIM),
                    span(format!("{}  ", g.skips), TEXT),
                    span(":e! ", DIM),
                    span(g.resets.to_string(), TEXT),
                ])
            } else {
                Line::from(vec![
                    span("RECORDE  ", DIM),
                    span(pad(thousands(g.best().max(g.score)), 9), TEXT),
                    span("VEL  ", DIM),
                    span(g.speed_name(), TEXT),
                ])
            },
        ];
        frame.render_widget(Paragraph::new(stats), l.stats);
    } else {
        // terminal baixo: faixa de duas linhas
        frame.render_widget(
            Paragraph::new(vec![
                Line::from(bold(format!(" x{}", g.combo), digits)),
                Line::from(span(format!(" x{} mult", g.multiplier()), DIM)),
            ]),
            l.combo,
        );
        let tail = if practicing {
            vec![
                span("  ACERTOS ", DIM),
                span(g.hits.to_string(), TEXT),
                span("  PULO ", DIM),
                span(g.skips.to_string(), TEXT),
            ]
        } else {
            vec![
                span("  RECORDE ", DIM),
                span(thousands(g.best().max(g.score)), TEXT),
            ]
        };
        let mut first = vec![
            bold(hearts, RED),
            span(" PONTOS ", DIM),
            bold(thousands(app.shown_score.round() as u64), TEXT),
        ];
        first.extend(tail);
        let lines = vec![
            Line::from(first),
            Line::from(vec![
                span(level_label.trim_end().to_string() + " ", DIM),
                span(level_num, TEXT),
                bold(level.name, CYAN),
                span("  TECLAS ", DIM),
                bold(format!("{}/{par}", g.vim_keys), keys_c),
                span("  PARES ", DIM),
                span(g.pars.to_string(), TEXT),
            ]),
        ];
        frame.render_widget(Paragraph::new(lines), l.stats);
    }
}

fn feedback(app: &App) -> Line<'static> {
    let g = &app.game;
    let combo = juice::combo_color(g.combo, app.time);
    let mut spans = match &g.feedback {
        Feedback::Hit {
            points,
            crit,
            golf,
            milestone,
            ..
        } => {
            let mut s = vec![bold(format!("+{}", thousands(*points)), combo)];
            if let Some((keys, par)) = golf {
                if keys < par {
                    s.push(bold(format!("  BIRDIE -{}", par - keys), MAGENTA));
                } else if keys == par {
                    s.push(bold("  PAR", GREEN));
                } else {
                    s.push(span(format!("  +{} teclas", keys - par), DIM));
                }
            }
            if *crit {
                s.push(bold("  CRÍTICO!", YELLOW));
            }
            if let Some(n) = milestone {
                s.push(bold(format!("  COMBO x{n}!"), MAGENTA));
            }
            if g.practicing() {
                s.push(span(format!("  em {:.1}s", g.last_secs), DIM));
            }
            s
        }
        Feedback::Miss { .. } => vec![bold("✗ tempo esgotado", RED)],
        Feedback::Skipped { .. } => vec![bold("↷ pulou", TEXT)],
        Feedback::Reset => vec![bold("↺ do começo", CYAN)],
        Feedback::None if g.practicing() => {
            vec![span("treino: Tab pula · :e! recomeça", DIM)]
        }
        Feedback::None => vec![span("deixa igual ao alvo", DIM)],
    };
    spans.insert(0, Span::raw(" "));
    spans.push(Span::raw(" "));
    Line::from(spans).right_aligned()
}

/// Barra de status na borda de baixo do editor: modo, arquivo, comando pela
/// metade, gravação; ou a linha de comando aberta; ou o último erro.
fn statusline(app: &App, snap: &Snap, ed: &VimEdit, showcmd: String) -> Line<'static> {
    let (name, color) = mode_pill(&snap.mode);
    let mut spans = vec![Span::styled(
        format!(" {name} "),
        Style::new()
            .bg(color.color())
            .fg(BG.color())
            .add_modifier(Modifier::BOLD),
    )];
    if let Some(cmd) = &snap.cmdline {
        spans.push(Span::raw(" "));
        spans.push(bold(cmd.clone(), TEXT));
        spans.push(Span::styled(" ", Style::new().bg(YELLOW.color())));
        return Line::from(spans);
    }
    spans.push(span(format!(" {} ", ed.lang.file()), DIM));
    if snap
        .lines
        .iter()
        .map(String::as_str)
        .ne(vim::parse_marked(ed.start).0.iter().map(String::as_str))
    {
        spans.push(span("[+] ", DIM));
    }
    if let Some(r) = snap.recording {
        spans.push(bold(format!("gravando @{r} "), MAGENTA));
    }
    let err_age = app.time - app.vim_err_at;
    if err_age < 2.5
        && let Some(err) = app.game.vim.as_ref().and_then(|v| v.error.clone())
    {
        spans.push(bold(
            err,
            RED.lerp(WHITE, (1.0 - err_age * 3.0).clamp(0.0, 0.6)),
        ));
        spans.push(Span::raw(" "));
    } else if !showcmd.is_empty() {
        spans.push(bold(showcmd, YELLOW));
        spans.push(Span::raw(" "));
    } else if let Some((cmd, at)) = &app.last_cmd {
        let fade = ((app.time - at) / 1.2).clamp(0.0, 1.0);
        if fade < 1.0 {
            spans.push(span(vim::pretty(cmd), CYAN.lerp(BG, fade)));
            spans.push(Span::raw(" "));
        }
    }
    Line::from(spans)
}

pub fn playing(frame: &mut Frame, l: &PlayLayout, app: &App) {
    let g = &app.game;
    let current = *g.current();
    let Some(ed) = current.vim else { return };
    let Some(vim) = g.vim.as_ref() else { return };
    let snap = &vim.snap;
    let combo = juice::combo_color(g.combo, app.time);
    let border = if g.combo == 0 { GREEN } else { combo };

    hud(frame, l, app);

    // editor
    let pos = Line::from(span(format!(" {}:{} ", snap.row + 1, snap.col + 1), DIM)).right_aligned();
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(Style::new().fg(border.color()))
        .title(Line::from(vec![
            bold(" ✎ VIM ", border),
            span(format!("{} ", ed.lang.file()), DIM),
        ]))
        .title(feedback(app))
        .title_bottom(statusline(app, snap, ed, vim.showcmd()))
        .title_bottom(pos);
    let inner = block.inner(l.input);
    frame.render_widget(block, l.input);
    if g.banner <= 0.0 {
        let cursor = if snap.blocking { ORANGE } else { CYAN };
        draw_editor(frame.buffer_mut(), inner, snap, ed, cursor);
    }

    // alvo
    let number = (g.index + 1).min(g.run.len());
    // no treino a fila não tem fim: só conta
    let count = if g.practicing() {
        format!("#{number}")
    } else {
        format!("{number}/{}", g.run.len())
    };
    let title = Line::from(vec![
        bold(" ◎ ALVO ", YELLOW),
        span(format!("{} · {count} ", ed.lang.name()), DIM),
    ]);
    let par = Line::from(vec![
        span(" par ", DIM),
        bold(ed.par().to_string(), TEXT),
        span(" · ", DIM),
        bold(
            format!("{} teclas ", g.vim_keys),
            if g.vim_keys <= ed.par() {
                GREEN
            } else {
                ORANGE
            },
        ),
    ])
    .right_aligned();
    let mut block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(Style::new().fg(BORDER.color()))
        .title(title);
    if g.banner <= 0.0 && app.outgoing.is_none() {
        block = block
            .title_bottom(recipe_line(ed, &g.vim_credited))
            .title_bottom(par);
    }
    let target_inner = block.inner(l.target);
    frame.render_widget(block, l.target);
    if g.banner <= 0.0 {
        let lines = match &app.outgoing {
            Some(out) => out
                .ch
                .target
                .split('\n')
                .map(|t| Line::from(vec![span("    ", BG), bold(t.to_string(), out.color)]))
                .collect(),
            None => target_lines(ed, &snap.lines),
        };
        frame.render_widget(Paragraph::new(lines), target_inner);
    }

    // tempo
    if g.banner > 0.0 || g.paused {
        ui::timer_bar(frame.buffer_mut(), l.timer, 1.0, DIM);
    } else if g.practicing() {
        // treino: cronômetro em vez de relógio correndo contra
        ui::timer_bar(frame.buffer_mut(), l.timer, 1.0, TRACK);
        let label = Line::from(vec![
            bold(format!(" ⏱ {:.1}s ", g.elapsed), CYAN),
            span("sem relógio · Tab pula ", DIM),
        ])
        .centered();
        frame.render_widget(Paragraph::new(label), l.timer);
    } else if !g.timed() {
        ui::timer_bar(frame.buffer_mut(), l.timer, 1.0, TRACK);
        frame.render_widget(
            Paragraph::new(Line::from(span(" ∞ sem tempo ", DIM)).centered()),
            l.timer,
        );
    } else {
        let f = g.time_frac();
        ui::timer_bar(
            frame.buffer_mut(),
            l.timer,
            f,
            juice::timer_color(f, app.time),
        );
    }

    let help = if g.practicing() {
        ":q pausa · Tab pula · :e! recomeça · o resto vai pro nvim"
    } else {
        ":q pausa · :e! recomeça · comando da receita vale combo"
    };
    frame.render_widget(
        Paragraph::new(Line::from(span(help, DIM)).centered()),
        l.footer,
    );

    if g.banner > 0.0 {
        let r = ui::banner_rect(l);
        frame.render_widget(Clear, r);
        let block = Block::bordered()
            .border_type(BorderType::Thick)
            .border_style(Style::new().fg(MAGENTA.color()))
            .style(Style::new().bg(PANEL.color()));
        let inner = block.inner(r);
        frame.render_widget(block, r);
        let level = &VIM_LEVELS[current.level];
        let mut lines = if g.practicing() {
            vec![
                Line::from(bold("TREINO VIM", MAGENTA)).centered(),
                Line::from(bold(
                    format!(
                        "{} · {}",
                        many(g.vim_levels.len(), "nível", "níveis"),
                        many(
                            practice_size(&g.vim_levels, &g.vim_langs),
                            "desafio",
                            "desafios"
                        )
                    ),
                    CYAN,
                ))
                .centered(),
                Line::from(span("sem vida, sem relógio · Tab pula", DIM)).centered(),
                Line::from(span(":e! recomeça o desafio", DIM)).centered(),
            ]
        } else {
            vec![
                Line::from(bold(format!("VIM · NÍVEL {}", current.level + 1), MAGENTA)).centered(),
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
        let r = centered(l.input.union(l.target), 40, 9);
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
                Line::from(span("Ctrl+C fecha o jogo", DIM)).centered(),
            ]
        } else {
            vec![
                Line::from(bold("PAUSA", CYAN)).centered(),
                Line::raw(""),
                speed_line(app, "").centered(),
                Line::raw(""),
                Line::from(span("Enter ou Esc volta", TEXT)).centered(),
                Line::from(span("q sai pro menu", DIM)).centered(),
                Line::from(span("Ctrl+C fecha o jogo", DIM)).centered(),
            ]
        };
        frame.render_widget(Paragraph::new(lines), inner);
    }
}

/// "1 nível", "3 níveis".
fn many(n: usize, one: &str, more: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { more })
}

/// Escolha do treino vim: os níveis numa coluna, as linguagens na outra,
/// cada um com quantos desafios traz junto com o que já está marcado.
pub fn practice_setup(frame: &mut Frame, area: Rect, app: &App) {
    const LEFT: u16 = 47;
    const RIGHT: u16 = 16;
    const GAP: u16 = 3;
    let g = &app.game;
    let t = app.time;
    let rows = VIM_LEVELS.len() as u16;
    let total_h = bigtext::HEIGHT + 1 + rows + 2 + 4;
    let y = area.y + area.height.saturating_sub(total_h) / 2;
    ui::big_word(frame, area, y, "TREINO VIM", t);

    let grid = centered(
        Rect {
            y: y + bigtext::HEIGHT + 1,
            height: rows + 2,
            ..area
        },
        LEFT + GAP + RIGHT + 2,
        rows + 2,
    );
    frame.render_widget(panel(" níveis · linguagens ", BORDER), grid);
    let inner = panel_inner(grid);
    // o número de cada um conta com o que está marcado do outro lado
    // (com nada marcado do outro lado, conta tudo)
    let all_levels: Vec<usize> = (0..VIM_LEVELS.len()).collect();
    let levels = if g.vim_levels.is_empty() {
        &all_levels
    } else {
        &g.vim_levels
    };
    let langs = if g.vim_langs.is_empty() {
        &LANGS[..]
    } else {
        &g.vim_langs[..]
    };
    let flash = |i: usize| {
        if app.vim_flash.0 == i {
            (1.0 - (t - app.vim_flash.1) / 0.5).clamp(0.0, 1.0)
        } else {
            0.0
        }
    };
    let colors = |on: bool| {
        if on {
            (GREEN, TEXT)
        } else {
            (TEXT.lerp(DIM, 0.5), DIM)
        }
    };
    let buf = frame.buffer_mut();
    let mut put = |x: u16, row: u16, w: u16, here: bool, line: Line| {
        let cell = Rect::new(x, inner.y + row, w, 1).intersection(inner);
        if here {
            buf.set_style(cell, Style::new().bg(BORDER.color()));
        }
        buf.set_line(cell.x, cell.y, &line, cell.width);
    };
    for (i, lv) in VIM_LEVELS.iter().enumerate() {
        let on = g.vim_levels.contains(&i);
        let (label_c, desc_c) = colors(on);
        let label_c = label_c.lerp(WHITE, flash(i));
        let line = Line::from(vec![
            bold(if on { "[x] " } else { "[ ] " }, label_c),
            span(format!("{} ", (i + 1) % 10), DIM),
            bold(format!("{:<18}", lv.name), label_c),
            span(format!("{:<20}", lv.keys), desc_c),
            span(format!("{:>3}", practice_size(&[i], langs)), DIM),
        ]);
        put(inner.x, i as u16, LEFT, app.vim_pick == i, line);
    }
    let right_x = inner.x + LEFT + GAP;
    for (j, &lang) in LANGS.iter().enumerate() {
        let i = VIM_LEVELS.len() + j;
        let on = g.vim_langs.contains(&lang);
        let (label_c, _) = colors(on);
        let label_c = label_c.lerp(WHITE, flash(i));
        let line = Line::from(vec![
            bold(if on { "[x] " } else { "[ ] " }, label_c),
            bold(format!("{:<8}", lang.name()), label_c),
            span(format!("{:>3}", practice_size(levels, &[lang])), DIM),
        ]);
        put(right_x, j as u16, RIGHT, app.vim_pick == i, line);
    }

    let n = practice_size(&g.vim_levels, &g.vim_langs);
    let empty_flash = (1.0 - (t - app.empty_flash) / 0.8).clamp(0.0, 1.0);
    let status = match &app.vim_error {
        Some(e) if t - app.vim_err_at < 5.0 => Line::from(bold(e.clone(), RED)),
        _ if n == 0 => Line::from(bold(
            "marca pelo menos um nível e uma linguagem",
            YELLOW.lerp(RED, empty_flash),
        )),
        _ => Line::from(bold(
            format!(
                "{} · {} · {}",
                many(g.vim_levels.len(), "nível", "níveis"),
                many(g.vim_langs.len(), "linguagem", "linguagens"),
                many(n, "desafio", "desafios")
            ),
            GREEN,
        )),
    };
    let lines = vec![
        status.centered(),
        Line::from(span(
            "↑↓←→ anda · Espaço marca · número = nível · p r c s t = linguagem",
            DIM,
        ))
        .centered(),
        Line::from(span("a tudo · n nada · Enter treina · Esc volta", DIM)).centered(),
    ];
    let rect = Rect {
        y: grid.bottom() + 1,
        height: 3,
        ..area
    }
    .intersection(area);
    frame.render_widget(Paragraph::new(lines), rect);
}

/// Fim do treino vim: acertos, pulos, recomeços, quanto levou e os
/// comandos mais usados.
pub fn summary(frame: &mut Frame, area: Rect, app: &App) {
    let g = &app.game;
    let t = app.time;
    let y = area.y + (area.height / 2).saturating_sub(7);
    ui::big_word(frame, area, y, "TREINO VIM", t);
    let blink = (t * 1.8).fract() < 0.65;
    let avg = if g.hits > 0 {
        format!("{:.1}s", g.hit_secs / g.hits as f32)
    } else {
        "-".into()
    };
    let mut top: Vec<&(String, u32)> = g.cmd_uses.iter().collect();
    top.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
    let mut used = vec![span("mais usados  ", DIM)];
    for (i, (cmd, n)) in top.iter().take(5).enumerate() {
        if i > 0 {
            used.push(span(" · ", DIM));
        }
        used.push(bold(vim::pretty(cmd), CYAN));
        used.push(span(format!(" {n}"), TEXT));
    }
    if top.is_empty() {
        used.push(span("nenhum comando", DIM));
    }
    let lines = vec![
        Line::from(vec![
            span("acertos ", DIM),
            bold(g.hits.to_string(), GREEN),
            span("   pulos ", DIM),
            bold(g.skips.to_string(), TEXT),
            span("   recomeços ", DIM),
            bold(g.resets.to_string(), TEXT),
        ])
        .centered(),
        Line::from(vec![
            span("média ", DIM),
            bold(avg, TEXT),
            span(" por desafio   no par ", DIM),
            bold(format!("{}/{}", g.pars, g.hits), TEXT),
            span("   combo máximo ", DIM),
            bold(g.best_combo.to_string(), TEXT),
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
        Line::from(span("Tab muda a escolha · Esc menu", DIM)).centered(),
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
    use crate::{ui::MIN_H, ui::MIN_W, vimlevels::all_vim_edits};

    #[test]
    fn layout_fits_minimum_terminal() {
        let area = Rect::new(0, 0, MIN_W, MIN_H);
        let l = layout(area, 0, 0);
        for r in [l.hud, l.target, l.timer, l.input, l.footer] {
            assert!(
                r.right() <= area.right() && r.bottom() <= area.bottom(),
                "{r:?} vaza"
            );
            assert!(r.height > 0, "{r:?} sumiu");
        }
        assert!(l.input.y < l.target.y);
        let room = panel_inner(l.input).width.saturating_sub(GUTTER) as usize;
        for ed in all_vim_edits() {
            for t in ed.target.split('\n') {
                assert!(t.chars().count() < room, "{t:?} não cabe em {room}");
            }
        }
        // terminal alto ganha o placar grande
        let l = layout(Rect::new(0, 0, 100, 32), 0, 0);
        assert_eq!(l.hud.height, 7);
    }

    #[test]
    fn highlight_colors_code() {
        let c = highlight(Lang::Py, "def f(x):  # oi");
        assert_eq!(c[0], MAGENTA, "def é palavra-chave");
        assert_eq!(c[4], CYAN, "f( é chamada");
        assert_eq!(c[12], DIM, "comentário");
        let c = highlight(Lang::C, "printf(\"%d\", 10);");
        assert_eq!(c[0], CYAN);
        assert_eq!(c[7], GREEN);
        assert_eq!(c[13], ORANGE);
        let c = highlight(Lang::Sh, "echo $HOME");
        assert_eq!(c[5], CYAN);
        assert_eq!(highlight(Lang::Txt, "ação").len(), 4);
    }
}
