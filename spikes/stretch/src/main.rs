//! Prova 1 do M0: o Signalsmith Stretch pelo crate do crates.io.
//!
//! Responde: (a) o timbre (formantes) funciona? (b) qual o atraso com bloco de 40, 60 e 80 ms?
//! (c) quanto custa de CPU? E grava WAVs pra ouvir.
//!
//! Uso: `cargo run --release` (voz sintética) ou `cargo run --release -- minha-voz.wav`
//! (qualquer WAV; usa só o primeiro canal). Os arquivos saem em `saida/`.

use signalsmith_stretch::Stretch;
use std::time::Instant;

const TAXA: u32 = 48_000;
const BLOCO_RT: usize = 128; // o tamanho de bloco que o PipeWire vai entregar ao vivo

fn main() {
    let entrada = std::env::args().nth(1);
    let (sinal, nome) = match &entrada {
        Some(caminho) => (ler_wav(caminho), "sua-voz"),
        None => (voz_sintetica(150.0, 4.0), "sintetica"),
    };
    std::fs::create_dir_all("saida").expect("criar a pasta saida/");
    salvar_wav(&format!("saida/{nome}-original.wav"), &sinal);

    println!("# Prova 1: Signalsmith Stretch (crate signalsmith-stretch 0.1.3)\n");
    println!("Entrada: {nome}, {:.1} s a {TAXA} Hz, processada em blocos de {BLOCO_RT} amostras.\n", sinal.len() as f32 / TAXA as f32);

    // (a) tom: seno puro de 220 Hz descendo 5 semitons tem que sair em ~164,8 Hz.
    let seno: Vec<f32> = (0..TAXA as usize * 2).map(|i| 0.5 * (2.0 * std::f32::consts::PI * 220.0 * i as f32 / TAXA as f32).sin()).collect();
    let (saida_seno, _) = forjar(&seno, 60, -5.0, 0.0);
    let f = frequencia(&saida_seno[TAXA as usize..]);
    println!("Tom: seno de 220 Hz com tom −5 st saiu em {f:.1} Hz (esperado 164,8).");

    // (b) timbre: com o tom parado, subir o timbre tem que levar o brilho (centroide) pra cima, e descer pra baixo.
    let (grave, _) = forjar(&sinal, 60, 0.0, -6.0);
    let (agudo, _) = forjar(&sinal, 60, 0.0, 6.0);
    let c0 = centroide(&sinal);
    println!(
        "Timbre: centroide {:.0} Hz (original) → {:.0} Hz (timbre −6) e {:.0} Hz (timbre +6); o tom fica {:.1} / {:.1} Hz.",
        c0, centroide(&grave), centroide(&agudo), frequencia(&grave[TAXA as usize..]), frequencia(&agudo[TAXA as usize..])
    );

    // (c) atraso e CPU por tamanho de bloco, com a voz de orc (tom −5, timbre −4).
    println!("\n| Bloco | Atraso informado | Atraso medido | CPU (1 núcleo) | Arquivo |");
    println!("|---|---|---|---|---|");
    for bloco_ms in [40usize, 60, 80, 120] {
        let (orc, info) = forjar(&sinal, bloco_ms, -5.0, -4.0);
        let medido = atraso_medido(bloco_ms);
        let arquivo = format!("saida/{nome}-orc-{bloco_ms}ms.wav");
        salvar_wav(&arquivo, &orc);
        println!(
            "| {bloco_ms} ms | {:.1} ms | {:.1} ms | {:.1}% | `{arquivo}` |",
            info.atraso_amostras as f32 * 1000.0 / TAXA as f32,
            medido,
            info.cpu * 100.0
        );
    }
    let (fada, _) = forjar(&sinal, 60, 7.0, 5.0);
    salvar_wav(&format!("saida/{nome}-fada-60ms.wav"), &fada);
    salvar_wav(&format!("saida/{nome}-timbre-menos6.wav"), &grave);
    salvar_wav(&format!("saida/{nome}-timbre-mais6.wav"), &agudo);
}

struct Info {
    atraso_amostras: usize,
    cpu: f32,
}

