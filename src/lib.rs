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
