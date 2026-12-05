//! O conteúdo: os níveis, os comandos de cada um e os desafios de edição.
//!
//! Dois tipos de desafio:
//! - digitar: o comando aparece e você digita igualzinho.
//! - editar: a linha já vem escrita (com o cursor em algum lugar) e você tem
//!   que deixar ela igual ao alvo. Os golpes da receita valem combo.

use crate::{
    editor::Bind,
    juice::Rng,
    vimlevels::{self, Lang, VimEdit, VimPick},
};

/// Um passo da receita de um desafio de edição: um golpe ou um texto digitado.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    K(Bind),
    T(&'static str),
}

use Bind::*;
use Step::{K, T};

pub struct Edit {
    /// Linha inicial. `‸` marca o cursor; sem ele, o cursor fica no fim.
    pub start: &'static str,
    pub target: &'static str,
    /// Um jeito de resolver. Os golpes daqui são os que valem combo.
    pub steps: &'static [Step],
    /// Dificuldade de um treino de golpe (`DRILLS`): 1 um golpe só, 2 dois ou
    /// mais, 3 combinação esperta. 0 nas edições próprias de um nível.
    pub tier: u8,
}

pub struct Level {
    pub name: &'static str,
    pub tagline: &'static str,
    pub commands: &'static [&'static str],
    pub edits: &'static [Edit],
    /// Que dificuldades de `DRILLS` também podem cair neste nível.
    pub drill_tiers: &'static [u8],
    /// Quantos desafios o nível tem, e quantos deles são de edição.
    pub length: usize,
    pub edit_slots: usize,
    /// Velocidade esperada, em letras por segundo.
    pub cps: f32,
}

const fn ed(start: &'static str, target: &'static str, steps: &'static [Step]) -> Edit {
    d(0, start, target, steps)
}

const fn d(tier: u8, start: &'static str, target: &'static str, steps: &'static [Step]) -> Edit {
    Edit {
        start,
        target,
        steps,
        tier,
    }
}

