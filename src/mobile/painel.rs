//! Faixa de baixo da tela de notas em tela estreita.
//!
//! O clin esconde o Daily Goals quando não cabem duas seções lado a lado
//! (menos de 42 colunas). No celular, elas passam a ficar uma sobre a outra.

use std::sync::atomic::{AtomicBool, Ordering};

use ratatui::layout::Rect;

use crate::app::App;
use crate::config::NotesSection;

const LARGURA_LADO_A_LADO: u16 = 42;
const ALTURA_DAS_METAS: u16 = 8;
const SOBRA_PARA_A_LISTA: u16 = 8;

static EMPILHADO: AtomicBool = AtomicBool::new(false);

pub(crate) fn empilhado() -> bool {
    EMPILHADO.load(Ordering::Relaxed)
}

/// Altura da faixa; todo cálculo de layout da tela de notas passa por aqui.
pub(crate) fn altura_da_faixa(app: &App, area: Rect) -> u16 {
    let base = app.list.calendar_height;
    let coluna = if app.list.preview_enabled {
        let previa = (app.list.preview_width_ratio.clamp(0.2, 0.8) * f32::from(area.width)).round();
        area.width.saturating_sub(previa as u16 + 1)
    } else {
        area.width
    };
    let secoes = app.active_strip_sections();
    let empilhar = app.config.ui.mobile_bar
        && secoes.len() == 2
        && secoes.contains(&NotesSection::Goals)
        && coluna < LARGURA_LADO_A_LADO
        && area.height >= base.max(9) + ALTURA_DAS_METAS + SOBRA_PARA_A_LISTA;
    EMPILHADO.store(empilhar, Ordering::Relaxed);
    if empilhar {
        base.max(9) + ALTURA_DAS_METAS
    } else {
        base
    }
}

/// Uma seção em cima da outra; as metas ficam com a altura fixa de que precisam.
pub(crate) fn empilhar(faixa: Rect) -> Vec<Rect> {
    let cima = faixa.height.saturating_sub(ALTURA_DAS_METAS);
    vec![
        Rect::new(faixa.x, faixa.y, faixa.width, cima),
        Rect::new(faixa.x, faixa.y + cima, faixa.width, faixa.height - cima),
    ]
}
