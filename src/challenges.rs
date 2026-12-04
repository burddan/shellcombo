//! Os desafios do jogo e os arquivos falsos que eles mostram.

pub struct Level {
    pub name: &'static str,
    pub tagline: &'static str,
}

pub struct Challenge {
    pub level: usize,
    pub prompt: &'static str,
    pub files: &'static [&'static str],
    /// A primeira é a que aparece quando você erra.
    pub answers: &'static [&'static str],
    pub lesson: &'static str,
}

pub const LEVELS: &[Level] = &[
    Level {
        name: "echo",
        tagline: "escrever coisas",
    },
    Level {
        name: "cat",
        tagline: "ler arquivos",
    },
    Level {
        name: "grep",
        tagline: "filtrar linhas",
    },
    Level {
        name: "head · tail · wc",
        tagline: "pedaços e contagem",
    },
    Level {
        name: "awk",
        tagline: "colunas",
    },
    Level {
        name: "pipes |",
        tagline: "juntar tudo",
    },
];

pub const FILES: &[(&str, &str)] = &[
    (
        "log.txt",
        "INFO servidor iniciado\nINFO conexao aceita\nERRO disco cheio\nINFO backup ok\nERRO falha no login\nerro de rede\nINFO tudo certo",
    ),
    ("notas.txt", "bruno 6\nana 8\ndiego 5\ncarla 9"),
    ("frutas.txt", "maca\nbanana\nuva"),
    ("legumes.txt", "cenoura\nbatata"),
    ("nota.txt", "rascunho"),
];

pub const CHALLENGES: &[Challenge] = &[
    // echo
    Challenge {
        level: 0,
        prompt: "Escreve na tela: ola mundo",
        files: &[],
        answers: &["echo ola mundo"],
        lesson: "echo imprime o texto que vem depois dele",
    },
    Challenge {
        level: 0,
        prompt: "Grava a palavra shell em nota.txt, apagando o que tinha lá",
        files: &["nota.txt"],
        answers: &["echo shell > nota.txt"],
        lesson: "> joga a saída num arquivo e sobrescreve",
    },
    Challenge {
        level: 0,
        prompt: "Acrescenta a palavra combo no fim de nota.txt, sem apagar nada",
        files: &["nota.txt"],
        answers: &["echo combo >> nota.txt"],
        lesson: ">> acrescenta no fim do arquivo",
    },
    // cat
    Challenge {
        level: 1,
        prompt: "Mostra tudo que tem em log.txt",
        files: &["log.txt"],
        answers: &["cat log.txt"],
        lesson: "cat despeja o arquivo inteiro na tela",
    },
    Challenge {
        level: 1,
        prompt: "Mostra frutas.txt e legumes.txt juntos, um depois do outro",
        files: &["frutas.txt", "legumes.txt"],
        answers: &["cat frutas.txt legumes.txt"],
        lesson: "cat vem de concatenar: junta vários arquivos",
    },
    Challenge {
        level: 1,
        prompt: "Mostra log.txt com o número de cada linha",
        files: &["log.txt"],
        answers: &["cat -n log.txt"],
        lesson: "-n numera as linhas",
    },
    // grep
    Challenge {
        level: 2,
        prompt: "Mostra só as linhas de log.txt que têm ERRO",
        files: &["log.txt"],
        answers: &["grep ERRO log.txt"],
        lesson: "grep mostra só as linhas que contêm o padrão",
    },
    Challenge {
        level: 2,
        prompt: "Agora pega erro escrito de qualquer jeito: ERRO, erro, Erro...",
        files: &["log.txt"],
        answers: &["grep -i erro log.txt", "grep -i ERRO log.txt"],
        lesson: "-i ignora maiúscula e minúscula",
    },
    Challenge {
        level: 2,
        prompt: "Conta quantas linhas de log.txt têm ERRO, só com grep",
        files: &["log.txt"],
        answers: &["grep -c ERRO log.txt"],
        lesson: "-c conta as linhas em vez de mostrar",
    },
    Challenge {
        level: 2,
        prompt: "Mostra as linhas de log.txt que NÃO têm INFO",
        files: &["log.txt"],
        answers: &["grep -v INFO log.txt"],
        lesson: "-v inverte: mostra o que não bate",
    },
    // head, tail, wc
    Challenge {
        level: 3,
        prompt: "Mostra só as 3 primeiras linhas de log.txt",
        files: &["log.txt"],
        answers: &["head -n 3 log.txt", "head -n3 log.txt", "head -3 log.txt"],
        lesson: "head pega o começo; -n diz quantas linhas",
    },
    Challenge {
        level: 3,
        prompt: "Mostra só a última linha de log.txt",
        files: &["log.txt"],
        answers: &["tail -n 1 log.txt", "tail -n1 log.txt", "tail -1 log.txt"],
        lesson: "tail pega o fim do arquivo",
    },
    Challenge {
        level: 3,
        prompt: "Conta quantas linhas log.txt tem",
        files: &["log.txt"],
        answers: &["wc -l log.txt"],
        lesson: "wc conta coisas; -l conta linhas",
    },
    // awk
    Challenge {
        level: 4,
        prompt: "Imprime só a primeira coluna de notas.txt (os nomes)",
        files: &["notas.txt"],
        answers: &["awk '{print $1}' notas.txt"],
        lesson: "awk quebra cada linha em colunas: $1, $2, ...",
    },
    Challenge {
        level: 4,
        prompt: "Imprime só a segunda coluna de notas.txt (as notas)",
        files: &["notas.txt"],
        answers: &["awk '{print $2}' notas.txt"],
        lesson: "$2 é a segunda coluna",
    },
    Challenge {
        level: 4,
        prompt: "Imprime o nome de quem tirou mais que 7",
        files: &["notas.txt"],
        answers: &["awk '$2 > 7 {print $1}' notas.txt"],
        lesson: "a condição antes das chaves filtra as linhas",
    },
    // pipes
    Challenge {
        level: 5,
        prompt: "Conta as linhas com ERRO juntando grep e wc com um pipe",
        files: &["log.txt"],
        answers: &["grep ERRO log.txt | wc -l"],
        lesson: "| liga a saída de um comando na entrada do próximo",
    },
    Challenge {
        level: 5,
        prompt: "Lista os nomes de notas.txt em ordem alfabética",
        files: &["notas.txt"],
        answers: &["awk '{print $1}' notas.txt | sort"],
        lesson: "sort ordena as linhas",
    },
    Challenge {
        level: 5,
        prompt: "Mostra só a primeira linha com ERRO de log.txt",
        files: &["log.txt"],
        answers: &[
            "grep ERRO log.txt | head -n 1",
            "grep ERRO log.txt | head -n1",
            "grep ERRO log.txt | head -1",
        ],
        lesson: "dá pra encadear quantos comandos quiser",
    },
];

