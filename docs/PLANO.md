# Echoforge 2 — plano

> **A voz dos seus NPCs, a um botão de distância.**

Escrito em 15/12/2026, revisto no mesmo dia. Substitui o Echoforge 1 (o site com a mesa de som), que continua no ar
até o 2 sair.

## Primeiro pro Marcelo, depois pros outros

A versão 1 é **pra mesa do Marcelo, no Linux dele (Fedora)**. Ela tem que ser boa o bastante pra ele usar toda
sessão. O Windows e os outros mestres vêm depois, com o mesmo motor, quando a versão dele estiver redonda. Nada de
beta com dez mestres: quem testa é ele e a mesa dele.

**A regra de tudo:** uma funcionalidade só entra se ajuda o mestre a dar voz a um NPC **mais rápido, no meio da
sessão**. Se precisar explicar, está difícil demais.

**Promessas (valem desde já):** grátis, sem conta, sem anúncio, sem "versão pro"; funciona sem internet; a voz não
sai do computador; sem IA dentro do app; português primeiro.

## Os momentos de uso

1. **Preparar a sessão:** criar os NPCs da campanha respondendo perguntas, montar as cenas.
2. **Durante a sessão:** trocar de voz por atalho com o Discord em primeiro plano; segurar pra falar como o dragão.
3. **Depois:** exportar e importar pacotes de vozes.

## O stack

```
Echoforge (Tauri 2)
 ├─ Tela: React + TypeScript + Vite            → mostra NPCs, cenas, criador; manda os valores pro Rust
 │    └─ src/core (TS puro): catálogo dos parâmetros, vozes, criador por perguntas  (aproveitado do 1)
 └─ Rust (src-tauri)
      ├─ motor de som: microfone ─► forja ─► nó "Echoforge" no PipeWire (aparece como microfone)
      │     tom/timbre: signalsmith-stretch · ruído: nnnoiseless (RNNoise)
      │     EQ, saturação, portão, bits, rádio, eco, sala, limitador: escritos à mão (portados do worklet/dsp.ts)
      ├─ atalhos globais: portal GlobalShortcuts (ashpd) no Wayland
      └─ campanhas e NPCs em arquivo (~/.local/share/echoforge)
```

**Por que o som sai do navegador e vai pro Rust:** no Linux o Tauri usa o WebKitGTK, que não tem `setSinkId` (não
escolhe a saída) e tem Web Audio e microfone fracos. No Rust o som roda direto no PipeWire, com atraso menor, sem
parar com o app minimizado, e o próprio app **é** o microfone virtual: aparece como "Echoforge" no Discord quando
abre e some quando fecha. Não precisa de `pactl`, cabo virtual nem driver.

**Por que Tauri e não Electron:** o Electron reaproveitaria o motor em Web Audio de hoje, mas pesa uns 150 MB e no
Linux ainda precisaria do cabo virtual. Com o motor em Rust, o mesmo código vai pro Windows depois (o `cpal` fala
WASAPI); lá só falta o driver do microfone virtual.

**O que se aproveita do Echoforge 1:** `src/core/` (parâmetros, vozes, curvas), os presets, os testes do core e a
lógica dos efeitos (vira Rust). **O que é refeito:** a tela inteira e o motor.

**Fronteira:** a tela nunca mexe em áudio; manda `aplicar(valores)` e `trocar_voz(id)` pro Rust por comandos com
nome. O catálogo `params.ts` continua a fonte da verdade; o Rust recebe valores já normalizados.

## As funcionalidades da versão 1

