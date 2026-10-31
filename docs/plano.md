# Plano: Echoforge 2.0

Plano para transformar o Echoforge num modulador de voz completo, com frontend e
backend separados. Status: **planejado, ainda não iniciado**. Ao retomar, comece
uma sessão nova a partir deste arquivo e do `CLAUDE.md`.

## Visão

Um modulador de voz pra RPG de mesa que roda **no computador de quem usa**. O
microfone entra num motor em Rust e a voz forjada sai num microfone virtual,
direto pro Discord, Foundry ou OBS. O painel é em React e o Python orquestra
tudo: API, baú de vozes e o MCP, que deixa o Claude Code trocar a voz ao vivo.

A voz nunca sai da máquina: o backend roda em `localhost`.

## Arquitetura

```
┌──────────────┐  REST + WebSocket  ┌──────────────────────┐   PyO3   ┌─────────────────────┐
│  apps/web    │ ─────────────────► │  apps/engine         │ ───────► │  crates/forge-motor │
│  React + TS  │ ◄───────────────── │  Python · FastAPI    │ ◄─────── │  Rust · cpal        │
│  (painel)    │    telemetria      │  vozes · MCP · API   │  eventos │  áudio em tempo real│
└──────────────┘                    └──────────────────────┘          └──────────┬──────────┘
                                                                                 │
                                                                    microfone ──►│──► mic virtual
```

| Camada | Responsabilidade | Proibido |
|---|---|---|
| Rust | Tudo que toca amostra de áudio | Criar memória ou travar dentro do callback de áudio |
| Python | Regras, validação, persistência, API, MCP | Tocar no áudio em tempo real |
| React | Desenhar, controlar, guiar | Ter regra de negócio (valida só pela UX) |

**Por que o áudio não passa pelo navegador nem pelo Python:** mandar o microfone
por WebSocket até o backend e devolver gera atraso e engasgo. O áudio fica todo
na thread do Rust, sem coleta de lixo nem trava global do Python.

**Fonte da verdade:** cada efeito declara seus parâmetros (limites, padrão, dica
do Tímbrio) **em Rust**. O catálogo sobe pro Python, que monta os modelos
Pydantic e exporta JSON Schema, e o frontend gera os tipos TS a partir dele. É a
mesma lógica do `src/core/params.ts` de hoje, só que nascendo no motor.

## Estrutura do repositório

```
echoforge/
├─ crates/                      # Cargo workspace
│  ├─ forge-dsp/                # efeitos puros (bloco entra, bloco sai). 100% testável
│  │  └─ src/efeitos/{portao,tom,eq,brasa,robo,multidao,bits,filtros,eco,sala,limitador}.rs
│  ├─ forge-motor/              # cpal, cadeia, crossfade, fila de parâmetros (rtrb), telemetria
│  └─ forge-py/                 # ponte PyO3 → módulo Python `echoforge_motor`
├─ apps/
│  ├─ engine/                   # Python 3.12, uv
│  │  └─ echoforge_engine/
│  │     ├─ api/                # FastAPI: rotas REST + WS
│  │     ├─ vozes/              # formato v2, migração v1→v2, baú em disco
│  │     ├─ catalogo/           # catálogo vindo do Rust → Pydantic
│  │     ├─ sessao/             # estado do motor, dispositivos, voz ativa
│  │     └─ mcp/                # servidor MCP (SDK oficial em Python)
│  └─ web/                      # React 19 + TS + Vite
│     └─ src/
│        ├─ features/{mesa,visor,vozes,guia,dispositivos,elenco}/
│        ├─ motor/              # interface Motor: MotorNativo (WS) | MotorNavegador (Web Audio)
│        └─ api/                # tipos gerados + TanStack Query
├─ packages/contracts/          # schemas JSON gerados (commitados) + tipos TS
├─ presets/                     # vozes prontas (formato v2)
├─ legacy/                      # app atual, publicado no Pages até a fase 4
├─ e2e/                         # Playwright + teste de áudio com WAV de referência
└─ .github/workflows/           # CI: cargo + pytest + vitest + e2e
```

## Contratos

### Voz v2

