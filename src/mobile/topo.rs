//! Botão ≡ no canto de cima: mostra ou esconde a árvore de pastas.

use std::sync::atomic::{AtomicU16, Ordering};

use crossterm::event::KeyCode;
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::widgets::{Clear, Paragraph};

use crate::app::App;
use crate::config::NotesLayout;

/// Tecla interna que o botão envia; teclados de celular não a têm.
pub(crate) const TECLA: KeyCode = KeyCode::F(24);
const LARGURA: u16 = 5;

/// Linha onde o botão foi desenhado; `u16::MAX` quando não está na tela.
static LINHA: AtomicU16 = AtomicU16::new(u16::MAX);

pub(crate) fn esconder() {
    LINHA.store(u16::MAX, Ordering::Relaxed);
}

/// Desenha o botão e devolve o espaço que sobrou para o cabeçalho.
pub(crate) fn desenhar(frame: &mut Frame, app: &App, cabecalho: Rect) -> Rect {
    if !app.config.ui.mobile_bar || cabecalho.height == 0 || cabecalho.width <= LARGURA {
        return cabecalho;
    }
    LINHA.store(cabecalho.y, Ordering::Relaxed);
    // Apaga o título desenhado antes, para não sobrar letra embaixo do botão.
    frame.render_widget(Clear, cabecalho);
    frame.render_widget(
        Paragraph::new(" ≡ ").style(app.app_theme.hover_style()),
        Rect::new(cabecalho.x, cabecalho.y, LARGURA - 1, 1),
    );
    Rect::new(
        cabecalho.x + LARGURA,
        cabecalho.y,
        cabecalho.width - LARGURA,
        1,
    )
}

pub(crate) fn tocou(coluna: u16, linha: u16) -> bool {
    linha == LINHA.load(Ordering::Relaxed) && coluna < LARGURA
}

/// Alterna entre a árvore de pastas e o layout configurado.
pub(crate) fn alternar_arvore(app: &mut App) {
    let configurado = app.config.list.default_view.clone();
    app.list.notes_layout = if app.list.notes_layout != NotesLayout::Tree {
        NotesLayout::Tree
    } else if configurado == NotesLayout::Tree {
        NotesLayout::Grid
    } else {
        configurado
    };
    let raiz = app.notes_root_directory();
    app.enter_list_directory(raiz, 0);
}