fn novo(bloco_ms: usize, tom: f32, timbre: f32) -> Stretch {
    let bloco = TAXA as usize * bloco_ms / 1000;
    let mut s = Stretch::new(1, bloco, bloco / 4);
    s.set_transpose_factor_semitones(tom, None);
    // compensate_pitch = true: com o tom mudando, os formantes ficam onde estavam, e o timbre mexe neles à parte.
    s.set_formant_factor_semitones(timbre, true);
    s
}

/// Processa como o ao vivo vai processar: blocos de 128 amostras, entrada e saída do mesmo tamanho.
fn forjar(sinal: &[f32], bloco_ms: usize, tom: f32, timbre: f32) -> (Vec<f32>, Info) {
    let mut s = novo(bloco_ms, tom, timbre);
    let atraso = s.input_latency() + s.output_latency();
    let mut saida = vec![0.0; sinal.len() + atraso];
    let mut entrada = sinal.to_vec();
    entrada.resize(sinal.len() + atraso, 0.0);
    let inicio = Instant::now();
    for (e, o) in entrada.chunks(BLOCO_RT).zip(saida.chunks_mut(BLOCO_RT)) {
        if e.len() == BLOCO_RT {
            s.process(e, o);
        }
    }
    let gasto = inicio.elapsed().as_secs_f32();
    let duracao = entrada.len() as f32 / TAXA as f32;
    // Tira o atraso pra o arquivo ficar alinhado com o original.
    (saida[atraso..].to_vec(), Info { atraso_amostras: atraso, cpu: gasto / duracao })
}

/// Atraso de verdade: um estalo entra no tempo 0; onde está o pico na saída?
fn atraso_medido(bloco_ms: usize) -> f32 {
    let mut s = novo(bloco_ms, -5.0, -4.0);
    let n = TAXA as usize;
    let mut entrada = vec![0.0f32; n];
    // um "estalo" com corpo (meio segundo de silêncio antes, pra o processador assentar)
    let t0 = n / 2;
    for i in 0..480 {
        entrada[t0 + i] = (2.0 * std::f32::consts::PI * 300.0 * i as f32 / TAXA as f32).sin() * (1.0 - i as f32 / 480.0);
    }
    let mut saida = vec![0.0f32; n];
    for (e, o) in entrada.chunks(BLOCO_RT).zip(saida.chunks_mut(BLOCO_RT)) {
        s.process(e, o);
    }
    // primeiro ponto em que a saída passa de 10% do pico de entrada
    let limiar = 0.1;
    let primeiro = saida.iter().position(|v| v.abs() > limiar).unwrap_or(n);
    (primeiro as f32 - t0 as f32) * 1000.0 / TAXA as f32
}

/// Uma "voz" de teste: pulso glotal em 150 Hz com vibrato, filtrado por três formantes de vogal "a".
fn voz_sintetica(f0: f32, segundos: f32) -> Vec<f32> {
    let n = (TAXA as f32 * segundos) as usize;
    let mut fase = 0.0f32;
    let mut pulso = Vec::with_capacity(n);
    for i in 0..n {
        let t = i as f32 / TAXA as f32;
        let f = f0 * (1.0 + 0.02 * (2.0 * std::f32::consts::PI * 5.0 * t).sin());
        fase += f / TAXA as f32;
        if fase >= 1.0 {
            fase -= 1.0;
        }
        pulso.push(1.0 - 2.0 * fase); // dente de serra: rico em harmônicos
    }
    let mut out = vec![0.0f32; n];
    for (fc, bw, g) in [(800.0, 80.0, 1.0), (1200.0, 90.0, 0.6), (2500.0, 120.0, 0.3)] {
        let r = (-std::f32::consts::PI * bw / TAXA as f32).exp();
        let th = 2.0 * std::f32::consts::PI * fc / TAXA as f32;
        let (a1, a2) = (-2.0 * r * th.cos(), r * r);
        let (mut y1, mut y2) = (0.0f32, 0.0f32);
        for i in 0..n {
            let y = (1.0 - r) * pulso[i] - a1 * y1 - a2 * y2;
            y2 = y1;
            y1 = y;
            out[i] += g * y;
        }
    }
    let pico = out.iter().fold(0.0f32, |m, v| m.max(v.abs()));
    // silabas: liga e desliga a cada 0,4 s, pra parecer fala
    out.iter().enumerate().map(|(i, v)| v / pico * 0.7 * if (i / (TAXA as usize * 2 / 5)) % 3 == 2 { 0.0 } else { 1.0 }).collect()
}

