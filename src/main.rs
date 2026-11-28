use std::process::{Command, ExitCode};
use std::thread;
use std::time::{Duration, Instant};

use pomo::{descrever, formatar, registro, Ciclo, Config};

fn notificar(texto: &str) {
    // Usa notify-send se existir; caso contrário, só imprime.
    let _ = Command::new("notify-send").arg("pomo").arg(texto).status();
    println!("\x07{texto}");
}

fn hoje() -> String {
    // Data local via `date`, para não depender de crate de tempo.
    std::process::Command::new("date")
        .arg("+%Y-%m-%d")
        .output()
        .ok()
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|| "1970-01-01".into())
}

fn main() -> ExitCode {
    let mut config = Config::default();
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "-h" || a == "--help") {
        println!("uso: pomo [--teste]  |  pomo hoje\n  --teste  usa 5s de foco e 2s de pausa para testar\n  hoje     mostra os minutos de foco registrados hoje");
        return ExitCode::SUCCESS;
    }
    if args.first().map(String::as_str) == Some("hoje") {
        let conteudo = registro::ler(&registro::caminho_padrao()).unwrap_or_default();
        println!("foco hoje: {} min", registro::total_do_dia(&conteudo, &hoje()));
        return ExitCode::SUCCESS;
    }
    if args.iter().any(|a| a == "--teste") {
        config.foco = Duration::from_secs(5);
        config.pausa_curta = Duration::from_secs(2);
        config.pausa_longa = Duration::from_secs(3);
    }

    let mut ciclo = Ciclo::novo(config);
    println!("pomo iniciado. Ctrl+C para sair.");
    loop {
        let fase = ciclo.fase;
        let total = ciclo.duracao();
        notificar(&format!("começou: {}", descrever(fase)));
        let inicio = Instant::now();
        while inicio.elapsed() < total {
            let restante = total - inicio.elapsed();
            print!("\r{} {:<12} {}   ", formatar(restante), descrever(fase), "");
            let _ = std::io::Write::flush(&mut std::io::stdout());
            thread::sleep(Duration::from_millis(500));
        }
        println!();
        if fase == pomo::Fase::Foco {
            let minutos = (total.as_secs() / 60) as u32;
            if let Err(e) = registro::registrar(&registro::caminho_padrao(), &hoje(), minutos) {
                eprintln!("aviso: não foi possível registrar o foco: {e}");
            }
        }
        let proxima = ciclo.avancar();
        notificar(&format!("fim de {}. Próximo: {}", descrever(fase), descrever(proxima)));
    }
}