| O quê | Como funciona |
|---|---|
| **NPCs por campanha** | Nome, emoji, anotação ("fala devagar, bêbado") e a voz. Agrupados por campanha. |
| **Criador por perguntas** | Criatura, tamanho, idade, jeito (rouco, nasal, sussurrado…). Regras em `src/core` viram os ajustes. A mesa completa fica no modo avançado. |
| **Modo cena** | Os NPCs da cena nas teclas 1–9, funcionando com o Discord em foco. |
| **Voz normal** | Uma tecla volta pra voz do mestre narrando. |
| **Segurar pra falar** | Segura, sai a voz; solta, volta à anterior. |
| **Ambiente da cena** | "A cena é na caverna": todo NPC ganha o eco do lugar. |
| **Me ouvir** | Grava 5 s e toca de volta. |
| **Ruído de fundo** | RNNoise próprio, pra poder desligar o Krisp do Discord. |
| **Bandeja** | Fica rodando discreto durante a sessão. |
| **Pacotes de vozes** | Exportar/importar `.echoforge` ou link, sempre por `normalizePreset`. |

## As fases

Uma fase por vez, cada uma termina num **checkpoint (⏸)**. Cada sessão escreve a entrada no `docs/JORNAL.md`.
O código vai numa branch até a versão 1 estar pronta; o site atual continua no ar.

### Fase 0 — Provar que dá

Feito aqui na nuvem (Linux com PipeWire de teste) e conferido no PC do Marcelo.

1. Esqueleto Tauri 2 + React que abre.
2. Rust: microfone → signalsmith-stretch (tom e timbre) → nó "Echoforge" no PipeWire.
3. Medir o atraso (meta: menos de 80 ms) e ver se o `signalsmith-stretch` do crates.io expõe o timbre (formantes);
   se não, a gente amplia a ligação com o C++.
4. Atalho global pelo portal com o Discord em foco, apertar **e soltar**.

⏸ **Checkpoint:** o Marcelo fala no Discord como orc pelo app, e vê os números do atraso.

### Fase 1 — Motor completo

1. Portar os efeitos que faltam (EQ, saturação, portão, robô, multidão, bits, rádio, abafar, eco, salas, limitador).
2. Teste que compara o Rust com o `dsp.ts` (mesma curva, mesmo resultado) e teste de tom com sinal sintético.
3. As 12 vozes de hoje soando no Rust.

⏸ **Checkpoint:** o Marcelo ouve as 12 vozes e diz quais ficaram ruins.

### Fase 2 — A tela

1. Tela inicial com os NPCs da campanha, modo cena, voz normal.
2. Criador por perguntas.
3. Modo avançado com a mesa (pega o catálogo sozinho).

⏸ **Checkpoint:** o Marcelo cria um NPC e troca pra ele sem eu explicar nada.

### Fase 3 — Na mesa de verdade

1. Segurar pra falar, ambiente da cena, bandeja, me ouvir, RNNoise.
2. Uma sessão de verdade com a mesa dele. O que incomodar vira a lista da próxima rodada.

⏸ **Checkpoint:** passou uma sessão inteira sem atrapalhar.

### Fase 4 — Empacotar pro Linux

1. RPM pro Fedora (e AppImage), pelo GitHub Actions.
2. Pacotes de vozes (exportar/importar) e umas 20 vozes prontas.

### Depois (quando a versão do Marcelo estiver redonda)

Windows (o mesmo motor pelo `cpal` + driver do microfone virtual; ver a pesquisa de 15/12: Virtual-Audio-Driver
assinado pela SignPath Foundation, ou a licença do VB-CABLE), instalador assinado, site de download, outros mestres,
Foundry VTT, voz por jogador, Stream Deck, ponte com a Natty, MCP de volta.

## Riscos

| Risco | O que fazemos |
|---|---|
| `signalsmith-stretch` do crates.io sem timbre ou com atraso alto | Fase 0 descobre; ampliamos a ligação com o C++ (é pequeno). |
| GNOME sem o portal de atalhos globais | Conferir a versão do GNOME/KDE no Fedora dele na Fase 0; plano B: ler o teclado direto (evdev), o que pede uma permissão de grupo uma vez. |
| Portar os efeitos muda o som das vozes | Teste comparando com o `dsp.ts` e o ouvido do Marcelo na Fase 1. |
