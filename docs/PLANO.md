# Echoforge 2 — plano

> **A voz dos seus NPCs, a um botão de distância.**

Escrito em 15/12/2026. Substitui o Echoforge 1 (o site com a mesa de som), que continua no ar até o 2 sair.

## Para quem e por quê

**Quem usa:** o mestre de RPG de mesa que joga pelo Discord (e, depois, os jogadores, com a voz do próprio personagem).
Ele não entende de áudio e não vai ler manual.

**O problema:** o Voicemod e similares são feitos pra streamer e zoeira. A tela é poluída, tem conta, anúncio e
empurram a versão paga o tempo todo. E nada ali pensa em NPC, cena e troca rápida no meio da sessão.

**A regra de tudo:** uma funcionalidade só entra se ajuda o mestre a dar voz a um NPC **mais rápido, no meio da
sessão**. Se precisar explicar, está difícil demais.

**Promessas (não negociáveis):**

- Instala com dois cliques no Windows e já vem com tudo, microfone virtual incluso.
- Grátis, sem conta, sem anúncio, sem "versão pro". Funciona sem internet.
- A voz não sai do computador. Sem IA dentro do app.
- Português primeiro.

## Os quatro momentos de uso

1. **Instalar e configurar (uma vez):** instalador → assistente de 3 telas (microfone, "me ouvir", Discord) → pronto.
2. **Preparar a sessão (fora da mesa):** criar os NPCs da campanha respondendo perguntas, montar as cenas.
3. **Durante a sessão:** trocar de voz por atalho com o Discord em primeiro plano; segurar pra falar como o dragão.
4. **Entre mestres:** exportar e importar pacotes de vozes ("NPCs de Curse of Strahd").

## As funcionalidades da versão 1

| O quê | Como funciona |
|---|---|
| **NPCs por campanha** | Cada NPC tem nome, emoji ou imagem, anotação ("fala devagar, bêbado") e a voz. Agrupados por campanha. |
| **Criador por perguntas** | Criatura, tamanho, idade, jeito (rouco, nasal, sussurrado…). Regras transformam as respostas nos ajustes de som. A mesa completa fica no modo avançado. |
| **Modo cena** | Os 3 a 9 NPCs da cena nas teclas 1–9 (atalho global, funciona com o Discord em foco). |
| **Voz normal** | Uma tecla volta pra voz do mestre narrando. |
| **Segurar pra falar** | Segura a tecla, sai a voz; solta, volta à anterior. |
| **Ambiente da cena** | "A cena é na caverna": todo NPC ganha o eco do lugar. |
| **Me ouvir** | Grava 5 s e toca de volta. Sem precisar de fone de retorno. |
| **Ruído de fundo** | Supressão de ruído própria (RNNoise), pra pessoa poder desligar o Krisp do Discord sem perder nada. |
| **Pacotes de vozes** | Exportar/importar um arquivo `.echoforge` ou um link. |
| **Vozes prontas** | Uns 20 arquétipos bons (as 12 de hoje revisadas + taverneiro, guarda, nobre, velha bruxa, criança, demônio, morto-vivo, gigante). |

**Fora da versão 1** (vai pra lista de depois): Linux, Mac, módulo do Foundry VTT, Stream Deck, voz por jogador, ponte
com a Natty, servidor MCP e a "voz em cores" grande. A voz em cores pode ficar pequena, como enfeite.

## Como é feito (arquitetura)

```
Instalador do Windows (.exe, assinado)
 ├─ App Echoforge (Tauri 2)
 │   ├─ Tela: React + TypeScript (src/ui)
 │   ├─ Som: o motor atual em Web Audio, dentro do WebView2 (src/audio, src/core, worklets)
 │   │     microfone ─► forja ─► microfone virtual "Echoforge"   (setSinkId)
 │   │                       └─► fone, só se ligar o retorno
 │   └─ Rust (src-tauri): atalhos globais, bandeja do sistema, arquivos das campanhas,
 │         checar se o driver está instalado, atualizador automático
 └─ Driver do microfone virtual (instalado junto, pede o "Sim" do Windows uma vez)
```

**O que se aproveita do Echoforge 1:** `src/core/` (parâmetros, vozes, regras de som), `src/audio/engine.ts`, os
worklets, os presets e os testes. **O que é refeito:** toda a tela (`src/ui`, `src/main.ts`, `style.css`).
O Signalsmith continua carregado pelo arquivo original (regra do CLAUDE.md).

