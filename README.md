# shellcombo

Jogo arcade de digitação de comandos no terminal. O comando aparece, você digita
igualzinho e dá Enter. Os atalhos do bash (Ctrl+A, Ctrl+U, Alt+B...) são **golpes**:
usar o golpe certo na hora certa soma combo. Começa no `cd -` e termina no `awk`.

## Modos

- **Jogar:** a partida valendo, com níveis, vidas, relógio e recorde.
- **Treino:** você escolhe os golpes e só vêm edições que usam eles. Não tem vida nem
  relógio (só um cronômetro pra você ver quanto levou). Enter errado não custa nada: a
  linha volta como começou e você tenta de novo. **Tab** pula o desafio. A fila não acaba:
  pra sair, Esc e `q`, que mostra o resumo (acertos, erros, pulos, tempo médio, golpes
  mais usados). O treino não mexe no recorde.
- **Vim:** trechos de Python, Rust, C, shell e texto num neovim de verdade. Veja abaixo.

No título, ↑↓ escolhe o modo (`t` vai direto pro treino e `v` pro vim).

### Escolher os golpes do treino

A grade mostra os 18 golpes e quantos desafios cada um tem. Setas andam, Espaço marca,
ou aperte o próprio golpe (Ctrl+T, Alt+D...) pra marcar e desmarcar. `a` marca todos,
`n` nenhum e `p` volta ao padrão. A escolha fica salva em `~/.local/share/shellcombo/treino`.

O padrão são os golpes menos óbvios: Ctrl+B, Ctrl+F, Ctrl+K, Alt+Backspace, Alt+D, Ctrl+Y,
Ctrl+H, Ctrl+D, Ctrl+T, Alt+U, Alt+L e Alt+C.

## Modo vim

O editor de cima é um **neovim de verdade** rodando por baixo (`nvim --embed --clean`):
todo bind funciona igual ao do editor, de `x` e `ciw` a macro, `:g` e `Ctrl+V`. Embaixo
fica o alvo, com o pedaço que ainda falta mudar em amarelo. Deixa o texto igual ao alvo
e volta pro modo normal: acerta sozinho, sem Enter.

- **Receita:** a borda do alvo mostra um jeito de resolver (`ciw → "nome" Esc`). Cada
  comando da receita que você usar vale +1 de combo (uma vez cada).
- **Par (vim golf):** o número de teclas da receita. Resolver com isso ou menos vale ×1.2
  (`PAR`), e com menos ainda, mais ×1.25 (`BIRDIE`). As teclas contam todas, inclusive o
  texto digitado.
- **Esc e Ctrl+C são do vim.** A pausa é `:q` (ou `:wq`, `:x`...): o nvim não fecha, o jogo pausa.
- 10 níveis, 5 desafios de cada por partida (de 12 por nível), 3 vidas. Aqui só o tempo
  tira vida. A velocidade vale igual à da partida normal.
- Níveis: uma letra → inserir → palavras → linha inteira → pula no caractere → objetos
  de texto → contagem e ponto → busca e troca → visual e macro → mestre.
- O nvim sobe sem a sua config (`--clean`), com Tab de 4 espaços (`ts=4 sw=4 et`) e
  autoindent, que é como as receitas foram conferidas. Se o terminal pega o Ctrl+V pra
  colar, o Ctrl+Q faz a mesma coisa.
- Precisa do `nvim` no PATH. O recorde fica em `~/.local/share/shellcombo/recorde-vim`.

## Rodar

```sh
cargo run --release
```

Precisa de terminal com truecolor (Windows Terminal, kitty, Alacritty) e de pelo
menos 70x22.

## Dois tipos de desafio

- **▸ DIGITA:** o comando aparece e você digita igual. A próxima letra fica sublinhada
  e o que você errou fica vermelho na linha.
- **✎ EDITA:** a linha já vem escrita, com o cursor em algum lugar, e você tem que
  deixar ela igual ao alvo. O pedaço que falta mudar fica amarelo, e a receita
  (`Ctrl+A → "sudo "`) mostra os golpes que valem combo.

## Golpes

Todos funcionam como no bash, inclusive o Ctrl+Y colando o que Ctrl+U/K/W/Alt+D apagou.

| golpe | faz |
|---|---|
| Ctrl+A / Ctrl+E | vai pro início / fim da linha |
| Ctrl+B / Ctrl+F | anda uma letra pra trás / frente |
| Alt+B / Alt+F | anda uma palavra pra trás / frente |
| Ctrl+U / Ctrl+K | apaga tudo antes / depois do cursor |
| Ctrl+W | apaga a palavra antes do cursor (até o espaço) |
| Alt+Backspace | apaga a palavra antes do cursor (para na pontuação) |
| Alt+D | apaga a palavra depois do cursor |
| Ctrl+Y | cola o que foi apagado |
| Ctrl+H / Ctrl+D | apaga a letra antes / debaixo do cursor |
| Ctrl+T | troca as duas letras em volta do cursor |
| Alt+U / Alt+L / Alt+C | MAIÚSCULA / minúscula / Capitaliza a palavra |