pub fn file(name: &str) -> &'static str {
    FILES
        .iter()
        .find(|(n, _)| *n == name)
        .map(|(_, content)| *content)
        .unwrap_or("")
}

/// Deixa dois comandos comparáveis: tira aspas, junta espaços repetidos e
/// ignora espaço em volta de `| > < { } ;`. Assim `grep ERRO log.txt|wc -l`
/// vale igual a `grep ERRO log.txt | wc -l`.
pub fn normalize(cmd: &str) -> String {
    let no_quotes: String = cmd.chars().filter(|c| *c != '\'' && *c != '"').collect();
    let collapsed = no_quotes.split_whitespace().collect::<Vec<_>>().join(" ");
    let chars: Vec<char> = collapsed.chars().collect();
    let tight = |c: char| matches!(c, '|' | '>' | '<' | '{' | '}' | ';');
    let mut out = String::with_capacity(chars.len());
    for (i, &c) in chars.iter().enumerate() {
        if c == ' ' {
            let prev = i.checked_sub(1).map(|j| chars[j]);
            let next = chars.get(i + 1).copied();
            if prev.is_some_and(tight) || next.is_some_and(tight) {
                continue;
            }
        }
        out.push(c);
    }
    out
}

impl Challenge {
    pub fn accepts(&self, input: &str) -> bool {
        let typed = normalize(input);
        self.answers.iter().any(|a| normalize(a) == typed)
    }

    pub fn answer(&self) -> &'static str {
        self.answers[0]
    }

    /// Segundos pra responder: 8s fixos + um tanto por letra da resposta mais curta.
    pub fn time_limit(&self) -> f32 {
        let shortest = self
            .answers
            .iter()
            .map(|a| a.chars().count())
            .min()
            .unwrap_or(10);
        8.0 + 0.45 * shortest as f32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_answer_is_accepted() {
        for ch in CHALLENGES {
            for answer in ch.answers {
                assert!(ch.accepts(answer), "{} não aceitou {answer}", ch.prompt);
            }
        }
    }

    #[test]
    fn spacing_and_quotes_dont_matter() {
        let pipe = &CHALLENGES[16];
        assert!(pipe.accepts("grep ERRO log.txt|wc -l"));
        assert!(pipe.accepts("  grep   ERRO  log.txt  |  wc -l "));
        let awk = &CHALLENGES[13];
        assert!(awk.accepts("awk \"{print $1}\" notas.txt"));
        assert!(awk.accepts("awk '{ print $1 }' notas.txt"));
    }

    #[test]
    fn wrong_commands_are_rejected() {
        assert!(
            !CHALLENGES[2].accepts("echo combo > nota.txt"),
            "> não é >>"
        );
        assert!(!CHALLENGES[6].accepts("grep erro log.txt"));
        assert!(!CHALLENGES[3].accepts("cat"));
        assert!(!CHALLENGES[3].accepts(""));
    }

    #[test]
    fn files_and_levels_exist() {
        for ch in CHALLENGES {
            assert!(ch.level < LEVELS.len());
            assert!(!ch.answers.is_empty());
            for name in ch.files {
                assert!(!file(name).is_empty(), "arquivo {name} não existe");
            }
        }
    }

    #[test]
    fn levels_go_in_order() {
        assert!(CHALLENGES.windows(2).all(|w| w[0].level <= w[1].level));
    }
}
