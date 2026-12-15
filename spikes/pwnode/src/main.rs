//! Prova 2 do M0: o app cria um microfone virtual "Echoforge" no PipeWire.
//!
//! Dois fluxos (streams) no PipeWire:
//!   captura (o microfone)  ─► Signalsmith (orc) ─► fila sem trava ─► fonte "Echoforge" (Audio/Source)
//! O Discord, o WhatsApp Web ou o `pw-record` escolhem "Echoforge" como microfone.
//!
//! Uso:
//!   cargo run --release                         # microfone padrão → Echoforge, voz de orc
//!   cargo run --release -- --tom -5 --timbre -4 --bloco 60
//!   cargo run --release -- --microfone alsa_input.pci-0000_00_1f.3.analog-stereo   (nome do `pactl list sources short`)
//!   cargo run --release -- --arquivo voz.wav    # sem microfone: toca o arquivo em loop pela fonte (teste)

use pipewire as pw;
use pw::{properties::properties, spa};
use signalsmith_stretch::Stretch;
use spa::pod::Pod;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::sync::Arc;

const TAXA: u32 = 48_000;
const MAX_QUANTUM: usize = 8192;

struct Opcoes {
    tom: f32,
    timbre: f32,
    bloco_ms: usize,
    arquivo: Option<String>,
    microfone: Option<String>,
}

fn opcoes() -> Opcoes {
    let mut o = Opcoes { tom: -5.0, timbre: -4.0, bloco_ms: 60, arquivo: None, microfone: None };
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut i = 0;
    while i < args.len() {
        let valor = args.get(i + 1).cloned().unwrap_or_default();
        match args[i].as_str() {
            "--tom" => o.tom = valor.parse().expect("--tom precisa de um número (semitons)"),
            "--timbre" => o.timbre = valor.parse().expect("--timbre precisa de um número (semitons)"),
            "--bloco" => o.bloco_ms = valor.parse().expect("--bloco precisa de um número (ms)"),
            "--arquivo" => o.arquivo = Some(valor),
            "--microfone" => o.microfone = Some(valor),
            outro => panic!("opção desconhecida: {outro}"),
        }
        i += 2;
    }
    o
}

/// Medidores que a thread de áudio escreve e a principal lê (sem trava).
#[derive(Default)]
struct Medidores {
    pico_entrada: AtomicU32, // f32 em bits
    pico_saida: AtomicU32,
    faltou: AtomicU64,   // vezes que a fonte pediu som e a fila estava vazia
    quantum: AtomicU32,  // tamanho do bloco que o PipeWire está usando
    descartado: AtomicU64, // amostras velhas jogadas fora pra o atraso não crescer
}

fn formato_mono() -> Vec<u8> {
    let mut info = spa::param::audio::AudioInfoRaw::new();
    info.set_format(spa::param::audio::AudioFormat::F32LE);
    info.set_rate(TAXA);
    info.set_channels(1);
    let mut pos = [0; spa::param::audio::MAX_CHANNELS];
    pos[0] = pw::spa::sys::SPA_AUDIO_CHANNEL_MONO;
    info.set_position(pos);
    pw::spa::pod::serialize::PodSerializer::serialize(
        std::io::Cursor::new(Vec::new()),
        &pw::spa::pod::Value::Object(pw::spa::pod::Object {
            type_: pw::spa::utils::SpaTypes::ObjectParamFormat.as_raw(),
            id: pw::spa::param::ParamType::EnumFormat.as_raw(),
            properties: info.into(),
        }),
    )
    .expect("montar o formato")
    .0
    .into_inner()
}

fn ler_wav(caminho: &str) -> Vec<f32> {
    let mut r = hound::WavReader::open(caminho).unwrap_or_else(|e| panic!("não consegui abrir {caminho}: {e}"));
    let spec = r.spec();
    let canais = spec.channels as usize;
    let v: Vec<f32> = match spec.sample_format {
        hound::SampleFormat::Float => r.samples::<f32>().map(|s| s.unwrap()).collect(),
        hound::SampleFormat::Int => {
            let e = (1i64 << (spec.bits_per_sample - 1)) as f32;
            r.samples::<i32>().map(|s| s.unwrap() as f32 / e).collect()
        }
    };
    v.chunks(canais).map(|c| c[0]).collect()
}

fn novo_stretch(o: &Opcoes) -> Stretch {
    let bloco = TAXA as usize * o.bloco_ms / 1000;
    let mut s = Stretch::new(1, bloco, bloco / 4);
    s.set_transpose_factor_semitones(o.tom, None);
    s.set_formant_factor_semitones(o.timbre, true);
    s
}