pub const LEVELS: &[Level] = &[
    Level {
        name: "navegação",
        tagline: "cd, ls, pwd: pra onde eu vou?",
        commands: &[
            "pwd",
            "ls",
            "ls -a",
            "ls -l",
            "ls -la",
            "ls -lh",
            "cd",
            "cd ~",
            "cd ..",
            "cd -",
            "cd /",
            "cd /etc",
            "cd ../..",
            "cd ~/Downloads",
            "ls /tmp",
            "clear",
            "whoami",
            "echo $HOME",
            "history",
        ],
        edits: &[],
        drill_tiers: &[],
        length: 8,
        edit_slots: 0,
        cps: 2.0,
    },
    Level {
        name: "arquivos",
        tagline: "cria, copia, move, apaga",
        commands: &[
            "touch notas.txt",
            "mkdir fotos",
            "mkdir -p src/bin",
            "cp notas.txt copia.txt",
            "mv velho.txt novo.txt",
            "rm lixo.txt",
            "rm -r build",
            "rm -rf node_modules",
            "cp -r src backup",
            "rmdir vazia",
            "ln -s ~/dotfiles/.bashrc ~/.bashrc",
            "file foto.png",
            "stat notas.txt",
            "ls -la ~/.config",
            "mv *.png fotos/",
            "cp ~/.bashrc ~/.bashrc.bak",
            "nano notas.txt",
            "vim ~/.vimrc",
        ],
        edits: &[],
        drill_tiers: &[],
        length: 8,
        edit_slots: 0,
        cps: 2.4,
    },
    Level {
        name: "atalhos",
        tagline: "edita sem backspace: cada golpe é combo",
        commands: &[],
        edits: &[
            ed(
                "cat /etc/shadow",
                "sudo cat /etc/shadow",
                &[K(CtrlA), T("sudo ")],
            ),
            ed(
                "‸git commit -m",
                "git commit -m \"wip\"",
                &[K(CtrlE), T(" \"wip\"")],
            ),
            ed("rm -rf /", "ls", &[K(CtrlU), T("ls")]),
            ed(
                "cat log.txt‸ | grep ERRO | wc -l",
                "cat log.txt",
                &[K(CtrlK)],
            ),
            ed(
                "grep erro log.txt lixo.txt",
                "grep erro log.txt",
                &[K(CtrlW)],
            ),
            ed("ls -l", "ls -al", &[K(CtrlB), T("a")]),
            ed(
                "‸rm notas.txt",
                "rm -i notas.txt",
                &[K(CtrlF), K(CtrlF), T(" -i")],
            ),
            ed("cd ...", "cd ..", &[K(CtrlH)]),
            ed("ls -l‸la", "ls -la", &[K(CtrlD)]),
            ed("echo mundo", "echo ola mundo", &[K(AltB), T("ola ")]),
            ed(
                "‸git commit -m \"fix\"",
                "git commit --amend -m \"fix\"",
                &[K(AltF), K(AltF), T(" --amend")],
            ),
        ],
        drill_tiers: &[1],
        length: 10,
        edit_slots: 10,
        cps: 2.6,
    },
    Level {
        name: "ler e buscar",
        tagline: "cat, grep, head, tail, find",
        commands: &[
            "cat log.txt",
            "less /var/log/pacman.log",
            "head -n 5 log.txt",
            "tail -n 20 log.txt",
            "tail -f /var/log/syslog",
            "grep erro log.txt",
            "grep -i erro log.txt",
            "grep -rn TODO src/",
            "grep -v '^#' config.ini",
            "grep -c ERRO log.txt",
            "find . -name '*.rs'",
            "find ~ -type d -name .git",
            "find / -size +100M",
            "wc -l notas.txt",
            "sort -u nomes.txt",
            "diff velho.txt novo.txt",
            "which python",
            "du -sh *",
            "df -h",
        ],
        edits: &[
            ed(
                "vim notas.txt",
                "nano notas.txt",
                &[K(CtrlA), K(AltD), T("nano")],
            ),
            ed("cat log.txt", "cat log.md", &[K(AltBackspace), T("md")]),
            ed(
                "‸grep -r TODO src/ lixo/",
                "grep -r TODO src/",
                &[K(CtrlE), K(CtrlW)],
            ),
            ed(
                "sudo pacman -S firefox",
                "sudo pacman -R firefox",
                &[K(AltB), K(AltB), K(CtrlD), T("R")],
            ),
            ed(
                "find . -name '*.rs'‸ -delete",
                "find . -name '*.rs'",
                &[K(CtrlK)],
            ),
            ed(
                "grep erro log.txt",
                "grep -i erro log.txt",
                &[K(CtrlA), K(AltF), T(" -i")],
            ),
        ],
        drill_tiers: &[1],
        length: 9,
        edit_slots: 3,
        cps: 2.8,
    },
    Level {
        name: "pipes",
        tagline: "| > >> 2>&1: um comando alimenta o outro",
        commands: &[
            "ls -la > lista.txt",
            "echo oi >> log.txt",
            "cat log.txt | grep ERRO",
            "grep ERRO log.txt | wc -l",
            "ps aux | grep firefox",
            "history | tail -n 20",
            "ls | wc -l",
            "sort nomes.txt | uniq -c",
            "du -sh * | sort -h",
            "dmesg | less",
            "cat a.txt b.txt > tudo.txt",
            "make 2> erros.txt",
            "make 2>&1 | tee build.log",
            "./script.sh > /dev/null 2>&1",
            "cut -d: -f1 /etc/passwd | sort",
            "ls ~/Downloads | grep pdf",
            "echo $PATH | tr : '\\n'",
        ],
        edits: &[
            ed(
                "cp foto.png",
                "cp foto.png foto.png.bak",
                &[K(CtrlW), K(CtrlY), T(" "), K(CtrlY), T(".bak")],
            ),
            ed(
                "‸cat log.txt",
                "cat log.txt | grep ERRO",
                &[K(CtrlE), T(" | grep ERRO")],
            ),
            ed(
                "grep ERRO",
                "cat log.txt | grep ERRO",
                &[K(CtrlA), T("cat log.txt | ")],
            ),
            ed(
                "‸ls -la > lista.txt",
                "ls -la",
                &[K(AltF), K(AltF), K(CtrlK)],
            ),
            ed("make 2>1", "make 2>&1", &[K(CtrlB), T("&")]),
        ],
        drill_tiers: &[1, 2],
        length: 9,
        edit_slots: 3,
        cps: 3.0,
    },
    Level {
        name: "sistema",
        tagline: "sudo, permissão, processo, pacote",
        commands: &[
            "sudo pacman -Syu",
            "sudo pacman -S git",
            "pacman -Qs python",
            "chmod +x script.sh",
            "chmod 644 notas.txt",
            "chmod -R 755 site/",
            "sudo chown -R user:user /srv",
            "systemctl status sshd",
            "sudo systemctl restart nginx",
            "journalctl -xe",
            "journalctl -u sshd -f",
            "kill -9 4242",
            "pkill firefox",
            "ps aux --sort=-%mem",
            "free -h",
            "uname -a",
            "ip a",
            "ping -c 3 archlinux.org",
            "ssh user@servidor",
            "scp notas.txt user@servidor:~/",
            "curl -O https://exemplo.com/a.tar.gz",
            "tar -xzf a.tar.gz",
            "tar -czf backup.tar.gz projetos/",
            "export PATH=$PATH:~/bin",
            "alias ll='ls -la'",
            "source ~/.bashrc",
        ],
        edits: &[
            ed("sl", "ls", &[K(CtrlT)]),
            ed(
                "systemcl‸t status sshd",
                "systemctl status sshd",
                &[K(CtrlT)],
            ),
            ed("grep ‸erro log.txt", "grep ERRO log.txt", &[K(AltU)]),
            ed("‸ECHO $HOME", "echo $HOME", &[K(AltL)]),
            ed("echo ‸ola mundo", "echo Ola Mundo", &[K(AltC), K(AltC)]),
            ed(
                "systemctl restart nginx",
                "sudo systemctl restart nginx",
                &[K(CtrlA), T("sudo ")],
            ),
        ],
        drill_tiers: &[2],
        length: 10,
        edit_slots: 4,
        cps: 3.2,
    },
    Level {
        name: "git",
        tagline: "add, commit, push: o dia a dia",
        commands: &[
            "git status",
            "git add .",
            "git add -p",
            "git commit -m \"fix\"",
            "git commit --amend",
            "git push origin main",
            "git pull --rebase",
            "git log --oneline",
            "git log --oneline --graph",
            "git diff --staged",
            "git checkout -b nova-feature",
            "git switch main",
            "git stash",
            "git stash pop",
            "git rebase -i HEAD~3",
            "git reset --hard HEAD~1",
            "git clone git@github.com:user/repo.git",
            "git remote -v",
            "git branch -d velha",
            "git cherry-pick abc123",
            "git restore notas.txt",
        ],
        edits: &[
            ed("git stau‸ts", "git status", &[K(CtrlT)]),
            ed(
                "git push origin master",
                "git push origin main",
                &[K(CtrlW), T("main")],
            ),
            ed(
                "git checkout -b feature/login",
                "git checkout -b feature/cadastro",
                &[K(AltBackspace), T("cadastro")],
            ),
            ed(
                "git reset --hard HEAD~1",
                "git reset --soft HEAD~1",
                &[K(AltB), K(AltB), K(AltB), K(AltD), T("soft")],
            ),
            ed("git log ‸head", "git log HEAD", &[K(AltU)]),
        ],
        drill_tiers: &[1, 2],
        length: 10,
        edit_slots: 4,
        cps: 3.4,
    },
    Level {
        name: "mestre",
        tagline: "awk, sed, xargs, laço: o shell de verdade",
        commands: &[
            "awk '{print $1}' notas.txt",
            "awk -F: '{print $1}' /etc/passwd",
            "awk '$2 > 7 {print $1}' notas.txt",
            "awk '{s+=$2} END {print s}' notas.txt",
            "sed 's/erro/ERRO/g' log.txt",
            "sed -i 's/foo/bar/g' *.txt",
            "sed -n '10,20p' log.txt",
            "sed '/^$/d' notas.txt",
            "find . -name '*.log' -delete",
            "find . -type f | xargs grep -l TODO",
            "find . -name '*.tmp' -exec rm {} \\;",
            "for f in *.png; do echo $f; done",
            "while read l; do echo $l; done < lista.txt",
            "echo $(date +%F)",
            "tr a-z A-Z < nomes.txt",
            "cut -d, -f2 dados.csv | sort | uniq -c",
            "ls *.jpg | xargs -I{} mv {} fotos/",
            "ps aux | awk '{print $2, $11}'",
            "for i in {1..5}; do echo $i; done",
            "grep -oE '[0-9]+' log.txt | sort -n | tail -1",
        ],
        edits: &[
            ed(
                "sed 's/erro/ERRO/g' log.txt",
                "sed -i 's/erro/ERRO/g' log.txt",
                &[K(CtrlA), K(AltF), T(" -i")],
            ),
            ed(
                "awk '{print $1}' notas.txt",
                "awk '{print $2}' notas.txt",
                &[K(AltB), K(AltB), K(AltB), K(CtrlD), T("2")],
            ),
            ed("‸rm *.tmp", "ls *.tmp", &[K(AltD), T("ls")]),
            ed(
                "find . -name '*.log' -delete",
                "find . -name '*.log' -print",
                &[K(AltBackspace), T("print")],
            ),
        ],
        drill_tiers: &[2, 3],
        length: 11,
        edit_slots: 4,
        cps: 3.4,
    },
];

