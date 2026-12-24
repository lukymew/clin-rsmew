//! Converte toques na barra em teclas.

use std::sync::atomic::{AtomicBool, AtomicU16, Ordering};

use crossterm::event::{Event, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};

use super::botoes::botao_em;
use super::topo;

/// Primeira linha da barra; `u16::MAX` quando não há barra.
pub(super) static TOPO: AtomicU16 = AtomicU16::new(u16::MAX);
pub(super) static LARGURA: AtomicU16 = AtomicU16::new(0);
static TOCANDO: AtomicBool = AtomicBool::new(false);

/// Converte toques na barra em teclas. Outros eventos passam sem mudança.
pub(crate) fn traduzir(ev: Event) -> Event {
    let Event::Mouse(m) = ev else { return ev };
    if !TOCANDO.load(Ordering::Relaxed)
        && m.kind == MouseEventKind::Down(MouseButton::Left)
        && topo::tocou(m.column, m.row)
    {
        TOCANDO.store(true, Ordering::Relaxed);
        return Event::Key(KeyEvent::new(topo::TECLA, KeyModifiers::NONE));
    }
    let barra = TOPO.load(Ordering::Relaxed);
    // Um toque que começou na barra é consumido até o dedo sair da tela.
    if TOCANDO.load(Ordering::Relaxed) {
        if matches!(m.kind, MouseEventKind::Up(_)) {
            TOCANDO.store(false, Ordering::Relaxed);
        }
        return Event::FocusGained;
    }
    if barra == u16::MAX || m.row < barra {
        return ev;
    }
    match m.kind {
        MouseEventKind::Down(MouseButton::Left) => {
            TOCANDO.store(true, Ordering::Relaxed);
            botao_em(m.column, LARGURA.load(Ordering::Relaxed))
                .map_or(Event::FocusGained, |tecla| {
                    Event::Key(KeyEvent::new(tecla, KeyModifiers::NONE))
                })
        }
        // Arrasto ou soltura que veio da área do app: mantém dentro dela.
        _ => Event::Mouse(MouseEvent {
            row: barra.saturating_sub(1),
            ..m
        }),
    }
}
