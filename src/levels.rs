//! O conteúdo: os níveis, os comandos de cada um e os desafios de edição.
//!
//! Dois tipos de desafio:
//! - digitar: o comando aparece e você digita igualzinho.
//! - editar: a linha já vem escrita (com o cursor em algum lugar) e você tem
//!   que deixar ela igual ao alvo. Os golpes da receita valem combo.

use crate::{editor::Bind, juice::Rng};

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
}

pub struct Level {
    pub name: &'static str,
    pub tagline: &'static str,
    pub commands: &'static [&'static str],
    pub edits: &'static [Edit],
    /// Quantos desafios o nível tem, e quantos deles são de edição.
    pub length: usize,
    pub edit_slots: usize,
    /// Velocidade esperada, em letras por segundo.
    pub cps: f32,
}

const fn ed(start: &'static str, target: &'static str, steps: &'static [Step]) -> Edit {
    Edit {
        start,
        target,
        steps,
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
        length: 8,
        edit_slots: 8,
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
        length: 9,
        edit_slots: 2,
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
        length: 9,
        edit_slots: 2,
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
        length: 9,
        edit_slots: 3,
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
        length: 9,
        edit_slots: 3,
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
        length: 10,
        edit_slots: 3,
        cps: 3.4,
    },
];

/// Um desafio da partida.
#[derive(Clone, Copy)]
pub struct Challenge {
    pub level: usize,
    pub target: &'static str,
    pub edit: Option<&'static Edit>,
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
        self.edit.map(|e| e.start).unwrap_or("")
    }

    /// Segundos pra resolver.
    pub fn time_limit(&self) -> f32 {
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

/// Sorteia a partida: em cada nível, comandos e edições do próprio nível,
/// sem repetir, com as edições espalhadas (nunca a primeira do nível, se der).
pub fn build_run(rng: &mut Rng) -> Vec<Challenge> {
    let mut run = Vec::new();
    for (level, lv) in LEVELS.iter().enumerate() {
        let mut cmds: Vec<&'static str> = lv.commands.to_vec();
        let mut edits: Vec<&'static Edit> = lv.edits.iter().collect();
        shuffle(&mut cmds, rng);
        shuffle(&mut edits, rng);
        let n_edit = lv.edit_slots.min(edits.len());
        let n_cmd = (lv.length - n_edit).min(cmds.len());
        let mut slots: Vec<Challenge> = cmds[..n_cmd]
            .iter()
            .map(|&target| Challenge {
                level,
                target,
                edit: None,
            })
            .collect();
        for (k, e) in edits[..n_edit].iter().enumerate() {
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
                },
            );
        }
        run.extend(slots);
    }
    run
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
        LEVELS.iter().flat_map(|l| {
            l.commands
                .iter()
                .copied()
                .chain(l.edits.iter().map(|e| e.target))
        })
    }

    #[test]
    fn every_edit_recipe_reaches_its_target() {
        for lv in LEVELS {
            for e in lv.edits {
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
            assert!(
                lv.edits.len() >= lv.edit_slots,
                "{} sem edição bastante",
                lv.name
            );
            assert!(
                lv.commands.len() >= lv.length - lv.edit_slots,
                "{} sem comando bastante",
                lv.name
            );
        }
    }

    #[test]
    fn run_has_every_level_in_order_without_repeats() {
        let mut rng = Rng::from_seed(7);
        let run = build_run(&mut rng);
        assert_eq!(run.len(), run_length());
        assert!(run.windows(2).all(|w| w[0].level <= w[1].level));
        for (i, lv) in LEVELS.iter().enumerate() {
            let here: Vec<_> = run.iter().filter(|c| c.level == i).collect();
            assert_eq!(here.len(), lv.length);
            let edits = here.iter().filter(|c| c.edit.is_some()).count();
            assert_eq!(edits, lv.edit_slots, "{}", lv.name);
            if lv.edit_slots < lv.length {
                assert!(here[0].edit.is_none(), "{} começa digitando", lv.name);
            }
            let mut targets: Vec<_> = here.iter().map(|c| c.target).collect();
            targets.sort();
            targets.dedup();
            assert_eq!(targets.len(), lv.length, "{} repetiu", lv.name);
        }
    }

    #[test]
    fn harder_is_worth_more() {
        let easy = Challenge {
            level: 0,
            target: "ls",
            edit: None,
        };
        let hard = Challenge {
            level: 7,
            target: "find . -type f | xargs grep -l TODO",
            edit: None,
        };
        assert!(hard.base_points() > easy.base_points() * 5.0);
        assert!(hard.time_limit() > easy.time_limit());
    }
}