A voz vira uma cadeia ordenada de efeitos, com espaço pra plugins.

```json
{
  "versao": 2, "id": "orc", "nome": "Orc", "emoji": "👹", "fala": "...",
  "cadeia": [
    { "efeito": "tom",   "params": { "semitons": -5, "formante": -4 } },
    { "efeito": "eq",    "params": { "graves": 6, "medios": 3, "agudos": -4 } },
    { "efeito": "brasa", "params": { "drive": 45 } },
    { "efeito": "sala",  "params": { "sala": "taverna", "mix": 20 } }
  ]
}
```

As vozes v1 (as 12 atuais e os links `#voz=`) continuam abrindo: tudo passa por
`normalizar_voz()`, que converte o v1 na entrada.

### API

| Rota | Uso |
|---|---|
| `GET /api/catalogo` | Efeitos, parâmetros e seções |
| `GET/POST/PUT/DELETE /api/vozes` | Baú de vozes |
| `GET /api/dispositivos`, `PUT /api/sessao` | Entrada, saída, voz ativa |
| `WS /ws/controle` | Mudar parâmetro, trocar voz, ligar e desligar (JSON) |
| `WS /ws/telemetria` | Frames binários a 30 fps: nível, espectro, nota |

### Trait dos efeitos (Rust)

```rust
pub trait Efeito: Send {
    fn descritor() -> Descritor where Self: Sized;   // id, params, dicas
    fn preparar(&mut self, taxa: f32, bloco: usize);
    fn ajustar(&mut self, param: ParamId, valor: f32); // suavizado, sem estalo
    fn processar(&mut self, buf: &mut [f32]);         // nunca cria memória
}
```

Plugins que rodam ao vivo precisam ser Rust. Plugins Python ficam pra coisas
fora do tempo real (renderizar arquivo, analisar voz).

## Fases

### Fase 0: Esqueleto e CI
- Reorganizar o repo no formato acima; o app atual vai pra `legacy/`.
- Cargo workspace, `uv` no Python, `npm workspaces` no web.
- CI: `cargo test` + `clippy`, `pytest` + `ruff` + `pyright`, `vitest` + `tsc`.
- Atualizar o `CLAUDE.md` com as novas regras.
- **Pronto quando:** CI verde com um teste "olá" em cada linguagem.

### Fase 1: DSP em Rust (`forge-dsp`)
- Trait `Efeito` e um efeito por arquivo, nesta ordem: portão, bits, filtros,
  eq, brasa, robô, eco, multidão, limitador, sala (salas sintéticas portadas de
  `src/core/dsp.ts`), tom e formante (Signalsmith Stretch).
- Testes de cada efeito: ganho, resposta de frequência, tom medido num seno.
- CLI `forge-render entrada.wav voz.json saida.wav`.
- **Pronto quando:** a voz do orc renderizada em WAV soa como o app atual e o
  tom medido bate.
- 🦀 **Bons primeiros efeitos pra escrever à mão:** portão, bits, eco.

### Fase 2: Motor ao vivo (`forge-motor`)
- Stream com cpal, escolha de entrada e saída, fila `rtrb` pra parâmetros e
  troca de voz.
- Crossfade de ~50 ms entre vozes, sem estalo.
- Telemetria: rms, espectro (`realfft`), pitch, por canal sem trava.
- **Pronto quando:** latência < 30 ms sem o tom (< 60 ms com), sem estalos em
  10 minutos.

### Fase 3: Orquestrador Python
- Ponte PyO3 com maturin (`import echoforge_motor`).
- FastAPI com as rotas acima, voz v2, migração v1→v2, baú em disco.
- Schema e tipos TS gerados no CI; contrato divergente quebra o build.
- **Pronto quando:** dá pra controlar o motor só pela API (teste com `httpx` + WS).

### Fase 4: Frontend React
- Portar mesa, knobs, faders, visor (canvas) e Mestre Tímbrio.
- Zustand (estado), TanStack Query (dados), cliente WS com reconexão.
- `MotorNavegador`: o motor Web Audio atual atrás da mesma interface (modo demo
  no Pages ou quando o motor nativo não está rodando).