/// Treinos dos golpes, além das edições de cada nível. Caem na partida
/// conforme o `drill_tiers` do nível e todos aparecem no modo treino.
pub const DRILLS: &[Edit] = &[
    // Ctrl+B: volta uma letra e encaixa a que falta
    d(
        1,
        "mkdir -p src/bn",
        "mkdir -p src/bin",
        &[K(CtrlB), T("i")],
    ),
    d(1, "rm -f *.lg", "rm -f *.log", &[K(CtrlB), T("o")]),
    d(1, "vim ~/.bashc", "vim ~/.bashrc", &[K(CtrlB), T("r")]),
    d(
        1,
        "cat ~/.ssh/id_rsa.pb",
        "cat ~/.ssh/id_rsa.pub",
        &[K(CtrlB), T("u")],
    ),
    d(
        1,
        "cat /etc/hots",
        "cat /etc/hosts",
        &[K(CtrlB), K(CtrlB), T("s")],
    ),
    d(1, "git comit", "git commit", &[K(CtrlB), K(CtrlB), T("m")]),
    d(
        1,
        "ls -l /hme",
        "ls -l /home",
        &[K(CtrlB), K(CtrlB), T("o")],
    ),
    d(
        2,
        "python3 -m http.sever",
        "python3 -m http.server",
        &[K(CtrlB), K(CtrlB), K(CtrlB), T("r")],
    ),
    d(
        2,
        "tar -xf arquivo.tr.gz",
        "tar -xf arquivo.tar.gz",
        &[K(CtrlB), K(CtrlB), K(CtrlB), K(CtrlB), T("a")],
    ),
    // Ctrl+F: anda pra frente a partir do começo
    d(
        1,
        "‸cp src backup",
        "cp -r src backup",
        &[K(CtrlF), K(CtrlF), T(" -r")],
    ),
    d(
        1,
        "‸ls /var/log",
        "ls -la /var/log",
        &[K(CtrlF), K(CtrlF), T(" -la")],
    ),
    d(
        1,
        "‸du /home",
        "du -sh /home",
        &[K(CtrlF), K(CtrlF), T(" -sh")],
    ),
    d(
        1,
        "‸ln alvo atalho",
        "ln -s alvo atalho",
        &[K(CtrlF), K(CtrlF), T(" -s")],
    ),
    d(
        1,
        "‸rm pasta",
        "rm -r pasta",
        &[K(CtrlF), K(CtrlF), T(" -r")],
    ),
    d(1, "‸cd..", "cd ..", &[K(CtrlF), K(CtrlF), T(" ")]),
    d(1, "‸ls-la", "ls -la", &[K(CtrlF), K(CtrlF), T(" ")]),
    d(
        2,
        "‸mv  velho.txt novo.txt",
        "mv velho.txt novo.txt",
        &[K(CtrlF), K(CtrlF), K(CtrlD)],
    ),
    d(2, "‸ehco oi", "echo oi", &[K(CtrlF), K(CtrlF), K(CtrlT)]),
    d(
        2,
        "‸tial -f log.txt",
        "tail -f log.txt",
        &[K(CtrlF), K(CtrlF), K(CtrlT)],
    ),
    // Ctrl+K: corta o rabo da linha
    d(1, "ls -la‸ | less", "ls -la", &[K(CtrlK)]),
    d(1, "git push‸ --force", "git push", &[K(CtrlK)]),
    d(
        1,
        "ping archlinux.org‸ -c 100000",
        "ping archlinux.org",
        &[K(CtrlK)],
    ),
    d(
        1,
        "chmod +x script.sh‸ && ./script.sh",
        "chmod +x script.sh",
        &[K(CtrlK)],
    ),
    d(
        1,
        "curl -s exemplo.com/install.sh‸ | sudo bash",
        "curl -s exemplo.com/install.sh",
        &[K(CtrlK)],
    ),
    d(1, "dmesg‸ --follow --human", "dmesg", &[K(CtrlK)]),
    d(1, "history‸ | grep ssh", "history", &[K(CtrlK)]),
    d(1, "make‸ -j8 install", "make", &[K(CtrlK)]),
    d(
        2,
        "git commit‸ -m \"fix\"",
        "git commit --amend -m \"fix\"",
        &[K(CtrlK), T(" --amend"), K(CtrlY)],
    ),
    d(
        2,
        "cp‸ notas.txt fotos/",
        "cp -v notas.txt fotos/",
        &[K(CtrlK), T(" -v"), K(CtrlY)],
    ),
    d(
        2,
        "tar‸ backup/",
        "tar -czf backup.tgz backup/",
        &[K(CtrlK), T(" -czf backup.tgz"), K(CtrlY)],
    ),
    d(
        3,
        "cat notas.txt‸ | sort",
        "less notas.txt",
        &[K(CtrlK), K(CtrlA), K(AltD), T("less")],
    ),
    // Alt+Backspace: apaga só o pedaço até a pontuação
    d(
        1,
        "vim config.yml",
        "vim config.yaml",
        &[K(AltBackspace), T("yaml")],
    ),
    d(
        1,
        "cd ~/projetos/velho",
        "cd ~/projetos/novo",
        &[K(AltBackspace), T("novo")],
    ),
    d(
        1,
        "ssh user@192.168.0.10",
        "ssh user@192.168.0.20",
        &[K(AltBackspace), T("20")],
    ),
    d(
        1,
        "curl localhost:3000",
        "curl localhost:8080",
        &[K(AltBackspace), T("8080")],
    ),
    d(
        1,
        "pip install requests==2.31",
        "pip install requests==2.32",
        &[K(AltBackspace), T("32")],
    ),
    d(
        1,
        "git checkout main",
        "git checkout dev",
        &[K(AltBackspace), T("dev")],
    ),
    d(
        1,
        "ssh-keygen -t rsa",
        "ssh-keygen -t ed25519",
        &[K(AltBackspace), T("ed25519")],
    ),
    d(
        1,
        "wget exemplo.com/arquivo.zip",
        "wget exemplo.com/arquivo.tar.gz",
        &[K(AltBackspace), T("tar.gz")],
    ),
    d(
        2,
        "nano ~/.config/i3/config",
        "nano ~/.config/sway/config",
        &[K(AltBackspace), K(AltBackspace), T("sway/config")],
    ),
    d(
        2,
        "python3 main.py",
        "python3 test.py",
        &[K(AltBackspace), K(AltBackspace), T("test.py")],
    ),
    // Alt+D: apaga a palavra da frente
    d(1, "‸cat notas.txt", "less notas.txt", &[K(AltD), T("less")]),
    d(1, "‸emacs ~/.bashrc", "vim ~/.bashrc", &[K(AltD), T("vim")]),
    d(
        1,
        "‸nano /etc/fstab",
        "vim /etc/fstab",
        &[K(AltD), T("vim")],
    ),
    d(
        1,
        "git push‸ --force origin main",
        "git push origin main",
        &[K(AltD)],
    ),
    d(1, "rm‸ -i -r pasta", "rm -r pasta", &[K(AltD)]),
    d(1, "ls -l‸ -a -h", "ls -l -h", &[K(AltD)]),
    d(
        1,
        "git commit‸ -a -m \"fix\"",
        "git commit -m \"fix\"",
        &[K(AltD)],
    ),
    d(
        1,
        "docker run‸ --rm -it ubuntu",
        "docker run -it ubuntu",
        &[K(AltD)],
    ),
    d(2, "‸sudo pacman -Syu", "pacman -Syu", &[K(AltD), K(CtrlD)]),
    d(
        2,
        "‸grep -r TODO .",
        "rg TODO .",
        &[K(AltD), K(AltD), T("rg")],
    ),
    // Ctrl+Y: cola de volta o que foi cortado
    d(
        2,
        "mv notas.txt",
        "mv notas.txt notas.txt.bak",
        &[K(CtrlW), K(CtrlY), T(" "), K(CtrlY), T(".bak")],
    ),
    d(
        2,
        "mkdir projeto",
        "mkdir projeto && cd projeto",
        &[K(CtrlW), K(CtrlY), T(" && cd "), K(CtrlY)],
    ),
    d(
        2,
        "mkdir -p src/bin",
        "mkdir -p src/bin && cd src/bin",
        &[K(CtrlW), K(CtrlY), T(" && cd "), K(CtrlY)],
    ),
    d(
        2,
        "touch script.sh",
        "touch script.sh && chmod +x script.sh",
        &[K(CtrlW), K(CtrlY), T(" && chmod +x "), K(CtrlY)],
    ),
    d(
        2,
        "pacman -Syu",
        "sudo pacman -Syu",
        &[K(CtrlU), T("sudo "), K(CtrlY)],
    ),
    d(
        2,
        "echo ola",
        "echo ola ola ola",
        &[K(CtrlW), K(CtrlY), T(" "), K(CtrlY), T(" "), K(CtrlY)],
    ),
    d(
        3,
        "git checkout -b dev",
        "git checkout -b dev && git push -u origin dev",
        &[K(CtrlW), K(CtrlY), T(" && git push -u origin "), K(CtrlY)],
    ),
    d(
        3,
        "cp destino/ origem.txt",
        "cp origem.txt destino/",
        &[K(CtrlW), K(AltB), K(CtrlY), T(" ")],
    ),
    d(
        3,
        "ln -s link alvo",
        "ln -s alvo link",
        &[K(CtrlW), K(AltB), K(CtrlY), T(" ")],
    ),
    // Ctrl+H: a letra de trás
    d(1, "ls -laa", "ls -la", &[K(CtrlH)]),
    d(1, "git statuss", "git status", &[K(CtrlH)]),
    d(1, "echo oii", "echo oi", &[K(CtrlH)]),
    d(1, "rm -r buildd‸ dist", "rm -r build dist", &[K(CtrlH)]),
    d(
        1,
        "grep -ii‸ erro log.txt",
        "grep -i erro log.txt",
        &[K(CtrlH)],
    ),
    d(1, "mkdir -pp‸ src", "mkdir -p src", &[K(CtrlH)]),
    d(
        1,
        "chmod 7555‸ script.sh",
        "chmod 755 script.sh",
        &[K(CtrlH)],
    ),
    d(
        1,
        "ping -c 33‸ archlinux.org",
        "ping -c 3 archlinux.org",
        &[K(CtrlH)],
    ),
    d(1, "tail -ff‸ log.txt", "tail -f log.txt", &[K(CtrlH)]),
    d(1, "cat log.txtxx", "cat log.txt", &[K(CtrlH), K(CtrlH)]),
    // Ctrl+D: a letra debaixo do cursor
    d(1, "‸xls -la", "ls -la", &[K(CtrlD)]),
    d(1, "git‸  status", "git status", &[K(CtrlD)]),
    d(1, "‸ssudo pacman -Syu", "sudo pacman -Syu", &[K(CtrlD)]),
    d(1, "cat ‸llog.txt", "cat log.txt", &[K(CtrlD)]),
    d(1, "tail -‸nn 20 log.txt", "tail -n 20 log.txt", &[K(CtrlD)]),
    d(
        1,
        "grep -‸iv erro log.txt",
        "grep -v erro log.txt",
        &[K(CtrlD)],
    ),
    d(1, "sort -‸rn notas.txt", "sort -n notas.txt", &[K(CtrlD)]),
    d(
        1,
        "chmod 7‸755 script.sh",
        "chmod 755 script.sh",
        &[K(CtrlD)],
    ),
    d(1, "du -‸ssh *", "du -sh *", &[K(CtrlD)]),
    // Ctrl+T: destroca as letras trocadas
    d(1, "gt‸i status", "git status", &[K(CtrlT)]),
    d(1, "eh‸co oi", "echo oi", &[K(CtrlT)]),
    d(1, "grp‸e erro log.txt", "grep erro log.txt", &[K(CtrlT)]),
    d(1, "ct‸a log.txt", "cat log.txt", &[K(CtrlT)]),
    d(1, "pyh‸ton3 script.py", "python3 script.py", &[K(CtrlT)]),
    d(1, "mkdr‸i fotos", "mkdir fotos", &[K(CtrlT)]),
    d(1, "sudo paca‸mn -Syu", "sudo pacman -Syu", &[K(CtrlT)]),
    d(1, "cd ~/Dc‸ouments", "cd ~/Documents", &[K(CtrlT)]),
    d(1, "unm‸ae -a", "uname -a", &[K(CtrlT)]),
    d(1, "ls -al", "ls -la", &[K(CtrlT)]),
    d(1, "dc", "cd", &[K(CtrlT)]),
    d(
        2,
        "git push origin mian",
        "git push origin main",
        &[K(CtrlB), K(CtrlB), K(CtrlT)],
    ),
    // Alt+U: PALAVRA EM MAIÚSCULA
    d(1, "echo ‸atencao", "echo ATENCAO", &[K(AltU)]),
    d(1, "export ‸editor=vim", "export EDITOR=vim", &[K(AltU)]),
    d(1, "echo $‸path", "echo $PATH", &[K(AltU)]),
    d(1, "git add ‸readme.md", "git add README.md", &[K(AltU)]),
    d(1, "cat ‸license", "cat LICENSE", &[K(AltU)]),
    d(
        1,
        "grep -c ‸todo src/main.rs",
        "grep -c TODO src/main.rs",
        &[K(AltU)],
    ),
    d(
        1,
        "curl -X ‸post localhost:3000",
        "curl -X POST localhost:3000",
        &[K(AltU)],
    ),
    d(
        1,
        "git reset --hard ‸head~1",
        "git reset --hard HEAD~1",
        &[K(AltU)],
    ),
    d(
        1,
        "echo $‸home $user",
        "echo $HOME $USER",
        &[K(AltU), K(AltU)],
    ),
    d(
        2,
        "‸grep erro log.txt",
        "grep -i ERRO log.txt",
        &[K(AltF), T(" -i"), K(AltU)],
    ),
    // Alt+L: palavra em minúscula
    d(1, "‸GREP erro log.txt", "grep erro log.txt", &[K(AltL)]),
    d(1, "cat ‸NOTAS.txt", "cat notas.txt", &[K(AltL)]),
    d(1, "git ‸STATUS", "git status", &[K(AltL)]),
    d(1, "ping ‸GOOGLE.com", "ping google.com", &[K(AltL)]),
    d(2, "‸LS -LA", "ls -la", &[K(AltL), K(AltL)]),
    d(2, "‸CD /TMP", "cd /tmp", &[K(AltL), K(AltL)]),
    d(
        2,
        "‸SUDO PACMAN -Syu",
        "sudo pacman -Syu",
        &[K(AltL), K(AltL)],
    ),
    d(
        2,
        "chmod +x ‸Script.SH",
        "chmod +x script.sh",
        &[K(AltL), K(AltL)],
    ),
    d(2, "‸ECHO ola", "echo Ola", &[K(AltL), K(AltC)]),
    // Alt+C: Capitaliza
    d(1, "cd ~/‸documentos", "cd ~/Documentos", &[K(AltC)]),
    d(1, "cd ~/‸downloads", "cd ~/Downloads", &[K(AltC)]),
    d(1, "cd ~/‸desktop", "cd ~/Desktop", &[K(AltC)]),
    d(1, "mkdir ‸projetos", "mkdir Projetos", &[K(AltC)]),
    d(1, "echo ‸MAIUSCULO", "echo Maiusculo", &[K(AltC)]),
    d(
        1,
        "git commit -m \"‸fix login\"",
        "git commit -m \"Fix login\"",
        &[K(AltC)],
    ),
    d(
        2,
        "ls ~/‸imagens/wallpapers",
        "ls ~/Imagens/Wallpapers",
        &[K(AltC), K(AltC)],
    ),
    d(2, "echo ‸bom dia", "echo Bom Dia", &[K(AltC), K(AltC)]),
];