Setas, Home, End, Backspace e Delete também funcionam, mas não valem combo.
Ctrl+L limpa a tela (só o efeito).

## Regras

- 8 níveis, 75 desafios sorteados por partida (sem repetir), 3 vidas. Passar de nível devolve uma vida.
- Níveis: navegação → arquivos → atalhos → ler e buscar → pipes → sistema → git → mestre.
- **Combo:** +1 por acerto, +1 por golpe da receita numa edição (cada golpe vale uma vez
  por desafio) e +1 quando você conserta um erro de digitação com Ctrl+W, Alt+Backspace ou Ctrl+U.
- **Pontos:** comando mais difícil vale mais (símbolo pesa mais que letra), vezes o bônus de
  velocidade, vezes o multiplicador (sobe 1 a cada 5 de combo).
- **Crítico:** acertar com metade do tempo sobrando vale ×1.5, congela a tela e inverte as cores.
- **Limpo:** acertar sem nenhuma letra errada vale ×1.2.
- **Errou o Enter ou o tempo acabou:** perde uma vida, o combo zera e vem o próximo comando.
- O recorde fica em `~/.local/share/shellcombo/recorde`.

| tecla | fora dos golpes |
|---|---|
| Enter | roda o comando |
| Tab | pula o desafio (só no treino) |
| Esc | pausa (na pausa, `q` volta pro menu, ou termina o treino, e ← → muda a velocidade) |
| Ctrl+C | sai |

## Velocidade

Na tela de título ou na pausa (Esc), **← →** muda a velocidade. Ela muda o tempo de
cada comando e vale pra próxima partida também (fica salva em
`~/.local/share/shellcombo/velocidade`).

| velocidade | tempo | pontos |
|---|---|---|
| sem tempo | o relógio não corre | ×0.25 |
| tartaruga | ×2 | ×0.5 |
| lento | ×1.5 | ×0.75 |
| normal | ×1 | ×1 |
| rápido | ×0.75 | ×1.25 |
| insano | ×0.55 | ×1.5 |

No **sem tempo** ninguém perde por tempo esgotado: só Enter errado tira vida. Também
não tem bônus de rapidez nem crítico.

Mais rápido vale mais ponto, pro recorde continuar justo. Mudar no meio da partida
ajusta o tempo que sobra do comando na mesma proporção.

## Código

| arquivo | o quê |
|---|---|
| `src/main.rs` | loop de 60 fps e leitura das teclas |
| `src/editor.rs` | a linha de comando com os atalhos do readline |
| `src/levels.rs` | níveis, comandos, desafios de edição, treinos de golpe e o sorteio da partida |
| `src/game.rs` | regras: combo, golpes, pontos, vidas, tempo, treino |
| `src/app.rs` | tecla → golpe, e cada evento do jogo vira animação |
| `src/ui.rs` | desenho das telas |
| `src/juice.rs` | cores, partículas em braille, textos que pulam, tremida de tela |
| `src/bigtext.rs` | fonte grande de blocos |
| `src/record.rs` | recorde, velocidade e golpes do treino em disco |
| `src/nvim.rs` | cliente msgpack-RPC do `nvim --embed` |
| `src/vim.rs` | o nvim do modo vim: manda tecla, lê a tela, separa os comandos |
| `src/vimlevels.rs` | níveis e desafios do modo vim |
| `src/vimui.rs` | tela do modo vim: editor, barra de status, alvo |

Pra criar um comando novo, adicione em `commands` do nível em `src/levels.rs`. Pra criar
uma edição, adicione um `ed(início, alvo, receita)` em `edits`: `‸` no início marca o
cursor, e o teste `every_edit_recipe_reaches_its_target` confere que a receita chega no alvo.
Os treinos de golpe ficam em `DRILLS`, como `d(dificuldade, início, alvo, receita)`: a
dificuldade (1 um golpe, 2 dois ou mais, 3 combinação) diz em que níveis da partida ele
pode cair (`drill_tiers`). Todos aparecem no treino.
Pra criar um desafio do modo vim, adicione em `edits` do nível em `src/vimlevels.rs`, como
`py(início, alvo, receita)` (ou `rs`, `c`, `sh`, `txt`). A receita mistura `K("ciw")`
(comando), `C(":s/a/b/")` (linha de comando, já com Enter) e `T("texto")` (digitado no
insert, já com Esc). O teste `every_recipe_reaches_its_target_in_real_nvim` roda cada
receita num nvim de verdade e confere o alvo e os comandos.
Os testes rodam com `cargo test` (os do modo vim pulam se não tiver nvim).
