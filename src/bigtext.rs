//! Fonte grande de blocos (3x5 pixels; o M tem 5 de largura e o N, 4) pro título e pro combo.

use ratatui::{
    buffer::Buffer,
    layout::{Position, Rect},
    style::Color,
};

pub const HEIGHT: u16 = 5;

fn glyph(c: char) -> [&'static str; 5] {
    match c {
        '0' | 'O' => ["###", "# #", "# #", "# #", "###"],
        '1' => [" # ", "## ", " # ", " # ", "###"],
        '2' => ["###", "  #", "###", "#  ", "###"],
        '3' => ["###", "  #", "###", "  #", "###"],
        '4' => ["# #", "# #", "###", "  #", "  #"],
        '5' | 'S' => ["###", "#  ", "###", "  #", "###"],
        '6' => ["###", "#  ", "###", "# #", "###"],
        '7' => ["###", "  #", "  #", "  #", "  #"],
        '8' => ["###", "# #", "###", "# #", "###"],
        '9' => ["###", "# #", "###", "  #", "###"],
        'x' => ["   ", "# #", " # ", "# #", "   "],
        'A' => ["###", "# #", "###", "# #", "# #"],
        'B' => ["## ", "# #", "## ", "# #", "## "],
        'C' => ["###", "#  ", "#  ", "#  ", "###"],
        'E' => ["###", "#  ", "## ", "#  ", "###"],
        'G' => ["###", "#  ", "# #", "# #", "###"],
        'H' => ["# #", "# #", "###", "# #", "# #"],
        'I' => ["###", " # ", " # ", " # ", "###"],
        'L' => ["#  ", "#  ", "#  ", "#  ", "###"],
        'M' => ["#   #", "## ##", "# # #", "#   #", "#   #"],
        'N' => ["#  #", "## #", "# ##", "#  #", "#  #"],
        'R' => ["## ", "# #", "## ", "# #", "# #"],
        'T' => ["###", " # ", " # ", " # ", " # "],
        'U' => ["# #", "# #", "# #", "# #", "###"],
        'V' => ["# #", "# #", "# #", "# #", " # "],
        'Z' => ["###", "  #", " # ", "#  ", "###"],
        _ => ["  ", "  ", "  ", "  ", "  "],
    }
}

/// Largura em colunas do terminal. `scale` 2 deixa o pixel quadrado.
pub fn width(text: &str, scale: u16) -> u16 {
    let px: u16 = text.chars().map(|c| glyph(c)[0].len() as u16 + 1).sum();
    px.saturating_sub(1) * scale
}

/// Desenha `text` a partir de (x, y) sem sair de `clip`. `color` recebe a
/// coluna relativa ao começo do texto (pra fazer gradiente).
pub fn draw(
    buf: &mut Buffer,
    clip: Rect,
    x: u16,
    y: u16,
    text: &str,
    scale: u16,
    color: impl Fn(u16) -> Color,
) {
    let mut cx = x;
    for ch in text.chars() {
        let g = glyph(ch);
        let w = g[0].len() as u16;
        for (row, line) in g.iter().enumerate() {
            for (col, px) in line.bytes().enumerate() {
                if px != b'#' {
                    continue;
                }
                for s in 0..scale {
                    let pos = Position::new(cx + col as u16 * scale + s, y + row as u16);
                    if !clip.contains(pos) {
                        continue;
                    }
                    if let Some(cell) = buf.cell_mut(pos) {
                        cell.set_char('█');
                        cell.fg = color(pos.x - x);
                    }
                }
            }
        }
        cx += (w + 1) * scale;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn width_counts_spacing() {
        assert_eq!(width("x1", 1), 7);
        assert_eq!(width("x1", 2), 14);
        assert_eq!(width("SHELLCOMBO", 1), 41);
    }

    #[test]
    fn draw_respects_clip() {
        let area = Rect::new(0, 0, 10, 5);
        let mut buf = Buffer::empty(area);
        let clip = Rect::new(0, 0, 2, 5);
        draw(&mut buf, clip, 0, 0, "8", 1, |_| Color::White);
        assert_eq!(buf[(0, 0)].symbol(), "█");
        assert_eq!(buf[(2, 0)].symbol(), " ", "fora do clip fica vazio");
    }
}