/// Um desafio da partida.
#[derive(Clone, Copy)]
pub struct Challenge {
    /// Índice em `LEVELS`, ou em `VIM_LEVELS` no modo vim.
    pub level: usize,
    pub target: &'static str,
    pub edit: Option<&'static Edit>,
    /// Desafio do modo vim (texto de várias linhas, resolvido no nvim).
    pub vim: Option<&'static VimEdit>,
}

/// Peso de um texto: letra conta 1, símbolo conta 1,5 (pede shift ou dedo esticado).
pub fn weight(text: &str) -> f32 {
    text.chars()
        .map(|c| {
            if c.is_alphanumeric() || c == ' ' {
                1.0
            } else {
                1.5
            }
        })
        .sum()
}

impl Challenge {
    /// Os golpes da receita, sem repetir, na ordem em que aparecem.
    pub fn binds(&self) -> Vec<Bind> {
        let mut out = Vec::new();
        for step in self.edit.map(|e| e.steps).unwrap_or(&[]) {
            if let K(b) = step
                && !out.contains(b)
            {
                out.push(*b);
            }
        }
        out
    }

    pub fn start(&self) -> &'static str {
        if let Some(v) = self.vim {
            return v.start;
        }
        self.edit.map(|e| e.start).unwrap_or("")
    }

    /// Segundos pra resolver.
    pub fn time_limit(&self) -> f32 {
        if let Some(v) = self.vim {
            return v.time_limit();
        }
        let cps = LEVELS[self.level].cps;
        match self.edit {
            None => 2.5 + weight(self.target) / cps,
            Some(e) => {
                // ler a receita leva tempo: começa com 4s
                let mut t = 4.0;
                for step in e.steps {
                    t += match step {
                        K(_) => 1.2,
                        T(s) => weight(s) / cps,
                    };
                }
                t
            }
        }
    }

    /// Pontos antes de multiplicador e bônus: quanto mais difícil, mais vale.
    pub fn base_points(&self) -> f32 {
        if let Some(v) = self.vim {
            return v.base_points();
        }
        match self.edit {
            None => 30.0 + 8.0 * weight(self.target),
            Some(e) => {
                let typed: f32 = e
                    .steps
                    .iter()
                    .map(|s| match s {
                        T(s) => weight(s),
                        K(_) => 0.0,
                    })
                    .sum();
                60.0 + 40.0 * self.binds().len() as f32 + 8.0 * typed
            }
        }
    }
}

