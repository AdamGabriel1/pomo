//! Máquina de estados do Pomodoro: foco, pausa curta e pausa longa.

use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Fase {
    Foco,
    PausaCurta,
    PausaLonga,
}

#[derive(Debug, Clone, Copy)]
pub struct Config {
    pub foco: Duration,
    pub pausa_curta: Duration,
    pub pausa_longa: Duration,
    /// Depois de quantos focos vem a pausa longa.
    pub focos_ate_pausa_longa: u32,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            foco: Duration::from_secs(25 * 60),
            pausa_curta: Duration::from_secs(5 * 60),
            pausa_longa: Duration::from_secs(15 * 60),
            focos_ate_pausa_longa: 4,
        }
    }
}

#[derive(Debug)]
pub struct Ciclo {
    pub config: Config,
    pub fase: Fase,
    /// Focos concluídos desde o início.
    pub focos_concluidos: u32,
}

impl Ciclo {
    pub fn novo(config: Config) -> Self {
        Self { config, fase: Fase::Foco, focos_concluidos: 0 }
    }

    pub fn duracao(&self) -> Duration {
        match self.fase {
            Fase::Foco => self.config.foco,
            Fase::PausaCurta => self.config.pausa_curta,
            Fase::PausaLonga => self.config.pausa_longa,
        }
    }

    /// Chamado quando a fase atual termina. Devolve a próxima fase.
    pub fn avancar(&mut self) -> Fase {
        self.fase = match self.fase {
            Fase::Foco => {
                self.focos_concluidos += 1;
                if self.focos_concluidos % self.config.focos_ate_pausa_longa == 0 {
                    Fase::PausaLonga
                } else {
                    Fase::PausaCurta
                }
            }
            Fase::PausaCurta | Fase::PausaLonga => Fase::Foco,
        };
        self.fase
    }
}

pub fn descrever(fase: Fase) -> &'static str {
    match fase {
        Fase::Foco => "foco",
        Fase::PausaCurta => "pausa curta",
        Fase::PausaLonga => "pausa longa",
    }
}

/// Formata a duração restante como MM:SS.
pub fn formatar(d: Duration) -> String {
    let s = d.as_secs();
    format!("{:02}:{:02}", s / 60, s % 60)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn ciclo_completo_com_pausa_longa_no_quarto_foco() {
        let mut c = Ciclo::novo(Config::default());
        let mut fases = vec![];
        for _ in 0..8 {
            fases.push(c.avancar());
        }
        assert_eq!(fases[0], Fase::PausaCurta); // após 1º foco
        assert_eq!(fases[1], Fase::Foco);
        assert_eq!(fases[6], Fase::PausaLonga); // após 4º foco
        assert_eq!(c.focos_concluidos, 4);
    }

    #[test]
    fn formata_minutos_e_segundos() {
        assert_eq!(formatar(Duration::from_secs(25 * 60)), "25:00");
        assert_eq!(formatar(Duration::from_secs(65)), "01:05");
    }
}

/// Registro de focos concluídos, uma linha por foco: `AAAA-MM-DD<TAB>minutos`.
pub mod registro {
    use std::fs::{self, OpenOptions};
    use std::io::{self, Write};
    use std::path::{Path, PathBuf};

    /// Caminho padrão: $POMO_FILE, ou ~/.local/share/pomo/sessoes.tsv.
    pub fn caminho_padrao() -> PathBuf {
        if let Ok(p) = std::env::var("POMO_FILE") {
            return PathBuf::from(p);
        }
        let base = std::env::var("XDG_DATA_HOME")
            .map(PathBuf::from)
            .or_else(|_| std::env::var("HOME").map(|h| PathBuf::from(h).join(".local/share")))
            .unwrap_or_else(|_| PathBuf::from("."));
        base.join("pomo").join("sessoes.tsv")
    }

    pub fn registrar(caminho: &Path, data: &str, minutos: u32) -> io::Result<()> {
        if let Some(p) = caminho.parent() {
            fs::create_dir_all(p)?;
        }
        let mut f = OpenOptions::new().create(true).append(true).open(caminho)?;
        writeln!(f, "{data}\t{minutos}")
    }

    /// Soma os minutos de focos de uma data (AAAA-MM-DD). Linhas inválidas são ignoradas.
    pub fn total_do_dia(conteudo: &str, data: &str) -> u32 {
        conteudo
            .lines()
            .filter_map(|l| l.split_once('\t'))
            .filter(|(d, _)| *d == data)
            .filter_map(|(_, m)| m.trim().parse::<u32>().ok())
            .sum()
    }

    pub fn ler(caminho: &Path) -> io::Result<String> {
        match fs::read_to_string(caminho) {
            Ok(s) => Ok(s),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(String::new()),
            Err(e) => Err(e),
        }
    }

    #[cfg(test)]
    mod testes {
        use super::*;

        #[test]
        fn soma_do_dia_ignora_outros_dias_e_lixo() {
            let c = "2026-06-01\t25\n2026-06-02\t50\nlixo\n2026-06-01\tx\n2026-06-01\t25\n";
            assert_eq!(total_do_dia(c, "2026-06-01"), 50);
            assert_eq!(total_do_dia(c, "2026-07-01"), 0);
        }

        #[test]
        fn registrar_acumula_no_arquivo() {
            let dir = std::env::temp_dir().join(format!("pomo-reg-{}", std::process::id()));
            let _ = fs::remove_dir_all(&dir);
            let caminho = dir.join("s.tsv");
            registrar(&caminho, "2026-06-01", 25).unwrap();
            registrar(&caminho, "2026-06-01", 25).unwrap();
            assert_eq!(total_do_dia(&ler(&caminho).unwrap(), "2026-06-01"), 50);
            fs::remove_dir_all(&dir).unwrap();
        }
    }
}
