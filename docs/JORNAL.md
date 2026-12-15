# Jornal do Echoforge 2

A entrada mais nova fica em cima. Modelo: **O que foi feito · Números · Decisões · Onde parou · Próximo passo.**

## 15/12/2026 — Plano, arquitetura e M0 (provas)

**O que foi feito.** Visão e plano (`PLANO.md`), arquitetura (`ARQUITETURA.md`) e as três provas do M0 em `spikes/`
(`M0-PROVAS.md`). Pesquisa do que dá pra reaproveitar de outros projetos (tabela no `M0-PROVAS.md`).

**Números (nuvem, PipeWire 1.0.5 de teste).** Signalsmith pelo crate: timbre funciona; atraso = bloco; CPU ~1%.
Ponta a ponta microfone → Echoforge: 49 ms (bloco 40) e 69 ms (bloco 60), zero falhas.

**Decisões.** Versão 1 pro Marcelo, no Fedora. Tauri continua (o motivo do KOFStation pra descartá-lo, WebRTC no
WebKitGTK, não vale aqui porque a tela não toca áudio). Motor em Rust, o app é o próprio microfone no PipeWire.
Regras novas do motor: captura pelo nome, fila limitada, tamanho pedido pelo PipeWire.

**Onde parou.** ⏸ Checkpoint do M0: falta o Marcelo rodar o roteiro no PC (qual bloco soa bem, o Echoforge no
Discord e no WhatsApp Web, os atalhos e a versão do GNOME/KDE).

**Próximo passo.** Com as respostas, ajustar a arquitetura se precisar e começar o M1 (áudio pro WhatsApp).