**Plano B do som:** se o Web Audio dentro do WebView2 tiver atraso demais ou falhar com o app minimizado, o motor
passa pro Rust (`cpal` + o mesmo processamento). Só se a Fase 0 provar que precisa.

**Onde fica o código:** neste mesmo repositório, numa branch `v2` até o lançamento. O site atual continua no ar.

## As fases

Uma fase por vez, cada uma termina num **checkpoint (⏸)**: eu mostro e o Marcelo aprova antes de seguir.
Como no KOFStation, cada sessão faz uma etapa e escreve a entrada no `docs/JORNAL.md`.

### Fase 0 — Provar que dá (antes de qualquer tela)

É o que decide o projeto. Tudo no Windows de verdade (o PC do Marcelo).

1. **Driver:** confirmar o *Virtual-Audio-Driver* (organização VirtualDrivers, MIT, diz ser assinado pela SignPath
   Foundation): instala sem modo de teste? aparece como microfone no Discord? Se não, ver a licença do VB-CABLE pra
   embutir. Se nada servir, o projeto para aqui e repensamos.
2. **Atraso:** um app Tauri mínimo, microfone → Signalsmith → microfone virtual. Medir o atraso total (meta: menos de
   80 ms até o Discord) e se continua funcionando minimizado.
3. **Atalhos globais:** apertar e soltar tecla com o Discord em foco (o "segurar pra falar" precisa do soltar).
4. **Aviso do Windows:** como ficar sem a tela "O Windows protegeu o computador" (SignPath Foundation, que é grátis
   pra código aberto, ou Azure Trusted Signing, ~US$10/mês).

⏸ **Checkpoint:** os números de cada prova e a decisão do driver.

### Fase 1 — A tela, no papel

1. Protótipo clicável no navegador (sem som de verdade): tela inicial com os NPCs, criador por perguntas, modo cena,
   assistente de primeiro uso.
2. Testar com 2 ou 3 mestres: "cria um NPC e troca pra ele" sem eu explicar nada. Anotar onde travam.

⏸ **Checkpoint:** o Marcelo clica e aprova o desenho.

### Fase 2 — Esqueleto do app

1. Tauri 2 + React no repositório, o motor atual dentro, uma voz funcionando microfone → microfone virtual.
2. Instalador `.exe` com o driver junto. Build automático no GitHub Actions (runner Windows).

⏸ **Checkpoint:** instalar num Windows limpo e falar no Discord com a voz de orc, sem configurar nada além de escolher
o microfone no Discord.

### Fase 3 — O núcleo do mestre

1. Campanhas e NPCs (salvos em arquivo, na pasta do usuário).
2. Criador por perguntas (as regras ficam em `src/core`, puras e testadas).
3. Modo cena: teclas 1–9, voz normal, segurar pra falar, ambiente da cena.
4. Bandeja do sistema: o app fica rodando discreto durante a sessão.

⏸ **Checkpoint:** uma sessão de teste de verdade, com troca de NPC no meio.

### Fase 4 — Primeiro uso sem susto

1. Assistente: escolher microfone, "me ouvir", Discord passo a passo com imagens (inclusive desligar o Krisp).
2. Supressão de ruído (RNNoise).
3. Mensagens de erro em português e com o que fazer ("o microfone está sendo usado por outro programa…").

⏸ **Checkpoint:** alguém que nunca viu o app instala e usa sozinho.

### Fase 5 — Vozes e compartilhamento

1. Revisar as 12 vozes e chegar a uns 20 arquétipos.
2. Exportar/importar pacote (`.echoforge` e link), sempre passando por `normalizePreset`.

### Fase 6 — Lançamento

1. Assinatura do instalador e atualizador automático.
2. Página de download (o GitHub Pages de hoje vira a página do app) e releases no GitHub.
3. Beta fechado com 5 a 10 mestres, uma rodada de ajustes, depois aberto.

⏸ **Checkpoint:** o Marcelo libera o lançamento.

### Depois da versão 1

Linux (microfone virtual pelo PipeWire, sem driver), módulo do Foundry VTT (token do NPC troca a voz), voz por
jogador, Stream Deck, ponte com a Natty, MCP de volta (o Claude criando NPCs).

## Riscos

| Risco | O que fazemos |
|---|---|
| Nenhum driver serve no Windows | A Fase 0 descobre antes de gastar tempo com tela. |
| Atraso alto no WebView2 | Plano B: motor em Rust. |
| Antivírus ou o Windows desconfiam do instalador | Assinatura na Fase 0/6; instalador pequeno e sem truques. |
| Público pequeno | É a estratégia: ser o melhor pra mesa, não mais um modulador genérico. |