- **Pronto quando:** o Playwright vira um knob e a telemetria mostra a mudança,
  nos dois motores.

### Fase 5: MCP em Python
- Portar as ferramentas atuais (`listar_parametros`, forjar, salvar, link).
- Novas: `aplicar_voz_ao_vivo`, `ajustar_parametro`, `ouvir_telemetria`.
- Atualizar a skill `forjar-voz`.
- **Pronto quando:** pedir "anão bêbado" no Claude Code muda a voz enquanto se fala.

### Fase 6: A parte foda
- Microfone virtual com guia por sistema (VB-Cable, BlackHole, PipeWire).
- Elenco da campanha: NPCs da sessão, cada um com voz e atalho global.
- Push-to-talk e monitor.
- A/B e "morph" entre duas vozes num fader.
- Gravação e renderização de arquivo.
- Medidor de latência na interface.

### Fase 7: Ecossistema
- Kit pra criar efeitos em Rust, com exemplo e documentação.
- Plugins Python fora do tempo real.
- Espaço reservado (não implementado) pra conversão de voz por IA como plugin opcional.
- App desktop com Tauri, com o motor junto.

## Ferramentas

| | Escolha |
|---|---|
| Rust | cpal, rtrb, realfft, fft-convolver, Signalsmith Stretch (binding, a confirmar), PyO3, maturin, criterion |
| Python | 3.12, uv, FastAPI, uvicorn, Pydantic v2, SDK oficial do MCP, pytest, ruff, pyright |
| Web | React 19, Vite, TS, Zustand, TanStack Query, openapi-typescript, Vitest, Testing Library, Playwright |

## Riscos

| Risco | Mitigação |
|---|---|
| Tom e formante ao vivo sem qualidade | Atacar logo na fase 1; Rubber Band como alternativa |
| Áudio do cpal muda entre sistemas | CI em Linux + teste manual em Windows e macOS por fase |
| Migração longa deixa o app parado | `legacy/` publicado até a fase 4 |
| Curva de aprendizado do Rust | Efeitos difíceis (tom, cadeia, thread) feitos pelo Claude; os fáceis 🦀 à mão |
| Container sem placa de som | Testes com dispositivos falsos e WAV; latência real testada na máquina do usuário |

## Decisões assumidas (podem mudar)

1. Motor nativo com microfone virtual.
2. O modo só-navegador continua, como demo.
3. Sem IA dentro do app; fica só o espaço pro plugin.
4. Mesmo repo.
5. O Claude escreve a base e deixa os efeitos 🦀 pra escrever à mão, se quiser.

## Estimativa de tokens por fase

Estimativas grosseiras: podem variar pra metade ou pro dobro. **Saída** é o que
o Claude gera; **entrada** é o contexto reprocessado a cada ação (quase todo cache).

| Fase | Código (linhas) | Ações | Saída | Entrada |
|---|---|---|---|---|
| 0 · Esqueleto e CI | ~800 | 60–100 | 40–80 mil | 3–8 mi |
| 1 · DSP em Rust | 3–4 mil | 200–400 | 150–300 mil | 15–40 mi |
| 2 · Motor ao vivo | 1,5–2,5 mil | 150–300 | 100–200 mil | 10–30 mi |
| 3 · Orquestrador Python | 2–3 mil | 150–250 | 100–200 mil | 10–25 mi |
| 4 · Frontend React | 4–6 mil | 250–400 | 200–350 mil | 20–40 mi |
| 5 · MCP | ~1 mil | 60–120 | 40–80 mil | 4–10 mi |
| 6 · A parte foda | 3–5 mil | 200–350 | 200–300 mil | 20–40 mi |
| 7 · Ecossistema e Tauri | 2–3 mil | 150–300 | 100–200 mil | 15–30 mi |
| **Total** | **~17–25 mil** | | **~1–1,7 mi** | **~100–220 mi** |

**Como gastar menos:** uma sessão nova por fase (começando deste arquivo),
escrever à mão os efeitos 🦀, e dividir as fases grandes (1, 4, 6) em mais de
uma sessão.