/// Frequência fundamental por autocorrelação (60–1000 Hz).
fn frequencia(x: &[f32]) -> f32 {
    let x = &x[..x.len().min(TAXA as usize / 2)];
    let (min_lag, max_lag) = (TAXA as usize / 1000, TAXA as usize / 60);
    let mut melhor = (0usize, f32::MIN);
    let corr = |lag: usize| x.iter().zip(&x[lag..]).map(|(a, b)| a * b).sum::<f32>();
    for lag in min_lag..max_lag {
        let c = corr(lag);
        if c > melhor.1 {
            melhor = (lag, c);
        }
    }
    // interpolação parabólica pra afinar
    let l = melhor.0;
    let (a, b, c) = (corr(l - 1), corr(l), corr(l + 1));
    let d = 0.5 * (a - c) / (a - 2.0 * b + c);
    TAXA as f32 / (l as f32 + d)
}

/// Centroide espectral (o "brilho"), por uma DFT simples de trechos de 2048 amostras.
fn centroide(x: &[f32]) -> f32 {
    let n = 2048;
    let (mut soma_fm, mut soma_m) = (0.0f64, 0.0f64);
    for trecho in x.chunks(n * 4).filter(|t| t.len() >= n) {
        let t = &trecho[..n];
        for k in (1..n / 2).step_by(4) {
            let (mut re, mut im) = (0.0f64, 0.0f64);
            for (i, v) in t.iter().enumerate() {
                let janela = 0.5 - 0.5 * (2.0 * std::f64::consts::PI * i as f64 / n as f64).cos();
                let ang = -2.0 * std::f64::consts::PI * (k * i) as f64 / n as f64;
                re += *v as f64 * janela * ang.cos();
                im += *v as f64 * janela * ang.sin();
            }
            let m = (re * re + im * im).sqrt();
            soma_fm += m * k as f64 * TAXA as f64 / n as f64;
            soma_m += m;
        }
    }
    (soma_fm / soma_m.max(1e-9)) as f32
}

fn ler_wav(caminho: &str) -> Vec<f32> {
    let mut r = hound::WavReader::open(caminho).unwrap_or_else(|e| panic!("não consegui abrir {caminho}: {e}"));
    let spec = r.spec();
    if spec.sample_rate != TAXA {
        eprintln!("Aviso: o arquivo está em {} Hz; a prova supõe {TAXA} Hz (o tom vai sair errado). Converta com: ffmpeg -i entrada -ar 48000 -ac 1 voz.wav", spec.sample_rate);
    }
    let canais = spec.channels as usize;
    let amostras: Vec<f32> = match spec.sample_format {
        hound::SampleFormat::Float => r.samples::<f32>().map(|s| s.unwrap()).collect(),
        hound::SampleFormat::Int => {
            let escala = (1i64 << (spec.bits_per_sample - 1)) as f32;
            r.samples::<i32>().map(|s| s.unwrap() as f32 / escala).collect()
        }
    };
    amostras.chunks(canais).map(|c| c[0]).collect()
}

fn salvar_wav(caminho: &str, x: &[f32]) {
    let spec = hound::WavSpec { channels: 1, sample_rate: TAXA, bits_per_sample: 16, sample_format: hound::SampleFormat::Int };
    let mut w = hound::WavWriter::create(caminho, spec).expect("criar wav");
    for v in x {
        w.write_sample((v.clamp(-1.0, 1.0) * 32767.0) as i16).expect("escrever wav");
    }
    w.finalize().expect("fechar wav");
}

#[test]
fn medidor_acerta_seno_puro() {
    for f in [164.81f32, 220.0] {
        let s: Vec<f32> = (0..TAXA as usize).map(|i| (2.0 * std::f32::consts::PI * f * i as f32 / TAXA as f32).sin()).collect();
        println!("seno {f} → medido {}", frequencia(&s));
    }
    for bloco in [40usize, 120] {
        let s: Vec<f32> = (0..TAXA as usize * 2).map(|i| 0.5 * (2.0 * std::f32::consts::PI * 220.0 * i as f32 / TAXA as f32).sin()).collect();
        let (o, _) = forjar(&s, bloco, -5.0, 0.0);
        println!("bloco {bloco} ms → {}", frequencia(&o[TAXA as usize..]));
    }
}
