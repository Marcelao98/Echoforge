# Echoforge 2 — arquitetura

Documento de engenharia: o que o sistema precisa cumprir, como ele é dividido, como as partes conversam e por que
foi decidido assim. O plano de entrega (marcos e checkpoints) está em [PLANO.md](PLANO.md).

## 1. Requisitos

### 1.1 Funcionais

| # | Requisito | Marco |
|---|---|---|
| RF1 | Aplicar uma voz (preset) a um arquivo de áudio e salvar o resultado | M1 |
| RF2 | Gravar pelo microfone, aplicar a voz e exportar um áudio pronto pro WhatsApp (`.ogg` Opus) | M1 |
| RF3 | Aplicar a voz em tempo real e expor o resultado como um microfone chamado "Echoforge" | M2 |
| RF4 | Trocar de voz durante a fala, sem clique nem buraco no som | M2 |
| RF5 | Campanhas com NPCs (nome, emoji, notas, voz) e cenas (NPCs da cena, ambiente) | M3 |
| RF6 | Criar a voz de um NPC respondendo perguntas (criatura, tamanho, idade, jeito) | M3 |
| RF7 | Atalhos globais 1–9, voz normal e segurar pra falar, com outro app em foco | M4 |
| RF8 | Reduzir o ruído de fundo do microfone | M4 |
| RF9 | Exportar e importar pacotes de vozes | M5 |

### 1.2 Não funcionais (com como medir)

| # | Requisito | Meta | Como se mede |
|---|---|---|---|
| RNF1 | Atraso de ponta a ponta (microfone → nó "Echoforge") | ≤ 60 ms (aceitável até 80) | teste com clique sintético no PipeWire de teste + `pw-top` no PC |
| RNF2 | Nenhuma falha de áudio (xrun) em 1 h de uso | 0 | contador de xruns do motor, exposto na tela de diagnóstico |
| RNF3 | CPU do motor | < 10% de um núcleo | `pw-top` / medição do tempo do callback |
| RNF4 | Troca de voz sem clique | transição suave de 30 ms | teste: render offline com troca no meio, sem salto acima de um limiar |
| RNF5 | O som gravado (offline) e o ao vivo são iguais | mesma cadeia, mesmo código | é garantido pelo desenho (seção 3.2) |
| RNF6 | Sem rede, sem conta, sem telemetria | nenhuma conexão de saída | o app não tem cliente HTTP |
| RNF7 | Abrir e estar pronto | < 2 s | medição manual |
| RNF8 | Falhar sem travar o som do sistema | erro com código e mensagem em português | testes dos caminhos de erro |

### 1.3 Restrições

- Primeiro alvo: **Fedora (Wayland, PipeWire)**, no PC do Marcelo. Windows depois, com o mesmo motor.
- Sem IA dentro do app; a voz não sai do computador.
- Textos da interface e do código em português.

## 2. Contexto

```mermaid
flowchart LR
  M((Mestre)) -- fala --> MIC[Microfone]
  MIC --> EF[Echoforge]
  M -- clica / atalho --> EF
  EF -- nó 'Echoforge' --> PW[(PipeWire)]
  PW --> D[Discord / WhatsApp Web / OBS]
  EF -- arquivo .ogg --> W[WhatsApp]
  EF -- campanhas e vozes --> FS[(~/.local/share/echoforge)]
```

## 3. Divisão em partes

```
echoforge/
├─ crates/
│  ├─ forja-dsp/      # o som, puro: recebe amostras e parâmetros, devolve amostras. Sem I/O, sem alocação no processo.
│  ├─ forja-io/       # adaptadores: PipeWire (ao vivo), arquivo (wav/ogg), depois cpal (Windows)
│  └─ forja-cli/      # `forja render entrada.wav saida.ogg --voz orc` (testes, uso offline, a nuvem sem microfone)
├─ src-tauri/         # o app: comandos com nome, atalhos, bandeja, arquivos das campanhas
├─ src/
│  ├─ core/           # TS puro (aproveitado): catálogo, vozes, criador por perguntas, campanhas
│  ├─ app/            # estado da tela (store) e a ponte com os comandos do Tauri
│  └─ ui/             # telas React; nunca chamam o Tauri direto, só o app/
├─ catalogo/params.json  # fonte única dos parâmetros (gera os tipos TS e as constantes Rust)
└─ presets/*.json
```

### 3.1 Dependências permitidas

```mermaid
flowchart TD
  ui[src/ui] --> app[src/app]
  app --> core[src/core]
  app --> tauri[src-tauri]
  tauri --> io[forja-io]
  cli[forja-cli] --> io
  io --> dsp[forja-dsp]
  core -.lê.-> cat[catalogo/params.json]
  dsp -.gerado de.-> cat
```

`forja-dsp` não depende de nada do sistema; `src/core` não depende de React nem do Tauri. As setas são conferidas
(ESLint nas camadas TS, e os crates simplesmente não têm a dependência no `Cargo.toml`).

### 3.2 O motor (forja-dsp)

Uma cadeia, a mesma do Echoforge 1, processada em blocos:

```
entrada → ganho → portão → [ruído: RNNoise] → tom/timbre (Signalsmith) → EQ (3 biquads) → brasa
        → robô → multidão → bits → rádio/abafar → eco → sala → volume → limitador → saída
```

- **Interface:** `Forja::new(taxa, canais)`, `forja.aplicar(&Valores)`, `forja.processar(entrada, saida)`,
  `forja.latencia() -> amostras`. Nada mais.
- **Mesmo código ao vivo e no arquivo:** o adaptador de arquivo chama `processar` em blocos do mesmo tamanho do ao
  vivo. Por isso o que se ouve no WhatsApp é o que se ouve no Discord (RNF5), e os testes do motor valem pros dois.
- **Tempo real:** dentro de `processar` não há alocação, trava (`Mutex`) nem log. Toda memória (atrasos do eco,
  respostas das salas, buffers do Signalsmith) é criada em `new` ou ao trocar a sala, fora do callback.
- **Parâmetros sem clique:** cada valor numérico anda até o alvo em ~30 ms (rampa por amostra). Trocar de voz é só
  trocar os alvos, então a transição é suave (RNF4). Trocar de sala faz um cruzamento de 30 ms entre a sala velha e
  a nova.
- **Salas:** respostas ao impulso geradas pelo mesmo algoritmo do `dsp.ts` (portado), convolução por FFT em
  partições, pra caber no orçamento de CPU.

### 3.3 Ao vivo (forja-io + PipeWire)

```mermaid
sequenceDiagram
  participant UI as Tela (TS)
  participant T as src-tauri
  participant RT as Thread de áudio (PipeWire)
  UI->>T: aplicar_voz(valores)
  T->>T: valida e converte (catálogo)
  T->>RT: fila sem trava (rtrb): Valores
  RT->>RT: no próximo bloco: forja.aplicar + processar
  RT-->>T: medidores (atômicos), xruns
  T-->>UI: evento 'medidores' a 30 Hz
```

- O app cria **dois nós** no PipeWire: uma captura (o microfone escolhido) e uma **fonte** `Audio/Source` chamada
  "Echoforge", que é o que o Discord enxerga como microfone. Existe enquanto o app está aberto.
- 48 kHz, mono, bloco de 128 amostras (2,7 ms). O atraso vem quase todo do Signalsmith (o bloco dele, hoje
  "Agilidade", 30–120 ms, padrão 60). A meta de 60 ms exige o bloco dele perto de 40 ms: a qualidade nesse bloco o Marcelo decide ouvindo (M0).
- **Retorno** (se ouvir no fone): terceiro nó opcional, desligado por padrão.
- Comunicação entre threads: fila sem trava (`rtrb`) pros valores e atômicos pros medidores. A thread de áudio
  nunca espera a tela.
- **Regras que saíram do M0** ([M0-PROVAS.md](M0-PROVAS.md)):
  - a captura aponta pro microfone **pelo nome** (`target.object`) e o Echoforge tem prioridade baixa
    (`priority.session`), pra nunca virar o microfone padrão nem se ligar em si mesmo (laço);
  - a fila entre captura e fonte nunca passa de ~2 blocos: o excesso é descartado, senão o atraso cresce enquanto
    ninguém ouve o Echoforge (735 ms medidos sem isso);
  - a fonte entrega o tamanho que o PipeWire pede no ciclo (`requested`, recurso `v0_3_49` do crate).
- **Medido no M0:** 49 ms de ponta a ponta com o Signalsmith em bloco de 40 ms, 69 ms com 60 ms; CPU ~1%.

### 3.4 Gravar e exportar (RF1, RF2)

Grava o microfone cru em memória (no máximo 5 min), depois roda `forja-dsp` offline e codifica Opus em Ogg
(libopus do sistema), que é o formato das mensagens de voz do WhatsApp. Gravar o cru e processar depois permite
**trocar a voz e ouvir de novo sem regravar**.

### 3.5 Dados

```ts
Campanha { versao: 1, id, nome, npcs: Npc[], cenas: Cena[] }
Npc      { id, nome, emoji, notas, voz: Preset, respostas?: RespostasCriador }
Cena     { id, nome, ambiente: Sala, npcs: Npc['id'][] }  // a ordem dá a tecla 1–9
Preset   // o formato de hoje (preset.ts), sempre por normalizePreset
```

- Um arquivo JSON por campanha em `~/.local/share/echoforge/campanhas/`. Escrita atômica (arquivo temporário +
  renomear) e uma cópia `.bak` da versão anterior.
- `versao` no topo; mudança de formato tem migração e teste.
- `respostas` guarda o que o mestre respondeu no criador, pra ele poder reabrir e ajustar.

### 3.6 Contrato entre a tela e o Rust

| Comando | Entrada | Saída |
|---|---|---|
| `dispositivos` | — | `{ entradas: Dispositivo[] }` |
| `ligar` / `desligar` | `{ entrada: id }` | `Estado` |
| `aplicar` | `Valores` (já normalizados) | — |
| `gravar` / `parar_gravacao` | — | `{ duracao_s }` |
| `exportar` | `{ valores, destino, formato: 'ogg' \| 'wav' }` | `{ caminho }` |
| `campanhas_listar` / `campanha_ler` / `campanha_salvar` | … | … |