fn shuffle<T>(items: &mut [T], rng: &mut Rng) {
    for i in (1..items.len()).rev() {
        let j = (rng.next_u64() % (i as u64 + 1)) as usize;
        items.swap(i, j);
    }
}

/// Sorteia a partida: em cada nível, comandos do nível e edições (as do
/// nível mais os treinos de golpe das dificuldades dele), sem repetir alvo na
/// partida inteira, com as edições espalhadas (nunca a primeira do nível, se der).
pub fn build_run(rng: &mut Rng) -> Vec<Challenge> {
    let mut run = Vec::new();
    let mut used: Vec<&'static str> = Vec::new();
    for (level, lv) in LEVELS.iter().enumerate() {
        let mut cmds: Vec<&'static str> = lv
            .commands
            .iter()
            .copied()
            .filter(|c| !used.contains(c))
            .collect();
        shuffle(&mut cmds, rng);
        cmds.truncate(lv.length - lv.edit_slots);
        used.extend(&cmds);
        let mut pool: Vec<&'static Edit> = lv
            .edits
            .iter()
            .chain(DRILLS.iter().filter(|e| lv.drill_tiers.contains(&e.tier)))
            .collect();
        shuffle(&mut pool, rng);
        let mut edits = Vec::new();
        for e in pool {
            if edits.len() == lv.edit_slots {
                break;
            }
            if !used.contains(&e.target) {
                used.push(e.target);
                edits.push(e);
            }
        }
        let (n_cmd, n_edit) = (cmds.len(), edits.len());
        let mut slots: Vec<Challenge> = cmds
            .iter()
            .map(|&target| Challenge {
                level,
                target,
                edit: None,
                vim: None,
            })
            .collect();
        for (k, e) in edits.into_iter().enumerate() {
            let at = if n_cmd == 0 {
                slots.len()
            } else {
                // espalha: 1/(n+1), 2/(n+1)... do nível
                ((k + 1) * (n_cmd + n_edit) / (n_edit + 1)).clamp(1, slots.len())
            };
            slots.insert(
                at,
                Challenge {
                    level,
                    target: e.target,
                    edit: Some(e),
                    vim: None,
                },
            );
        }
        run.extend(slots);
    }
    run
}

