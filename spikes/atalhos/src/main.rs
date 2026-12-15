//! Prova 3 do M0: atalhos globais pelo portal do Wayland (GlobalShortcuts), com outro app em foco.
//!
//! Registra 4 atalhos e imprime quando cada um é apertado e solto. O "segurar pra falar" precisa do soltar.
//! Uso: `cargo run --release`. Na primeira vez o GNOME/KDE abre uma janela pedindo pra aceitar os atalhos.
//! Depois clique no Discord (ou em qualquer janela) e aperte as teclas.

use ashpd::desktop::global_shortcuts::{BindShortcutsOptions, GlobalShortcuts, NewShortcut};
use ashpd::desktop::CreateSessionOptions;
use futures_util::StreamExt;
use std::time::Instant;

#[tokio::main]
async fn main() {
    if let Err(e) = rodar().await {
        eprintln!("\nERRO: {e}");
        eprintln!("Se diz que a interface não existe, este GNOME/KDE não tem o portal de atalhos globais.");
        eprintln!("Manda junto: `gnome-shell --version` (ou `plasmashell --version`) e `echo $XDG_SESSION_TYPE`.");
        std::process::exit(1);
    }
}

async fn rodar() -> ashpd::Result<()> {
    let portal = GlobalShortcuts::new().await?;
    println!("Portal de atalhos encontrado (versão {}).", portal.version());
    let sessao = portal.create_session(CreateSessionOptions::default()).await?;

    let atalhos = [
        NewShortcut::new("npc-1", "Echoforge: NPC 1").preferred_trigger("<Control><Alt>1"),
        NewShortcut::new("npc-2", "Echoforge: NPC 2").preferred_trigger("<Control><Alt>2"),
        NewShortcut::new("voz-normal", "Echoforge: voz normal").preferred_trigger("<Control><Alt>0"),
        NewShortcut::new("segurar", "Echoforge: segurar pra falar").preferred_trigger("<Control><Alt>space"),
    ];
    let resposta = portal.bind_shortcuts(&sessao, &atalhos, None, BindShortcutsOptions::default()).await?.response()?;
    println!("\nAtalhos aceitos:");
    for a in resposta.shortcuts() {
        println!("  {:<12} {:<32} tecla: {}", a.id(), a.description(), a.trigger_description());
    }
    println!("\nClique em outra janela (o Discord) e aperte os atalhos. Ctrl+C pra sair.\n");

    let mut apertou = portal.receive_activated().await?;
    let mut soltou = portal.receive_deactivated().await?;
    let inicio = Instant::now();
    let mut desde_apertar = Instant::now();
    loop {
        tokio::select! {
            Some(a) = apertou.next() => {
                desde_apertar = Instant::now();
                println!("[{:>7.2} s] APERTOU {}", inicio.elapsed().as_secs_f32(), a.shortcut_id());
            }
            Some(s) = soltou.next() => {
                println!("[{:>7.2} s] SOLTOU  {}  (segurou {} ms)", inicio.elapsed().as_secs_f32(), s.shortcut_id(), desde_apertar.elapsed().as_millis());
            }
            else => break,
        }
    }
    Ok(())
}
