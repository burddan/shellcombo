//! O conteúdo do modo vim: trechos de Python, Rust, C, shell e texto pra
//! deixar iguais ao alvo com os comandos do neovim.
//!
//! Cada desafio tem uma receita: comandos (`K`, ex. `ciw`), comandos de
//! linha que terminam com Enter (`C`, ex. `:s/a/b/`) e texto digitado no
//! modo de inserção (`T`, que já sai com Esc). Os comandos da receita valem
//! combo, e o número de teclas dela é o "par" (vim golf). O teste roda toda
//! receita num nvim de verdade e confere que chega no alvo.

use crate::{
    juice::Rng,
    vim::{split_keys, text_keys},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    Py,
    Rs,
    C,
    Sh,
    Txt,
}

impl Lang {
    /// Nome do arquivo na barra de status.
    pub fn file(self) -> &'static str {
        match self {
            Lang::Py => "app.py",
            Lang::Rs => "main.rs",
            Lang::C => "main.c",
            Lang::Sh => "deploy.sh",
            Lang::Txt => "notas.txt",
        }
    }

    /// Sigla: o que fica salvo da escolha do treino.
    pub fn short(self) -> &'static str {
        match self {
            Lang::Py => "py",
            Lang::Rs => "rs",
            Lang::C => "c",
            Lang::Sh => "sh",
            Lang::Txt => "txt",
        }
    }

    pub fn from_short(s: &str) -> Option<Lang> {
        LANGS.into_iter().find(|l| l.short() == s)
    }

    pub fn name(self) -> &'static str {
        match self {
            Lang::Py => "python",
            Lang::Rs => "rust",
            Lang::C => "c",
            Lang::Sh => "shell",
            Lang::Txt => "texto",
        }
    }
}