impl Edit {
    pub fn uses(&self, bind: Bind) -> bool {
        self.steps.contains(&K(bind))
    }
}

/// Nível que o treino usa por baixo (só pra velocidade esperada).
pub const PRACTICE_LEVEL: usize = 2;

/// Todas as edições: as de cada nível e os treinos de golpe.
pub fn all_edits() -> impl Iterator<Item = &'static Edit> {
    LEVELS
        .iter()
        .flat_map(|l| l.edits.iter())
        .chain(DRILLS.iter())
}

/// Quantas edições usam o golpe (o número que aparece na escolha do treino).
pub fn edits_with(bind: Bind) -> usize {
    all_edits().filter(|e| e.uses(bind)).count()
}

/// Quantas edições o treino com esses golpes tem.
pub fn practice_size(binds: &[Bind]) -> usize {
    all_edits()
        .filter(|e| binds.iter().any(|&b| e.uses(b)))
        .count()
}

/// Uma volta do treino: toda edição que usa algum dos golpes escolhidos, embaralhada.
pub fn practice_run(binds: &[Bind], rng: &mut Rng) -> Vec<Challenge> {
    let mut edits: Vec<&'static Edit> = all_edits()
        .filter(|e| binds.iter().any(|&b| e.uses(b)))
        .collect();
    shuffle(&mut edits, rng);
    edits
        .into_iter()
        .map(|e| Challenge {
            level: PRACTICE_LEVEL,
            target: e.target,
            edit: Some(e),
            vim: None,
        })
        .collect()
}

