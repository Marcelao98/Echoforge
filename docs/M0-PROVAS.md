# M0 — provas técnicas

15/12/2026. As três perguntas que podiam mudar a arquitetura, respondidas com programas pequenos em `spikes/`.
O que deu pra medir aqui na nuvem está medido; o resto é pro PC do Marcelo (roteiro no fim).

## Resultados

### Prova 1 — Tom e timbre no Rust (`spikes/stretch`) ✅ na nuvem

O crate `signalsmith-stretch` 0.1.3 (MIT) **expõe o timbre** (`set_formant_factor_semitones`, com compensação do
tom), então tom e timbre continuam independentes como no Echoforge 1.

| Bloco do Signalsmith | Atraso medido | CPU (1 núcleo) | Tom: 220 Hz −5 st (esperado 164,8) |
|---|---|---|---|
| 40 ms | 39 ms | 0,9% | 168,7 Hz (+40 cents) |
| 60 ms | 59 ms | 1,1% | 166,6 Hz |
| 80 ms | 79 ms | 1,0% | — |
| 120 ms | 119 ms | 1,2% | 165,3 Hz |

- **Timbre:** com o tom parado, o brilho (centroide) da voz de teste foi de 942 Hz para 692 Hz (timbre −6) e
  1217 Hz (timbre +6), e o tom ficou em 150–151 Hz. Funciona.
- **O atraso é o bloco.** O CPU é desprezível em qualquer bloco.
- Bloco menor erra um pouco mais o tom (40 cents no 40 ms). Numa voz de NPC isso não se ouve; **a qualidade do som
  em cada bloco quem decide é o ouvido**, com a voz de verdade (roteiro, passo 1).
- Ideia que sai daqui: **no áudio gravado (WhatsApp) o atraso não importa**, então dá pra usar bloco de 120 ms, que
  soa melhor. Isso quebra o "ao vivo = gravado" da arquitetura (RNF5) só no tamanho do bloco; decidir no M1 ouvindo.

### Prova 2 — O app vira o microfone "Echoforge" (`spikes/pwnode`) ✅ na nuvem, falta o Discord

PipeWire 1.0.5 de teste aqui na nuvem, com um microfone falso tocando sílabas sintéticas.

- O nó **"Echoforge" aparece como `Audio/Source`** no PipeWire e **no PulseAudio** (`pactl list sources`), que é por
  onde o Discord e o navegador enxergam microfones no Linux. Um gravador (`pw-record --target echoforge`) se liga
  sozinho e grava a voz forjada: 220 Hz entrou, 166,5 Hz saiu.
- **Atraso de ponta a ponta medido** (microfone → forja → Echoforge), bloco do PipeWire de 256 amostras:

  | Bloco do Signalsmith | Atraso total | Falhas de som |
  |---|---|---|
  | 40 ms | **49 ms** | 0 |
  | 60 ms | **69 ms** | 0 |

  O PipeWire e a fila somam só ~9 ms por cima do Signalsmith. **Com bloco de 40 ms a meta (≤ 60 ms) é cumprida**;
  com 60 ms fica no aceitável (≤ 80).

Três problemas apareceram e já estão resolvidos na prova (e viram regra no app):

1. **Laço:** sem microfone de verdade, o Echoforge virou o microfone padrão e a captura se ligou **nela mesma**.
   Regra: a captura aponta pro microfone **pelo nome** (`target.object`), o Echoforge tem prioridade baixa pra nunca
   virar o padrão, e a tela nunca oferece o próprio Echoforge como entrada.
2. **Atraso crescendo:** enquanto ninguém ouve o Echoforge, a captura enche a fila; quando o Discord liga, esse som
   velho fica na frente (735 ms medidos). Regra: a fila nunca passa de ~2 blocos; o excesso é jogado fora.
3. **Tamanho do bloco:** a saída tem que usar o tamanho que o PipeWire pede em cada ciclo (`requested`), não o do
   buffer inteiro (8192). Precisa do recurso `v0_3_49` do crate `pipewire` (o Fedora tem PipeWire 1.x, sobra).

Falta no PC: aparecer e soar no **Discord** e no **WhatsApp Web**, com o microfone de verdade.

### Prova 3 — Atalhos globais (`spikes/atalhos`) ⏳ só no PC

