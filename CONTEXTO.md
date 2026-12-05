# shellcombo — contexto

Jogo de terminal pra treinar comandos de shell/bash com cara de arcade.
Este arquivo é o resumo da conversa que deu origem ao projeto (03/12/2026).

## A ideia

- Um jogo pra treinar comandos do shell e do bash.
- Sessões de palavras/comandos: `cat`, `grep`, `awk`, `echo` e por aí vai.
- Você vai acertando e vai **combando**: o combo sobe a cada acerto seguido.
- Tem que ser o mais "gaming" possível, dentro do próprio terminal.

## Já existe algo assim?

Existe coisa parecida, mas não essa mistura.

**Aprender shell de verdade** (você roda comando pra avançar):

- **OverTheWire Bandit** — o mais famoso; cada fase esconde a senha da próxima, achada com `cat`, `find`, `grep`, `sort`, `uniq`...
- **GameShell** — jogo de missões que roda dentro do terminal, feito pra ensinar shell.
- **Command Line Murders** — mistério de assassinato resolvido com `grep`, `head`, `tail`.
- **Bashcrawl** — RPG de masmorra: salas são pastas, você anda com `cd`, `ls`, `cat`.
- **Terminus** (MIT) — aventura de texto no navegador, bem básica.
- **cmdchallenge.com** — desafios de uma linha, validados num container real.

**Digitação com combo e velocidade** (Monkeytype, keybr): pegada arcade, mas são palavras
soltas e não ensinam o que o comando faz.

**O buraco:** ninguém junta as duas coisas. Aparece um desafio tipo
*"mostra só as linhas com ERRO do log.txt"*, você digita `grep ERRO log.txt` rápido,
acerta e o combo sobe. Fases liberando comandos: `echo` → `cat` → `grep` → `awk` → pipes `|`.
Em PT-BR, menos ainda.

## Stack escolhida: Rust + Ratatui + tachyonfx

| Peça | Papel no jogo |
|---|---|
| **Ratatui** | desenha a tela a 60 fps sem piscar (só redesenha as células que mudaram) |
| **tachyonfx** | efeitos tipo shader: glitch, dissolve, varredura, fade — a palavra "explode" no acerto |
| **crossterm** | lê cada tecla na hora; funciona igual no Windows Terminal e no Linux (navi e nexus) |
| **rodio** | som de verdade: acerto, combo, quebra de combo |

- Sai um executável só, sem nada pra instalar.
- Ponto fraco: Rust é o mais difícil de ler pra mexer na mão; no X230 a primeira compilação leva alguns minutos.

**Plano B (mais simples):** Go + Bubble Tea + Lip Gloss + Harmonica (Charm) — visual bonito,
animação de mola, código mais fácil; mas glitch e partícula têm que ser feitos na mão.

**Descartado:** Python + Textual — ótimo pra painel e formulário, mas fica com cara de app, não de jogo.

## Truques pra parecer jogo (valem em qualquer stack)

- **Meio-bloco `▀▄`** — dobra a resolução vertical, dá pra fazer pixel art.
- **Braille `⣿`** — cada caractere vira 8 "pixels"; partícula de explosão no combo.
- **Screen shake** — no erro, a tela inteira treme 1–2 colunas por alguns quadros.
- **Hit-stop** — no acerto crítico, congela ~50 ms e as cores piscam invertidas.
- **Gradiente truecolor** — o combo vai de azul → roxo → vermelho conforme sobe.
- **O terminal importa** — Windows Terminal no navi; kitty ou Alacritty no nexus; Nerd Font. No cmd antigo fica feio.

Os desafios rodam num **sistema de arquivos falso embutido**, então o jogo funciona igual
no Windows e no Gentoo, e treina o shell dentro do próprio shell.

## Mudança de rumo (04/12/2026)

Ele explicou melhor: **não é pra ensinar o que o comando faz**. É jogo de digitação
de comando, pra pegar mão no terminal:

- O comando aparece na tela (`cd -`, `ls -a`, `cat`, `grep`, `awk`...) e você digita.
- Os atalhos do bash pra mexer na linha (Ctrl+A, Ctrl+U, Ctrl+B, Ctrl+F...) também
  contam: quanto mais você usa, mais combo.
- Comando mais complicado vale mais ponto.
- Vai do iniciante (`cd`, `cd -`, `ls -a`) ao avançado (`cat`, `grep`, `awk`).
- Os efeitos do esqueleto ficaram (ele gostou) e foram reaproveitados.

Por isso saíram os desafios em forma de pergunta, os arquivos falsos e o modo de
redigitar a resposta. O "interpretador de verdade" deixou de fazer sentido.

## Status

Refeito como jogo de digitação (04/12/2026):

