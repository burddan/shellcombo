# shellcombo

Jogo arcade de terminal pra treinar comandos de shell. Aparece um desafio, você
digita o comando, acerta e o combo sobe.

## Rodar

```sh
cargo run --release
```

Precisa de terminal com truecolor (Windows Terminal, kitty, Alacritty) e de pelo
menos 70x22.

## Controles

| tecla | o que faz |
|---|---|
| Enter | envia o comando |
| Ctrl+U | limpa a linha (igual no bash) |
| Ctrl+W | apaga a última palavra (igual no bash) |
| Esc | volta pro menu; no menu, sai |
| Ctrl+C | sai |

## Regras

- 6 níveis, 19 desafios, 3 vidas.
- Acerto vale 100 + até 100 de bônus por velocidade, vezes o multiplicador (sobe 1 a cada 5 de combo).
- **Crítico:** responder com 60% do tempo sobrando vale ×1.5, congela a tela e inverte as cores.
- **Errou ou o tempo acabou:** perde uma vida, o combo zera, a resposta aparece e você redigita, sem pontos.

## Código

| arquivo | o quê |
|---|---|
| `src/main.rs` | loop de 60 fps e leitura das teclas |
| `src/game.rs` | regras: combo, pontos, vidas, tempo |
| `src/challenges.rs` | desafios, arquivos falsos e comparação dos comandos |
| `src/app.rs` | transforma os eventos do jogo em animação (tachyonfx + partículas) |
| `src/ui.rs` | desenho das telas |
| `src/juice.rs` | cores, partículas em braille, tremida de tela |
| `src/bigtext.rs` | fonte grande de blocos |

Pra criar um desafio novo, adicione uma entrada em `CHALLENGES` em `src/challenges.rs`.
Os testes rodam com `cargo test`.
