# Provas do M0 (descartáveis)

Programas pequenos pra responder as perguntas do M0 ([docs/M0-PROVAS.md](../docs/M0-PROVAS.md)). Não são o app:
quando o M1 começar, o que prestar vai pra `crates/` e esta pasta sai.

Precisa de Rust e, no Fedora: `sudo dnf install pipewire-devel clang`.

| Pasta | Pergunta | Rodar |
|---|---|---|
| `stretch/` | Tom e timbre funcionam? Quanto atraso e CPU por bloco? | `cargo run --release -- sua-voz.wav` |
| `pwnode/` | O app vira um microfone "Echoforge" no PipeWire? | `cargo run --release` |
| `atalhos/` | Atalho global com o Discord em foco, apertar e soltar? | `cargo run --release` |
