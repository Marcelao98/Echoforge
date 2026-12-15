# Echoforge 2 — plano

> **A voz dos seus NPCs, a um botão de distância.**

Escrito em 15/12/2026. Substitui o Echoforge 1 (o site com a mesa de som), que continua no ar até o 2 sair.
Como o sistema é dividido e por quê: [ARQUITETURA.md](ARQUITETURA.md).

## Visão

**Pra quem:** primeiro o Marcelo e a mesa dele, no Fedora. Windows e outros mestres depois, com o mesmo motor,
quando a versão dele estiver redonda.

**A regra de tudo:** uma funcionalidade só entra se ajuda o mestre a dar voz a um NPC **mais rápido, no meio da
sessão**. Se precisar explicar, está difícil demais.

**Promessas:** grátis, sem conta, sem anúncio, sem "versão pro"; funciona sem internet; a voz não sai do computador;
sem IA dentro do app; português primeiro.

## Stack (resumo)

Tauri 2 · tela em React + TypeScript + Vite · motor de som em Rust (`forja-dsp`, puro) · PipeWire nativo (o app
**é** o microfone "Echoforge") · Signalsmith Stretch (tom e timbre) · RNNoise (ruído) · Opus/Ogg (áudio do WhatsApp) ·
dados em JSON local. Detalhes e as alternativas descartadas na seção 5 da arquitetura.

## Marcos

Cada marco entrega algo que o Marcelo **usa**, e termina num checkpoint (⏸): eu mostro, ele testa, ele aprova.
Cada sessão faz uma etapa e escreve a entrada no `docs/JORNAL.md`. O código vai numa branch até a versão 1.

### M0 — Provas técnicas (riscos primeiro)

Pequenos programas descartáveis pra responder as perguntas que podem mudar a arquitetura:

1. O crate `signalsmith-stretch` expõe timbre (formantes)? Qual o atraso com bloco de 40, 60 e 80 ms, e como soa?
2. Um nó PipeWire "Echoforge" criado pelo Rust aparece como microfone no Discord e no WhatsApp Web?
3. O portal de atalhos globais funciona no GNOME/KDE do Marcelo, com apertar **e soltar**?

⏸ **Pronto quando:** as três respostas estão no JORNAL, com números, e a arquitetura foi ajustada se precisou.

### M1 — Áudio pro WhatsApp

O primeiro uso de verdade: gravar um áudio com voz de orc e mandar no WhatsApp.

1. `forja-dsp` com a cadeia de tom/timbre, EQ, brasa, eco, sala, volume e limitador; testes com sinal sintético.
2. `forja-cli render entrada.wav saida.ogg --voz orc`.
3. Catálogo em `catalogo/params.json` gerando TS e Rust.
4. Tela mínima no Tauri: escolher a voz, gravar, ouvir, trocar a voz e ouvir de novo sem regravar, salvar `.ogg`.

⏸ **Pronto quando:** o Marcelo grava, escolhe entre as 12 vozes e manda o `.ogg` no WhatsApp, e ele toca como
mensagem de voz.

### M2 — Ao vivo

1. Os efeitos que faltam (portão, robô, multidão, bits, rádio, abafar).
2. Nó "Echoforge" no PipeWire, thread de áudio sem trava, medidores, contador de falhas.
3. Trocar de voz falando, sem clique.
4. Teste de integração no CI com PipeWire de teste (tom e atraso).

⏸ **Pronto quando:** o Marcelo fala no Discord como orc, troca pra fada no meio da frase, e o atraso medido está
dentro da meta (≤ 60 ms; aceitável até 80).

### M3 — Os NPCs

1. Campanhas, NPCs e cenas salvos em arquivo (com cópia de segurança).
2. Criador por perguntas (regras em `src/core`, testadas).
3. A tela nova: os NPCs da campanha, o modo cena, a voz normal; modo avançado com a mesa completa.

⏸ **Pronto quando:** o Marcelo cria a campanha dele, três NPCs pelo criador e uma cena, sem eu explicar nada.

### M4 — Na mesa

1. Atalhos globais 1–9, voz normal, segurar pra falar.
2. Ambiente da cena, redução de ruído, ícone na bandeja.
3. Uma sessão de verdade com a mesa dele; o que incomodar vira a lista da rodada seguinte.

⏸ **Pronto quando:** passou uma sessão inteira sem atrapalhar.

### M5 — Empacotar e compartilhar

1. RPM pro Fedora e AppImage, pelo GitHub Actions.
2. Exportar/importar pacotes de vozes; umas 20 vozes prontas.

⏸ **Pronto quando:** o Marcelo instala pelo RPM num Fedora limpo e funciona.

### Depois

Windows (mesmo motor pelo `cpal`, mais o driver do microfone virtual: ver a pesquisa de 15/12, Virtual-Audio-Driver
assinado pela SignPath Foundation, ou a licença do VB-CABLE), instalador assinado, site de download, outros mestres,
Foundry VTT, voz por jogador, Stream Deck, ponte com a Natty, MCP de volta.

## Como cada etapa é feita

- **Medir antes e depois** (atraso, CPU, testes) e uma mudança por vez.
- Antes de enviar: `cargo test`, `npm test`, `npm run typecheck`; em mudança de som, os testes de ouro.
- Erro sempre com código e mensagem em português; nada de erro engolido.
- Mudou o desenho? Atualiza a [ARQUITETURA.md](ARQUITETURA.md) (e a tabela de decisões) no mesmo commit.