Escrita e compilada com `ashpd` 0.14 (MIT), pelo portal `GlobalShortcuts` do Wayland: registra Ctrl+Alt+1, 2, 0 e
Ctrl+Alt+Espaço e imprime **apertou e soltou** com o tempo segurado. Aqui não tem área de trabalho, então só deu pra
ver que ela compila e que, sem o portal, mostra o erro com o que fazer.

O plugin de atalhos do Tauri não usa o portal no Wayland (pesquisa de 15/12), então o app usa o `ashpd` direto,
como na prova.

## O que dá pra reaproveitar

| De onde | O quê | Licença | Uso |
|---|---|---|---|
| Echoforge 1 | `src/core` (catálogo, vozes, curvas, salas), presets, testes | MIT (nosso) | direto |
| KOFStation | ESLint de camadas, CI, a ideia do atualizador assinado | nosso | adaptar |
| `signalsmith-stretch` | tom e timbre | MIT | dependência |
| `pipewire` | o nó "Echoforge" e a captura | MIT | dependência |
| `ashpd` | atalhos globais pelo portal | MIT | dependência |
| `rtrb` | fila sem trava entre as threads | MIT/Apache | dependência |
| `nnnoiseless` | redução de ruído (RNNoise em Rust puro) | BSD-3 | dependência (M4) |
| `hound` | ler e gravar WAV | Apache-2.0 | dependência |
| `fundsp`, `cute-dsp`, `freeverb` | filtros e reverb prontos | MIT (/Apache) | opção se escrever à mão der trabalho; os biquads são poucas linhas |
| [HushMic](https://raw.githubusercontent.com/Fovty/HushMic/main/README.md) | Rust + microfone virtual no PipeWire | MIT/Apache | ler como referência; a redução de ruído dele soma 80 ms, pesada demais pro ao vivo |
| [LynVC](https://codeberg.org/lynx_xdg/LynVC) | troca de voz em Rust com TD-PSOLA (tom e timbre, baixo atraso) | não confirmada | plano B se o Signalsmith soar mal no bloco pequeno; conferir a licença antes de ler o código |
| `tdpsola` | TD-PSOLA | **AGPL-3.0** | **não usar** (obrigaria o Echoforge a virar AGPL) |
| [EasyEffects](https://github.com/wwmm/easyeffects), [noise-suppression-for-voice](https://www.github.com/werman/noise-suppression-for-voice) | efeitos no PipeWire, RNNoise | GPL-3.0 | só ideias, nada de código |
| [Lyrebird](https://www.github.com/lyrebird-voice-changer/lyrebird) | troca de voz no Linux (Python, arquivado) | — | só ideias |

## Roteiro pro PC do Marcelo

Antes: `sudo dnf install pipewire-devel clang` e o Rust (`rustup`). Baixar a branch `claude/hopeful-gauss-1660yu`.

**1. Qual bloco soa bem (prova 1).** Gravar 10 s falando normal (Ctrl+C pra parar):

```bash
pw-record --rate 48000 --channels 1 voz.wav
```

```bash
cd spikes/stretch && cargo run --release -- ../../voz.wav
```

Ouvir `saida/sua-voz-orc-40ms.wav`, `-60ms`, `-80ms` e `-120ms`. **Me dizer:** a partir de qual bloco o orc fica bom.

**2. O microfone no Discord (prova 2).** Achar o nome do microfone:

```bash
pactl list sources short
```

```bash
cd spikes/pwnode && cargo run --release -- --microfone NOME_DO_MICROFONE --bloco 40
```

No Discord: Configurações → Voz e vídeo → Dispositivo de entrada → **Echoforge**, desligar a redução de ruído
(Krisp) e usar o "Vamos checar". No WhatsApp Web, gravar um áudio escolhendo o microfone Echoforge no navegador.
**Me dizer:** aparece? soa como orc? o atraso incomoda? e mandar as últimas linhas do terminal (contam falhas).

**3. Atalhos (prova 3).**

```bash
cd spikes/atalhos && cargo run --release
```

Aceitar a janela de atalhos, clicar no Discord, apertar Ctrl+Alt+1 e segurar Ctrl+Alt+Espaço uns 2 s.
**Me mandar** o que o terminal imprimiu e:

```bash
echo $XDG_SESSION_TYPE; gnome-shell --version 2>/dev/null || plasmashell --version
```