Eventos: `medidores` (entrada, saída, 30 Hz), `estado` (ligado, xruns, latência), `atalho` (tecla, apertou/soltou).

Erros sempre `{ codigo, mensagem }`, com a mensagem em português e dizendo o que fazer. Ex.:
`MIC_OCUPADO` "O microfone está sendo usado por outro programa. Feche-o ou escolha outro microfone."

### 3.7 O catálogo como fonte única

Hoje o catálogo é `params.ts`. Como agora o TS e o Rust precisam dele, ele vira `catalogo/params.json`
(limites, padrão, unidade, dica). Um script gera `src/core/params.gen.ts` e `crates/forja-dsp/src/params.rs`; um teste
falha se os gerados estiverem desatualizados. Parâmetro novo = uma linha no JSON + aplicar em `forja-dsp`.

## 4. Testes

| Nível | O quê | Onde roda |
|---|---|---|
| Unidade, DSP | Cada efeito com sinal sintético: tom (seno de 220 Hz com tom −5 st sai em ~165 Hz, medido por autocorrelação), EQ (ganho na frequência certa), portão, limitador nunca passa de 0 dBFS | `cargo test`, nuvem |
| Equivalência | Curvas e salas do Rust contra o `dsp.ts` (mesmos números, tolerância pequena) | `cargo test` + script node, nuvem |
| Ouro | Render das vozes prontas num áudio sintético e comparação de medidas (tom, brilho, energia) com uma referência gravada; mudou o som, o teste avisa | `cargo test`, nuvem |
| Tempo real | Contrato de "sem alocação" no `processar` (alocador de teste que falha se alocar) | `cargo test` |
| Core TS | Criador por perguntas, campanhas, migrações, normalização | `vitest` |
| Tela | Componentes e o fluxo "criar NPC e trocar pra ele" com a ponte do Tauri dublada | `vitest` + testing-library |
| Integração | PipeWire de teste no CI: app cria o nó "Echoforge", toca um tom na captura virtual, lê do nó e confere o tom e o atraso | GitHub Actions (Linux) |
| Manual | Microfone real, Discord, WhatsApp, atalhos no GNOME/KDE | PC do Marcelo, roteiro em `docs/testes-reais.md` |

## 5. Decisões (registro)

| # | Decisão | Por quê | Alternativas descartadas |
|---|---|---|---|
| D1 | Tauri 2 + React/TS | Leve, Rust nativo pro motor, janela e bandeja prontas. O KOFStation descartou o Tauri porque o WebKitGTK não tem WebRTC nem `SharedArrayBuffer`; aqui a tela não toca áudio nenhum, então isso não pesa. Consequência: **nada de áudio dentro da tela** (nem o "me ouvir") | Electron (150 MB, no Linux ainda precisaria de cabo virtual); Rust + Chromium em modo app como o KOFStation (precisa de navegador instalado, sem ganho aqui); app só em Rust com egui (tela mais pobre) |
| D2 | Motor de som em Rust, fora do webview | WebKitGTK não tem `setSinkId` e tem Web Audio fraco; tempo real exige thread própria | Manter Web Audio no webview |
| D3 | Nó PipeWire próprio ("Echoforge") | Aparece e some com o app, sem `pactl` nem configuração | Null-sink + remap via `pactl` (sobra no sistema se o app cair) |
| D4 | Mesma cadeia ao vivo e offline | O som exportado = o som ao vivo; os testes valem pros dois | Exportar por ffmpeg com filtros |
| D5 | Catálogo em JSON gerando TS e Rust | Uma fonte da verdade pra duas linguagens | Duplicar à mão (diverge) |
| D6 | Dados em JSON local, um arquivo por campanha | Legível, fácil de compartilhar e de fazer backup | SQLite (exagero pra dezenas de NPCs) |
| D7 | Atalhos pelo portal GlobalShortcuts (Wayland) | Funciona com o Discord em foco sem permissão especial | evdev (pede grupo `input`), X11 (não serve no Wayland) |
| D8 | Gravar o cru e processar depois | Trocar a voz sem regravar | Gravar já processado |

## 6. Riscos técnicos

| Risco | Probabilidade | Como se descobre cedo | Plano B |
|---|---|---|---|
| Signalsmith soar mal no bloco de 40 ms (o atraso já foi medido: 49 ms) | média | M0, ouvido do Marcelo | Outro pitch shifter só pro ao vivo (PSOLA; o LynVC é referência se a licença deixar), mantendo o Signalsmith no gravado |
| Portal de atalhos ausente no ambiente do Marcelo | baixa (GNOME 48+ e KDE têm) | M0, prova 3 no PC | evdev com permissão de grupo |
| Convolução das salas pesada | baixa | medição de CPU no M1 | Reverb algorítmico (FDN) no lugar da convolução |
| Som do Rust diferente do Echoforge 1 | média | testes de equivalência + ouvido | Ajustar as vozes; o ouvido do Marcelo decide |