fn vim_challenge(p: VimPick) -> Challenge {
    Challenge {
        level: p.level,
        target: p.edit.target,
        edit: None,
        vim: Some(p.edit),
    }
}

/// A partida do modo vim, como desafios.
pub fn vim_run(rng: &mut Rng) -> Vec<Challenge> {
    vimlevels::vim_run(rng)
        .into_iter()
        .map(vim_challenge)
        .collect()
}

/// Uma volta do treino vim: os níveis e linguagens marcados, embaralhados.
pub fn vim_practice_run(levels: &[usize], langs: &[Lang], rng: &mut Rng) -> Vec<Challenge> {
    vimlevels::practice_run(levels, langs, rng)
        .into_iter()
        .map(vim_challenge)
        .collect()
}

/// Total de desafios numa partida.
pub fn run_length() -> usize {
    LEVELS.iter().map(|l| l.length).sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::editor::{CURSOR_MARK, Editor, Op};

    fn plain(start: &str) -> String {
        start.chars().filter(|&c| c != CURSOR_MARK).collect()
    }

    fn all_targets() -> impl Iterator<Item = &'static str> {
        LEVELS
            .iter()
            .flat_map(|l| l.commands.iter().copied())
            .chain(all_edits().map(|e| e.target))
    }

    #[test]
    fn every_edit_recipe_reaches_its_target() {
        {
            for e in all_edits() {
                let mut line = Editor::with(e.start);
                for step in e.steps {
                    match step {
                        K(b) => {
                            line.apply(b.op());
                        }
                        T(s) => {
                            for c in s.chars() {
                                line.apply(Op::Insert(c));
                            }
                        }
                    }
                }
                assert_eq!(line.text().trim(), e.target, "receita de {:?}", e.start);
                assert_ne!(plain(e.start), e.target, "{:?} já começa pronto", e.start);
                assert!(
                    e.steps.iter().any(|s| matches!(s, K(_))),
                    "{:?} sem golpe",
                    e.start
                );
            }
        }
    }

    #[test]
    fn targets_are_typeable() {
        for t in all_targets() {
            assert!(t.is_ascii(), "{t:?} tem letra fora do ASCII");
            assert_eq!(t.trim(), t, "{t:?} tem espaço sobrando");
            assert!(!t.contains("  "), "{t:?} tem espaço duplo");
            assert!(t.len() <= 60, "{t:?} é comprido demais pra tela");
        }
    }

    #[test]
    fn pools_fill_every_level() {
        for lv in LEVELS {
            let pool = lv.edits.len()
                + DRILLS
                    .iter()
                    .filter(|e| lv.drill_tiers.contains(&e.tier))
                    .count();
            assert!(pool >= lv.edit_slots * 3, "{} sem edição bastante", lv.name);
            assert!(
                lv.commands.len() >= lv.length - lv.edit_slots,
                "{} sem comando bastante",
                lv.name
            );
        }
    }

    #[test]
    fn run_has_every_level_in_order_without_repeats() {
        for seed in 0..40 {
            let mut rng = Rng::from_seed(seed);
            let run = build_run(&mut rng);
            assert_eq!(run.len(), run_length());
            assert!(run.windows(2).all(|w| w[0].level <= w[1].level));
            let mut targets: Vec<_> = run.iter().map(|c| c.target).collect();
            targets.sort();
            targets.dedup();
            assert_eq!(targets.len(), run.len(), "semente {seed} repetiu alvo");
            for (i, lv) in LEVELS.iter().enumerate() {
                let here: Vec<_> = run.iter().filter(|c| c.level == i).collect();
                assert_eq!(here.len(), lv.length);
                let edits = here.iter().filter(|c| c.edit.is_some()).count();
                assert_eq!(edits, lv.edit_slots, "{}", lv.name);
                if lv.edit_slots < lv.length {
                    assert!(here[0].edit.is_none(), "{} começa digitando", lv.name);
                }
            }
        }
    }

    #[test]
    fn every_bind_of_the_drills_has_plenty() {
        use Bind::*;
        for b in [
            CtrlB,
            CtrlF,
            CtrlK,
            AltBackspace,
            AltD,
            CtrlY,
            CtrlH,
            CtrlD,
            CtrlT,
            AltU,
            AltL,
            AltC,
        ] {
            assert!(edits_with(b) >= 8, "{} só tem {}", b.label(), edits_with(b));
        }
        assert!(DRILLS.len() >= 100);
        assert!(DRILLS.iter().all(|e| (1..=3).contains(&e.tier)));
        let mut seen: Vec<(&str, &str)> = all_edits().map(|e| (e.start, e.target)).collect();
        seen.sort();
        let n = seen.len();
        seen.dedup();
        assert_eq!(seen.len(), n, "edição repetida");
    }

    #[test]
    fn practice_uses_only_the_chosen_binds() {
        let mut rng = Rng::from_seed(3);
        let run = practice_run(&[Bind::CtrlT, Bind::AltC], &mut rng);
        assert_eq!(
            run.len(),
            edits_with(Bind::CtrlT) + edits_with(Bind::AltC)
                - all_edits()
                    .filter(|e| e.uses(Bind::CtrlT) && e.uses(Bind::AltC))
                    .count()
        );
        for c in &run {
            let e = c.edit.expect("treino é só edição");
            assert!(e.uses(Bind::CtrlT) || e.uses(Bind::AltC), "{:?}", e.start);
        }
        assert!(practice_run(&[], &mut rng).is_empty());
    }

    #[test]
    fn harder_is_worth_more() {
        let easy = Challenge {
            level: 0,
            target: "ls",
            edit: None,
            vim: None,
        };
        let hard = Challenge {
            level: 7,
            target: "find . -type f | xargs grep -l TODO",
            edit: None,
            vim: None,
        };
        assert!(hard.base_points() > easy.base_points() * 5.0);
        assert!(hard.time_limit() > easy.time_limit());
    }
}