fn guardar_pico(a: &AtomicU32, x: &[f32]) {
    let p = x.iter().fold(0.0f32, |m, v| m.max(v.abs()));
    let atual = f32::from_bits(a.load(Ordering::Relaxed));
    a.store(p.max(atual).to_bits(), Ordering::Relaxed);
}

fn main() -> Result<(), pw::Error> {
    let o = opcoes();
    pw::init();
    let mainloop = pw::main_loop::MainLoopRc::new(None)?;
    let context = pw::context::ContextRc::new(&mainloop, None)?;
    let core = context.connect_rc(None)?;
    let med = Arc::new(Medidores::default());

    // Fila entre a captura e a fonte. Começa com um quantum de silêncio pra a fonte não passar fome no início.
    let (mut prod, mut cons) = rtrb::RingBuffer::<f32>::new(MAX_QUANTUM * 4);
    for _ in 0..1024 {
        let _ = prod.push(0.0);
    }

    let mut stretch = novo_stretch(&o);
    let latencia_stretch = (stretch.input_latency() + stretch.output_latency()) as f32 * 1000.0 / TAXA as f32;

    // ---------- fonte "Echoforge": o microfone virtual ----------
    let fonte = pw::stream::StreamBox::new(
        &core,
        "echoforge-fonte",
        properties! {
            "media.type" => "Audio",
            "media.class" => "Audio/Source",
            "node.name" => "echoforge",
            "node.description" => "Echoforge",
            "media.role" => "Communication",
            "node.latency" => "256/48000",
            "priority.session" => "1",
            "priority.driver" => "1",
        },
    )?;

    let modo_arquivo = o.arquivo.as_ref().map(|c| ler_wav(c));
    struct EstadoFonte {
        arquivo: Option<(Vec<f32>, usize, Stretch, Vec<f32>)>,
    }
    let estado_fonte = EstadoFonte {
        arquivo: modo_arquivo.map(|v| (v, 0usize, novo_stretch(&o), vec![0.0f32; MAX_QUANTUM])),
    };
    let med_f = med.clone();
    let _ouvinte_fonte = fonte
        .add_local_listener_with_user_data(estado_fonte)
        .process(move |stream, est| {
            let Some(mut buffer) = stream.dequeue_buffer() else { return };
            // Quanto o PipeWire quer neste ciclo (o buffer em si é maior). 0 = não informou.
            let pedido = buffer.requested() as usize;
            let datas = buffer.datas_mut();
            let Some(dados) = datas.first_mut() else { return };
            let n = if let Some(bytes) = dados.data() {
                let amostras: &mut [f32] = bytemuck_f32(bytes);
                let n = if pedido > 0 { pedido } else { 1024 }.min(amostras.len()).min(MAX_QUANTUM);
                med_f.quantum.store(n as u32, Ordering::Relaxed);
                match &mut est.arquivo {
                    // modo de teste: o "microfone" é o arquivo, tocado em loop
                    Some((voz, pos, st, entrada)) => {
                        for e in entrada[..n].iter_mut() {
                            *e = voz[*pos];
                            *pos = (*pos + 1) % voz.len();
                        }
                        guardar_pico(&med_f.pico_entrada, &entrada[..n]);
                        st.process(&entrada[..n], &mut amostras[..n]);
                    }
                    None => {
                        // Se a fila acumulou (a fonte ficou um tempo sem ninguém ouvindo, ou a captura correu na
                        // frente), joga fora o som velho: atraso fixo vale mais que não perder nada.
                        let folga = 2 * n.max(256);
                        let sobra = cons.slots().saturating_sub(n + folga);
                        if sobra > 0 {
                            if let Ok(pedaco) = cons.read_chunk(sobra) {
                                pedaco.commit_all();
                            }
                            med_f.descartado.fetch_add(sobra as u64, Ordering::Relaxed);
                        }
                        for a in amostras[..n].iter_mut() {
                            *a = match cons.pop() {
                                Ok(v) => v,
                                Err(_) => {
                                    med_f.faltou.fetch_add(1, Ordering::Relaxed);
                                    0.0
                                }
                            };
                        }
                    }
                }
                guardar_pico(&med_f.pico_saida, &amostras[..n]);
                n
            } else {
                0
            };
            let chunk = dados.chunk_mut();
            *chunk.offset_mut() = 0;
            *chunk.stride_mut() = 4;
            *chunk.size_mut() = (n * 4) as u32;
        })
        .register()?;

    let fmt = formato_mono();
    let mut params = [Pod::from_bytes(&fmt).unwrap()];
    // Sem AUTOCONNECT: a fonte não se liga a nada; quem quer ouvir (Discord) é que se liga nela.
    fonte.connect(
        spa::utils::Direction::Output,
        None,
        pw::stream::StreamFlags::MAP_BUFFERS | pw::stream::StreamFlags::RT_PROCESS,
        &mut params,
    )?;

    // ---------- captura do microfone (só fora do modo arquivo) ----------
    // A captura nunca pode cair no próprio Echoforge (vira um laço). Sem --microfone, usa o padrão do sistema,
    // e o Echoforge fica com prioridade baixa pra nunca virar o padrão.
    let mut props_captura = properties! {
            "media.type" => "Audio",
            "media.category" => "Capture",
            "media.role" => "Communication",
            "node.name" => "echoforge-captura",
            "node.description" => "Echoforge (entrada)",
            "node.latency" => "256/48000",
            "node.dont-reconnect" => "true",
    };
    if let Some(m) = &o.microfone {
        props_captura.insert("target.object", m.as_str());
    }
    let captura = pw::stream::StreamBox::new(&core, "echoforge-captura", props_captura)?;
    let mut saida_tmp = vec![0.0f32; MAX_QUANTUM];
    let med_c = med.clone();
    let _ouvinte_captura = captura
        .add_local_listener_with_user_data(())
        .process(move |stream, _| {
            let Some(mut buffer) = stream.dequeue_buffer() else { return };
            let datas = buffer.datas_mut();
            let Some(dados) = datas.first_mut() else { return };
            let tamanho = dados.chunk().size() as usize / 4;
            let Some(bytes) = dados.data() else { return };
            let entrada: &[f32] = bytemuck_f32(bytes);
            let n = tamanho.min(entrada.len()).min(MAX_QUANTUM);
            guardar_pico(&med_c.pico_entrada, &entrada[..n]);
            stretch.process(&entrada[..n], &mut saida_tmp[..n]);
            for v in &saida_tmp[..n] {
                let _ = prod.push(*v); // fila cheia = a fonte não está sendo ouvida; descarta
            }
        })
        .register()?;
    if o.arquivo.is_none() {
        let fmt = formato_mono();
        let mut params = [Pod::from_bytes(&fmt).unwrap()];
        captura.connect(
            spa::utils::Direction::Input,
            None,
            pw::stream::StreamFlags::AUTOCONNECT | pw::stream::StreamFlags::MAP_BUFFERS | pw::stream::StreamFlags::RT_PROCESS,
            &mut params,
        )?;
    }

    println!(
        "Microfone virtual \"Echoforge\" no ar: tom {} st, timbre {} st, bloco {} ms (atraso do Signalsmith: {:.0} ms).",
        o.tom, o.timbre, o.bloco_ms, latencia_stretch
    );
    println!("{}", if o.arquivo.is_some() { "Modo arquivo: tocando o WAV em loop." } else { "Fale no microfone. Ctrl+C pra sair." });

    // A cada segundo, mostra os medidores (lidos sem trava).
    let med_t = med.clone();
    let timer = mainloop.loop_().add_timer(move |_| {
        let e = f32::from_bits(med_t.pico_entrada.swap(0, Ordering::Relaxed));
        let s = f32::from_bits(med_t.pico_saida.swap(0, Ordering::Relaxed));
        let q = med_t.quantum.load(Ordering::Relaxed);
        let f = med_t.faltou.load(Ordering::Relaxed);
        let d = med_t.descartado.load(Ordering::Relaxed);
        let atraso_total = latencia_stretch + q as f32 * 1000.0 / TAXA as f32 * 2.0;
        println!(
            "entrada {:>5.2} | saída {:>5.2} | quantum {q} ({:.1} ms) | faltou {f} | descartou {d} | atraso estimado ~{atraso_total:.0} ms",
            e, s, q as f32 * 1000.0 / TAXA as f32
        );
    });
    timer.update_timer(Some(std::time::Duration::from_secs(1)), Some(std::time::Duration::from_secs(1))).into_result()?;

    mainloop.run();
    Ok(())
}

/// Os buffers do PipeWire chegam como bytes; o formato combinado é f32 little-endian.
fn bytemuck_f32(bytes: &mut [u8]) -> &mut [f32] {
    let n = bytes.len() / 4;
    assert_eq!(bytes.as_ptr() as usize % 4, 0, "buffer do PipeWire desalinhado");
    // SAFETY: o PipeWire entrega memória alinhada pra amostras f32 no formato que pedimos (F32LE).
    unsafe { std::slice::from_raw_parts_mut(bytes.as_mut_ptr() as *mut f32, n) }
}
