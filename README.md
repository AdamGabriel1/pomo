# pomo

Temporizador Pomodoro para o terminal: 25 minutos de foco, 5 de pausa curta e, a cada 4 focos, 15 de pausa longa. Usa `notify-send` quando disponível, para mostrar notificações no desktop.

```sh
cargo run              # ciclo padrão
cargo run -- --teste   # 5s de foco, 2s e 3s de pausa, para testar
```

Ctrl+C encerra. O ciclo não é salvo: fechar o programa zera a contagem.

Testes: `cargo test`.