pub const LANGS: [Lang; 5] = [Lang::Py, Lang::Rs, Lang::C, Lang::Sh, Lang::Txt];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VStep {
    /// Comando do modo normal (ou visual): `ciw`, `3dd`, `Vj>`, `<C-a>`.
    K(&'static str),
    /// Comando que abre a linha de comando e termina com Enter: `:%s/a/b/g`, `/foo`.
    C(&'static str),
    /// Texto digitado no modo de inserção; depois vem Esc.
    T(&'static str),
}

use VStep::{C, K, T};

pub struct VimEdit {
    pub lang: Lang,
    /// Texto inicial; `‸` marca o cursor.
    pub start: &'static str,
    pub target: &'static str,
    pub steps: &'static [VStep],
}

pub struct VimLevel {
    pub name: &'static str,
    pub tagline: &'static str,
    /// Os comandos do nível, curtinho (na escolha do treino).
    pub keys: &'static str,
    pub edits: &'static [VimEdit],
    /// Quantos desafios do nível caem numa partida.
    pub length: usize,
}

const fn e(
    lang: Lang,
    start: &'static str,
    target: &'static str,
    steps: &'static [VStep],
) -> VimEdit {
    VimEdit {
        lang,
        start,
        target,
        steps,
    }
}

const fn py(start: &'static str, target: &'static str, steps: &'static [VStep]) -> VimEdit {
    e(Lang::Py, start, target, steps)
}

const fn rs(start: &'static str, target: &'static str, steps: &'static [VStep]) -> VimEdit {
    e(Lang::Rs, start, target, steps)
}

const fn c(start: &'static str, target: &'static str, steps: &'static [VStep]) -> VimEdit {
    e(Lang::C, start, target, steps)
}

const fn sh(start: &'static str, target: &'static str, steps: &'static [VStep]) -> VimEdit {
    e(Lang::Sh, start, target, steps)
}

const fn txt(start: &'static str, target: &'static str, steps: &'static [VStep]) -> VimEdit {
    e(Lang::Txt, start, target, steps)
}

pub const VIM_LEVELS: &[VimLevel] = &[
    VimLevel {
        name: "uma letra",
        tagline: "x apaga, r troca, ~ vira a caixa, xp inverte",
        keys: "x r ~ xp X",
        length: 5,
        edits: &[
            py("pri‸tn(\"ola\")", "print(\"ola\")", &[K("x"), K("p")]),
            rs("let mut x = 1‸0;", "let mut x = 19;", &[K("r9")]),
            c("i‸mt main(void) {", "int main(void) {", &[K("rn")]),
            sh("echo $‸home", "echo $HOME", &[K("4~")]),
            txt(
                "O rato roeu a roupa do rei de ‸roma.",
                "O rato roeu a roupa do rei de Roma.",
                &[K("~")],
            ),
            py("if x == 1:‸:", "if x == 1:", &[K("x")]),
            rs("fn main()‸) {", "fn main() {", &[K("x")]),
            c("x = x + 11‸;", "x = x + 1;", &[K("X")]),
            sh("mkdir -p src/bi‸m", "mkdir -p src/bin", &[K("rn")]),
            txt("A vida ‸e bela.", "A vida é bela.", &[K("ré")]),
            py("return Fa‸sle", "return False", &[K("x"), K("p")]),
            c("wh‸lie (1) {", "while (1) {", &[K("x"), K("p")]),
        ],
    },
    VimLevel {
        name: "inserir",
        tagline: "i a I A o O: entra no lugar certo e digita",
        keys: "i a I A o O",
        length: 5,
        edits: &[
            c(
                "‸printf(\"oi\\n\")",
                "printf(\"oi\\n\");",
                &[K("A"), T(";")],
            ),
            rs(
                "fn ma‸in() {\n    println!(\"oi\");\n}",
                "pub fn main() {\n    println!(\"oi\");\n}",
                &[K("I"), T("pub ")],
            ),
            py(
                "def soma(a, b):\n    return ‸a + b",
                "def soma(a, b):\n    print(a)\n    return a + b",
                &[K("O"), T("print(a)")],
            ),
            sh(
                "#!/bin/bash\necho \"ini‸cio\"",
                "#!/bin/bash\necho \"inicio\"\necho \"fim\"",
                &[K("o"), T("echo \"fim\"")],
            ),
            txt(
                "Lista de compras:\n- arroz\n- fei‸jao",
                "Lista de compras:\n- arroz\n- feijao\n- cafe",
                &[K("o"), T("- cafe")],
            ),
            c(
                "int soma(int ‸a int b);",
                "int soma(int a, int b);",
                &[K("a"), T(",")],
            ),
            py(
                "print(\"ola mundo‸)",
                "print(\"ola mundo\")",
                &[K("i"), T("\"")],
            ),
            rs(
                "let ‸v = vec![1, 2, 3];",
                "let mut v = vec![1, 2, 3];",
                &[K("i"), T("mut ")],
            ),
            sh("rm -rf ‸build", "# rm -rf build", &[K("I"), T("# ")]),
            txt("Bom‸ dia", "Bom dia, mundo!", &[K("A"), T(", mundo!")]),
            c(
                "int main(void) {\n    return ‸0;\n}",
                "int main(void) {\n    puts(\"oi\");\n    return 0;\n}",
                &[K("O"), T("puts(\"oi\");")],
            ),
            rs(
                "fn main‸() {",
                "fn main(args: Vec<String>) {",
                &[K("a"), T("args: Vec<String>")],
            ),
        ],
    },
    VimLevel {
        name: "palavras",
        tagline: "w b e andam, dw cw ciw daw mexem na palavra",
        keys: "w b e dw cw ciw daw",
        length: 5,
        edits: &[
            py(
                "‸nome = input(\"Nome: \")",
                "idade = input(\"Nome: \")",
                &[K("cw"), T("idade")],
            ),
            rs("let ‸mut total = 0;", "let total = 0;", &[K("dw")]),
            c(
                "‸unsigned int contador = 0;",
                "int contador = 0;",
                &[K("dw")],
            ),
            sh(
                "git push ‸--force origin main",
                "git push origin main",
                &[K("dW")],
            ),
            txt(
                "o gato pr‸eto pulou o muro",
                "o gato pulou o muro",
                &[K("daw")],
            ),
            py(
                "for it‸em in lista:",
                "for nome in lista:",
                &[K("ciw"), T("nome")],
            ),
            rs(
                "fn calcula_me‸dia(v: &[f64]) -> f64 {",
                "fn media(v: &[f64]) -> f64 {",
                &[K("ciw"), T("media")],
            ),
            c(
                "char *nome = \"ma‸ria\";",
                "char *nome = \"joana\";",
                &[K("ciw"), T("joana")],
            ),
            sh(
                "cp ‸arquivo.txt backup/",
                "cp arquivos.txt backup/",
                &[K("e"), K("a"), T("s")],
            ),
            txt(
                "ela ‸chegou cedo",
                "ela chegou muito cedo",
                &[K("w"), K("i"), T("muito ")],
            ),
            py("x = calcular(a, ‸b, c)", "x = calcular(a, c)", &[K("dW")]),
            rs(
                "println!(\"{}\", ‸resultado);",
                "println!(\"{}\", res);",
                &[K("cw"), T("res")],
            ),
            c(
                "int x = soma(a, b)‸;",
                "int x = soma(a, c);",
                &[K("b"), K("b"), K("rc")],
            ),
        ],
    },
    VimLevel {
        name: "linha inteira",
        tagline: "dd yy p D C cc >> J: a linha é uma peça só",
        keys: "dd yy p D C cc >> J",
        length: 5,
        edits: &[
            py(
                "import os\nimport sys\nimport ‸os",
                "import os\nimport sys",
                &[K("dd")],
            ),
            rs(
                "let ‸b = 2;\nlet a = 1;",
                "let a = 1;\nlet b = 2;",
                &[K("dd"), K("p")],
            ),
            c(
                "‸int x = 0;",
                "int x = 0;\nint y = 0;",
                &[K("yy"), K("p"), K("w"), K("ry")],
            ),
            sh("echo \"ok\"‸ # comentario", "echo \"ok\"", &[K("D")]),
            txt(
                "Assunto: ‸rascunho",
                "Assunto: reuniao de sexta",
                &[K("C"), T("reuniao de sexta")],
            ),
            py(
                "def f(x):\n    y = x ‸+ 1\n    return y",
                "def f(x):\n    y = x * 2\n    return y",
                &[K("cc"), T("y = x * 2")],
            ),
            rs(
                "if ok {\nprintln!(\"s‸im\");\n}",
                "if ok {\n    println!(\"sim\");\n}",
                &[K(">>")],
            ),
            c(
                "int main(void) {\n        return ‸0;\n}",
                "int main(void) {\n    return 0;\n}",
                &[K("<<")],
            ),
            txt("Era uma ‸vez\num gato.", "Era uma vez um gato.", &[K("J")]),
            c(
                "    printf(\"de‸bug\\n\");",
                "    puts(\"ok\");",
                &[K("S"), T("puts(\"ok\");")],
            ),
            txt(
                "passo 2\npasso‸ 1\npasso 3",
                "passo 1\npasso 2\npasso 3",
                &[K("dd"), K("k"), K("P")],
            ),
            sh(
                "‸ls -la\ncd /tmp",
                "ls -la\nls -la\ncd /tmp",
                &[K("yy"), K("p")],
            ),
        ],
    },
    VimLevel {
        name: "pula no caractere",
        tagline: "f t F T ; , e o operador junto: dt) cf, ct@",
        keys: "f t F T ; dt ct",
        length: 5,
        edits: &[
            py(
                "‸print(\"valor:\", x)",
                "print(\"total:\", x)",
                &[K("fv"), K("cw"), T("total")],
            ),
            rs(
                "‸let nome: String = String::new();",
                "let nome = String::new();",
                &[K("f:"), K("dfg")],
            ),
            c(
                "‸printf(\"%d\\n\", x);",
                "printf(\"%d\\n\", y);",
                &[K("fx"), K("ry")],
            ),
            sh(
                "‸ssh usuario@servidor.com",
                "ssh admin@servidor.com",
                &[K("w"), K("ct@"), T("admin")],
            ),
            txt(
                "‸Comprar: pao, leite, ovos",
                "Comprar: pao, ovos",
                &[K("f,"), K("dt,")],
            ),
            rs(
                "‸let x = a.unwrap().to_string();",
                "let x = a.to_string();",
                &[K("f."), K("dt.")],
            ),
            c(
                "‸if (x > 0 && y > 0) {",
                "if (x > 0) {",
                &[K("t&"), K("dt)")],
            ),
            sh(
                "‸export PATH=$PATH:/opt/bin",
                "export PATH=$PATH:/usr/local/bin",
                &[K("f/"), K("ct/"), T("/usr/local")],
            ),
            txt(
                "‸Reuniao as 14h na sala 3.",
                "Reuniao as 16h na sala 3.",
                &[K("f4"), K("r6")],
            ),
            py(
                "‸x = [1, 2, 3, 4]",
                "x = [1, 2, 3]",
                &[K("f,"), K(";"), K(";"), K("dt]")],
            ),
            rs(
                "let s = \"texto\".to_uppercase()‸;",
                "let s = \"texto\".to_lowercase();",
                &[K("Fu"), K("cw"), T("lowercase")],
            ),
            py(
                "‸total = preco * qtd  # TODO",
                "total = preco * qtd",
                &[K("fd"), K("l"), K("D")],
            ),
        ],
    },
    VimLevel {
        name: "objetos de texto",
        tagline: "ci\" di( da{ ci': o operador pega o bloco inteiro",
        keys: "ci\" di( da{ ci'",
        length: 5,
        edits: &[
            py(
                "‸print(\"ola mundo\")",
                "print(\"tchau\")",
                &[K("ci\""), T("tchau")],
            ),
            rs(
                "let r = soma(1‸0, 20);",
                "let r = soma(a, b);",
                &[K("ci("), T("a, b")],
            ),
            c("int v[] = {1, ‸2, 3};", "int v[] = {};", &[K("di{")]),
            sh(
                "‸echo 'ola mundo'",
                "echo 'bom dia'",
                &[K("ci'"), T("bom dia")],
            ),
            txt(
                "Ele disse \"tal‸vez\" e saiu.",
                "Ele disse e saiu.",
                &[K("da\"")],
            ),
            py("nums = [1, ‸2, 3]", "nums = [4, 5]", &[K("ci["), T("4, 5")]),
            rs(
                "fn main() {\n    let ‸x = 1;\n    println!(\"{x}\");\n}",
                "fn main() {\n}",
                &[K("di{")],
            ),
            c(
                "if (‸a > b) {\n    max = a;\n}",
                "if (a >= b) {\n    max = a;\n}",
                &[K("ci("), T("a >= b")],
            ),
            sh(
                "echo \"$(da‸te +%F)\"",
                "echo \"$(whoami)\"",
                &[K("ci("), T("whoami")],
            ),
            txt(
                "Comprar pao (urg‸ente) amanha",
                "Comprar pao amanha",
                &[K("daW")],
            ),
            py("‸print(\"debug\")", "print(\"\")", &[K("di\"")]),
            rs("let v = vec![1, ‸2, 3];", "let v = vec![];", &[K("di[")]),
        ],
    },
    VimLevel {
        name: "contagem e ponto",
        tagline: "3dd, 10<C-a>, e o . que repete a última mudança",
        keys: "3dd . 10<C-a>",
        length: 5,
        edits: &[
            py(
                "def f(x):\n    ‸print(1)\n    print(2)\n    print(3)\n    return x",
                "def f(x):\n    return x",
                &[K("3dd")],
            ),
            rs("‸let porta = 8080;", "let porta = 8090;", &[K("10<C-a>")]),
            c("‸#define MAX 100", "#define MAX 95", &[K("5<C-x>")]),
            sh("‸sleep 5", "sleep 30", &[K("25<C-a>")]),
            txt("‸muito muito muito bom", "muito bom", &[K("2dw")]),
            py(
                "nomes = [\n    \"a‸na\"\n    \"bia\"\n    \"caio\"\n]",
                "nomes = [\n    \"ana\",\n    \"bia\",\n    \"caio\",\n]",
                &[K("A"), T(","), K("j"), K("."), K("j"), K(".")],
            ),
            rs(
                "fn main() {\nlet ‸a = 1;\nlet b = 2;\n}",
                "fn main() {\n    let a = 1;\n    let b = 2;\n}",
                &[K(">>"), K("j"), K(".")],
            ),
            c("‸static const int x = 1;", "int x = 1;", &[K("dw"), K(".")]),
            sh("echo \"‸aaaaaoi\"", "echo \"oi\"", &[K("5x")]),
            txt("‸uma\nfrase\nquebrada", "uma frase quebrada", &[K("3J")]),
            py("‸max_valor = 10", "MAX_VALOR = 10", &[K("9~")]),
            rs(
                "let v = [‸0, 0, 0];",
                "let v = [1, 1, 1];",
                &[K("r1"), K("f0"), K("."), K(";"), K(".")],
            ),
        ],
    },
    VimLevel {
        name: "busca e troca",
        tagline: "/ * n, :s e :%s, cgn com ponto, :g",
        keys: "/ * :s :%s cgn :g",
        length: 5,
        edits: &[
            py(
                "def f(x):\n    ‸total = x\n    total += 1\n    return total",
                "def f(x):\n    soma = x\n    soma += 1\n    return soma",
                &[C(":%s/total/soma/g")],
            ),
            rs("let x = x ‸+ x;", "let y = y + y;", &[C(":s/x/y/g")]),
            c(
                "int ‸conta = 0;\nconta++;\nprintf(\"%d\", conta);",
                "int total = 0;\ntotal++;\nprintf(\"%d\", total);",
                &[K("*"), K("cgn"), T("total"), K("."), K(".")],
            ),
            sh(
                "‸#!/bin/bash\necho \"inicio\"\ncd /tmp\necho \"fim\"",
                "#!/bin/bash\necho \"inicio\"\ncd /var/tmp\necho \"fim\"",
                &[C("/tmp"), K("i"), T("var/")],
            ),
            txt(
                "item: arroz\n‸nota: comprar cedo\nitem: feijao\nnota: ver preco",
                "item: arroz\nitem: feijao",
                &[C(":g/nota/d")],
            ),
            py(
                "‸print(\"a\")\nx = 1\nprint(\"b\")",
                "# print(\"a\")\nx = 1\n# print(\"b\")",
                &[C(":g/print/normal I# ")],
            ),
            rs(
                "‸let i = 0;\nlet item = v[i];",
                "let idx = 0;\nlet item = v[idx];",
                &[C(":%s/\\<i\\>/idx/g")],
            ),
            c(
                "‸x = 1;\nx = 2;\nx = 3;",
                "x = 1;\ny = 2;\ny = 3;",
                &[C(":2,3s/x/y/")],
            ),
            txt(
                "O gato viu ‸outro gato.\nTodo gato gosta de leite.",
                "O cachorro viu outro cachorro.\nTodo cachorro gosta de leite.",
                &[C(":%s/gato/cachorro/g")],
            ),
            py(
                "‸x = None\ny = None\nz = 0\nw = None",
                "x = 0\ny = 0\nz = 0\nw = 0",
                &[C("/None"), K("cgn"), T("0"), K("."), K(".")],
            ),
            rs(
                "‸let a = x.unwrap();\nlet b = y.unwrap();",
                "let a = x.expect(\"ok\");\nlet b = y.expect(\"ok\");",
                &[C(":%s/unwrap()/expect(\"ok\")/")],
            ),
            sh(
                "‸cp a.txt /tmp\ncp b.txt /tmp\nrm c.txt",
                "cp a.txt /backup\ncp b.txt /backup\nrm c.txt",
                &[C(":%s/tmp/backup/")],
            ),
        ],
    },
    VimLevel {
        name: "visual e macro",
        tagline: "V v Ctrl+V, gU gu, qq ... q e @q",
        keys: "V v gU qq @q",
        length: 5,
        edits: &[
            py(
                "if ok:\n‸print(\"a\")\nprint(\"b\")",
                "if ok:\n    print(\"a\")\n    print(\"b\")",
                &[K("Vj>")],
            ),
            rs(
                "const ‸max: u32 = 10;",
                "const MAX: u32 = 10;",
                &[K("gUiw")],
            ),
            c("#define ‸tamanho 10", "#define TAMANHO 10", &[K("viwU")]),
            sh(
                "echo 1\n‸# lixo\n# lixo\necho 2",
                "echo 1\necho 2",
                &[K("Vjd")],
            ),
            txt(
                "‸ana\nbia\ncaio",
                "- ana\n- bia\n- caio",
                &[K("qq"), K("I"), T("- "), K("j"), K("q"), K("2@q")],
            ),
            py(
                "‸a\nb\nc",
                "print(a)\nprint(b)\nprint(c)",
                &[
                    K("qq"),
                    K("I"),
                    T("print("),
                    K("A"),
                    T(")"),
                    K("j"),
                    K("q"),
                    K("2@q"),
                ],
            ),
            rs("let ‸NOME = \"x\";", "let nome = \"x\";", &[K("guiw")]),
            c(
                "int main(void) {\nreturn‸ 0;\n}",
                "int main(void) {\n    return 0;\n}",
                &[K(">i{")],
            ),
            sh(
                "echo a\n\n‸rm -rf /tmp/x\nrm -rf /tmp/y\n\necho b",
                "echo a\n\necho b",
                &[K("dap")],
            ),
            txt("aviso ‸importante", "AVISO IMPORTANTE", &[K("gUU")]),
            py(
                "‸x = 1\ny = 2\nz = 3",
                "# x = 1\n# y = 2\n# z = 3",
                &[K("<C-v>jjI"), T("# ")],
            ),
            rs(
                "‸let a = 1;\nlet b = 2;\nlet c = 3;",
                "let a = 1;",
                &[K("j"), K("Vjd")],
            ),
        ],
    },
    VimLevel {
        name: "mestre",
        tagline: "várias peças juntas: escolhe o caminho mais curto",
        keys: "tudo junto",
        length: 5,
        edits: &[
            py(
                "‸print(\"Ola, \" + nome)",
                "print(f\"Ola, {nome}\")",
                &[K("f\""), K("i"), T("f"), K("2f\""), K("ct)"), T("{nome}\"")],
            ),
            rs(
                "‸let x = a.unwrap();",
                "let x = a?;",
                &[K("f."), K("dt;"), K("i"), T("?")],
            ),
            c(
                "‸if (x)\n    y = 1;",
                "if (x) {\n    y = 1;\n}",
                &[K("A"), T(" {"), K("j"), K("o"), T("}"), K("<<")],
            ),
            txt(
                "- [‸ ] lavar louca\n- [ ] estudar vim",
                "- [x] lavar louca\n- [x] estudar vim",
                &[K("rx"), K("j"), K(".")],
            ),
            rs(
                "‸let mut v = Vec::new();",
                "let v: Vec<i32> = Vec::new();",
                &[K("w"), K("dw"), K("a"), T(": Vec<i32>")],
            ),
            sh(
                "for f in *.txt; do\n‸echo $f\ndone",
                "for f in *.txt; do\n    echo \"$f\"\ndone",
                &[K(">>"), K("f$"), K("i"), T("\""), K("A"), T("\"")],
            ),
            txt(
                "‸titulo: relatorio\nautor: joao",
                "TITULO: Relatorio\nautor: joao",
                &[K("gUiw"), K("2w"), K("~")],
            ),
            py(
                "def soma(a, b):\n    ‸return a + b",
                "def soma(a, b, c):\n    return a + b + c",
                &[K("A"), T(" + c"), K("k"), K("F)"), K("i"), T(", c")],
            ),
            c(
                "‸for (int i = 0; i < 10; i++)",
                "for (int i = 1; i <= 10; i++)",
                &[K("f0"), K("r1"), K("f<"), K("a"), T("=")],
            ),
            sh(
                "‸echo \"inicio\"\nmake\nmake install\necho \"fim\"",
                "echo \"inicio\"\nmake && make install\necho \"fim\"",
                &[K("j"), K("A"), T(" &&"), K("J")],
            ),
            rs(
                "‸fn soma(a: i32, b: i32) -> i32 {",
                "pub fn soma(a: i64, b: i64) -> i64 {",
                &[C(":s/i32/i64/g"), K("I"), T("pub ")],
            ),
            py(
                "x = [1, 2, 3]\n‸y = [4, 5, 6]",
                "y = [4, 5, 6]\nx = [1, 2, 3]",
                &[K("dd"), K("P")],
            ),
        ],
    },
];

impl VimEdit {
    /// As teclas da receita, uma por uma, na notação do vim.
    pub fn keys(&self) -> Vec<String> {
        let mut out = Vec::new();
        for step in self.steps {
            match step {
                K(s) => out.extend(split_keys(s)),
                C(s) => {
                    out.extend(split_keys(s));
                    out.push("<CR>".into());
                }
                T(s) => {
                    out.extend(text_keys(s));
                    out.push("<Esc>".into());
                }
            }
        }
        out
    }

    /// Os comandos da receita do jeito que o `vim::Vim` separa: são eles
    /// que valem combo.
    pub fn commands(&self) -> Vec<String> {
        self.steps
            .iter()
            .filter_map(|s| match s {
                K(s) => Some(split_keys(s).concat()),
                C(s) => Some(s.to_string()),
                T(_) => None,
            })
            .collect()
    }

    /// Teclas da receita: o "par" do vim golf.
    pub fn par(&self) -> u32 {
        self.keys().len() as u32
    }

    pub fn target_lines(&self) -> Vec<&'static str> {
        self.target.split('\n').collect()
    }

    fn typed(&self) -> usize {
        self.steps
            .iter()
            .map(|s| match s {
                T(s) => s.chars().count(),
                _ => 0,
            })
            .sum()
    }

    /// Segundos pra resolver (antes da velocidade): ler o trecho, achar o
    /// lugar e digitar.
    pub fn time_limit(&self) -> f32 {
        let mut t = 5.0 + 0.5 * self.start.split('\n').count() as f32;
        for step in self.steps {
            t += match step {
                K(s) => 1.0 + 0.2 * split_keys(s).len() as f32,
                C(s) => 1.5 + 0.25 * s.chars().count() as f32,
                T(s) => 0.5 + s.chars().count() as f32 / 3.0,
            };
        }
        t
    }

    /// Pontos antes de multiplicador e bônus.
    pub fn base_points(&self) -> f32 {
        80.0 + 45.0 * self.commands().len() as f32
            + 6.0 * self.typed() as f32
            + 4.0 * self.par() as f32
    }
}

/// Uma escolha da partida: o nível e o desafio.
#[derive(Clone, Copy)]
pub struct VimPick {
    pub level: usize,
    pub edit: &'static VimEdit,
}

fn shuffle<T>(items: &mut [T], rng: &mut Rng) {
    for i in (1..items.len()).rev() {
        let j = (rng.next_u64() % (i as u64 + 1)) as usize;
        items.swap(i, j);
    }
}

/// Sorteia a partida do modo vim: `length` desafios de cada nível, em ordem.
pub fn vim_run(rng: &mut Rng) -> Vec<VimPick> {
    let mut run = Vec::new();
    for (level, lv) in VIM_LEVELS.iter().enumerate() {
        let mut pool: Vec<&'static VimEdit> = lv.edits.iter().collect();
        shuffle(&mut pool, rng);
        run.extend(
            pool.into_iter()
                .take(lv.length)
                .map(|edit| VimPick { level, edit }),
        );
    }
    run
}

/// Os desafios do treino: os dos níveis (índices em `VIM_LEVELS`) e
/// linguagens marcados.
pub fn practice_pool(levels: &[usize], langs: &[Lang]) -> Vec<VimPick> {
    VIM_LEVELS
        .iter()
        .enumerate()
        .filter(|(i, _)| levels.contains(i))
        .flat_map(|(level, lv)| lv.edits.iter().map(move |edit| VimPick { level, edit }))
        .filter(|p| langs.contains(&p.edit.lang))
        .collect()
}

pub fn practice_size(levels: &[usize], langs: &[Lang]) -> usize {
    practice_pool(levels, langs).len()
}

/// Uma volta do treino: tudo que foi marcado, embaralhado.
pub fn practice_run(levels: &[usize], langs: &[Lang], rng: &mut Rng) -> Vec<VimPick> {
    let mut pool = practice_pool(levels, langs);
    shuffle(&mut pool, rng);
    pool
}

pub fn vim_run_length() -> usize {
    VIM_LEVELS.iter().map(|l| l.length).sum()
}

#[cfg(test)]
pub fn all_vim_edits() -> impl Iterator<Item = &'static VimEdit> {
    VIM_LEVELS.iter().flat_map(|l| l.edits.iter())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vim::{parse_marked, tests::vim};

    /// Cabe no painel do editor no terminal mínimo.
    const MAX_LINES: usize = 6;
    const MAX_WIDTH: usize = 52;

    #[test]
    fn every_recipe_reaches_its_target_in_real_nvim() {
        let Some(mut v) = vim() else { return };
        let mut bad = Vec::new();
        for (i, ed) in all_vim_edits().enumerate() {
            v.load(ed.start).unwrap();
            let cmds = v.send_all(&ed.keys()).unwrap();
            let lines: Vec<&str> = v.snap.lines.iter().map(String::as_str).collect();
            if lines != ed.target_lines() || v.snap.mode != "n" {
                bad.push(format!(
                    "#{i} {:?}\n  receita {:?}\n  chegou {:?} ({})\n  alvo   {:?}",
                    ed.start,
                    ed.commands(),
                    lines,
                    v.snap.mode,
                    ed.target_lines()
                ));
            } else if cmds != ed.commands() {
                bad.push(format!(
                    "#{i} {:?}\n  comandos {cmds:?}\n  receita  {:?}",
                    ed.start,
                    ed.commands()
                ));
            }
        }
        assert!(
            bad.is_empty(),
            "{} receitas erradas:\n{}",
            bad.len(),
            bad.join("\n")
        );
    }

    #[test]
    fn snippets_fit_and_start_differs() {
        for ed in all_vim_edits() {
            let (lines, r, c) = parse_marked(ed.start);
            assert_eq!(
                ed.start.matches('‸').count(),
                1,
                "{:?} sem cursor",
                ed.start
            );
            assert!(c <= lines[r].chars().count(), "{:?}", ed.start);
            assert_ne!(lines, ed.target_lines(), "{:?} já está pronto", ed.start);
            for text in [
                lines.iter().map(String::as_str).collect(),
                ed.target_lines(),
            ] {
                assert!(text.len() <= MAX_LINES, "{:?} tem linha demais", ed.start);
                for l in text {
                    assert!(l.chars().count() <= MAX_WIDTH, "{l:?} é larga demais");
                }
            }
            assert!(!ed.commands().is_empty());
        }
    }

    #[test]
    fn every_level_has_room_and_every_language() {
        for lv in VIM_LEVELS {
            assert!(
                lv.edits.len() >= lv.length * 2,
                "{} tem pouco desafio",
                lv.name
            );
            for lang in [Lang::Py, Lang::Rs, Lang::C, Lang::Sh, Lang::Txt] {
                let n = lv.edits.iter().filter(|e| e.lang == lang).count();
                assert!(
                    n >= 1 || lv.name == "mestre",
                    "{} sem {}",
                    lv.name,
                    lang.name()
                );
            }
        }
        assert!(all_vim_edits().count() >= 100);
    }

    #[test]
    fn run_has_every_level_in_order() {
        for seed in 0..20 {
            let run = vim_run(&mut Rng::from_seed(seed));
            assert_eq!(run.len(), vim_run_length());
            assert!(run.windows(2).all(|w| w[0].level <= w[1].level));
            let mut starts: Vec<&str> = run.iter().map(|p| p.edit.start).collect();
            starts.sort();
            starts.dedup();
            assert_eq!(starts.len(), run.len(), "repetiu desafio");
        }
    }

    #[test]
    fn practice_brings_only_the_chosen_levels_and_languages() {
        let all: Vec<usize> = (0..VIM_LEVELS.len()).collect();
        assert_eq!(practice_size(&all, &LANGS), all_vim_edits().count());
        assert_eq!(practice_size(&[], &LANGS), 0);
        assert_eq!(practice_size(&all, &[]), 0);
        let run = practice_run(&[2, 5], &[Lang::Rs, Lang::Sh], &mut Rng::from_seed(3));
        assert!(!run.is_empty());
        assert!(run.iter().all(|p| [2, 5].contains(&p.level)));
        assert!(
            run.iter()
                .all(|p| [Lang::Rs, Lang::Sh].contains(&p.edit.lang))
        );
        assert_eq!(run.len(), practice_size(&[2, 5], &[Lang::Rs, Lang::Sh]));
        for l in LANGS {
            assert_eq!(Lang::from_short(l.short()), Some(l));
        }
    }
}