- [x] linha com os atalhos do readline (`src/editor.rs`), igual ao bash, com kill ring
- [x] desafio de digitar e desafio de editar (linha pronta + receita de golpes)
- [x] 8 níveis, 75 desafios sorteados por partida, edições a partir do nível 3, sem repetir alvo na partida
- [x] golpe da receita = +1 combo; consertar erro com Ctrl+W/Alt+Backspace/Ctrl+U = +1 combo
- [x] pontos por dificuldade, crítico, limpo, multiplicador
- [x] painel de golpes que acende quando usa, letras apagadas voando, textos que pulam
- [x] WPM, precisão, pausa, recorde salvo em disco
- [x] velocidade escolhível (sem tempo, tartaruga, lento, normal, rápido, insano) no título e na pausa, salva em disco; mais rápido vale mais ponto
- [x] shell no topo da tela e o alvo colado embaixo dele (04/12/2026): digitar olhando pra baixo era estranho. O retorno (+pontos, errou) fica na borda de baixo do shell, os textos que pulam aparecem na própria linha e as faíscas nunca caem na linha do shell nem na do alvo
- [x] modo treino (04/12/2026): ele mandou um print do painel de golpes riscando os que já sabe (Ctrl+A, Ctrl+E, Alt+B, Alt+F, Ctrl+U, Ctrl+W) e pediu "um pratique mode sem penalidade" com BASTANTE comando usando os outros. Treino = só edições com os golpes escolhidos, sem vida, sem relógio (cronômetro), Enter errado volta a linha pro começo pra tentar de novo, Tab pula, fila sem fim, resumo no fim. Vem marcado com os 12 golpes que ele não riscou
- [x] 119 treinos de golpe (`DRILLS` em `src/levels.rs`) com dificuldade 1 a 3: cada golpe não riscado tem de 10 a 17 desafios. Também caem na partida valendo, conforme o `drill_tiers` de cada nível
- [x] modo vim (04/12/2026): ele pediu "um modo estilo vim mode, pra manipular texto com as binds do neovim", com código Python, Rust, C, shell e texto. Em vez de imitar o vim, o jogo roda um `nvim --embed --headless --clean` e conversa por msgpack-RPC (`src/nvim.rs`, sem crate): manda cada tecla com `nvim_input`, pergunta o modo com `nvim_get_mode` (rápida, responde mesmo esperando tecla) e só lê linhas, cursor, seleção e linha de comando quando o nvim não está no meio de um comando (`blocking`), senão a chamada fica presa. Os comandos são separados pelo modo: terminam quando o nvim volta pro normal ou entra no insert (`ciw`, `2dw`, `Vjd`, `:s/a/b/`). 121 desafios em 10 níveis, cada receita conferida num nvim de verdade pelo teste. Combo por comando da receita, par = teclas da receita (vim golf), `:q` vira pausa, recorde separado
- [x] treino vim (05/12/2026): ele pediu "faz um treino sem penalidade pro modo vim tbm". No título, VIM TREINO abre a escolha: níveis numa coluna (número marca, 0 é o 10), linguagens na outra (inicial marca: p r c s t), cada um mostrando quantos desafios traz junto com o que está marcado. Sem vida, sem relógio (cronômetro), fila sem fim embaralhando os níveis marcados, banner só na entrada. Tab no modo normal ou `:pula` pula; `:e!` volta o texto como começou e zera teclas e combo da receita (valendo, `:e!` também volta o texto, mas teclas e relógio continuam, senão virava jeito de ganhar o par de novo). `:q` + `q` dá o resumo com acertos, pulos, recomeços, média, quantos no par e os comandos mais usados. Escolha salva em `treino-vim` ("1 4 | py rs"); treino não mexe no recorde

Do esqueleto ficaram: combo com cor, tremida no erro, partículas em braille, hit-stop
no crítico, banner de nível, título com brasas e vitória com fogos.

**Decisão antiga que continua:** o `fx::explode` do tachyonfx foi descartado. Os blocos
`▓░` que ele joga explodem de novo, em cadeia, e enchem o painel. No lugar dele, o
comando acertado fica verde e se desfaz (`dissolve`), e cada letra solta uma faísca do
sistema de partículas próprio (`src/juice.rs`).

## Próximos passos

- [ ] testar no Windows Terminal e no nexus: Alt+letra e Ctrl+H chegando certo
- [ ] som com rodio
- [ ] modo infinito depois de zerar
- [ ] mais edições: Ctrl+_ (desfazer), Alt+. (último argumento)
- [ ] modo vim: desafio com várias soluções, mostrando a mais curta depois de acertar
- [ ] README de novo quando ele quiser (tirado em 05/12/2026 a pedido dele, quando o
  repositório ficou público)
