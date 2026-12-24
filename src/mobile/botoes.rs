//! Quais botões existem e onde cada um fica. Para mudar a barra, é só aqui.

use crossterm::event::KeyCode;

pub(super) const ALTURA: u16 = 3;
pub(super) const ALTURA_MINIMA: u16 = 12;
pub(super) const BOTOES: [(&str, KeyCode); 5] = [
    ("VOLTAR", KeyCode::Esc),
    ("▲", KeyCode::Up),
    ("▼", KeyCode::Down),
    ("OK", KeyCode::Enter),
    ("MENU", KeyCode::F(6)),
];

/// Divide a largura entre os botões sem deixar sobra.
pub(super) fn faixa(i: u16, largura: u16) -> (u16, u16) {
    let n = BOTOES.len() as u32;
    let corte = |i: u16| (u32::from(i) * u32::from(largura) / n) as u16;
    (corte(i), corte(i + 1))
}

pub(super) fn botao_em(coluna: u16, largura: u16) -> Option<KeyCode> {
    (0..BOTOES.len() as u16)
        .find(|&i| {
            let (a, b) = faixa(i, largura);
            coluna >= a && coluna < b
        })
        .map(|i| BOTOES[usize::from(i)].1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn todo_toque_na_barra_cai_em_um_botao() {
        for largura in [20, 37, 80] {
            assert!((0..largura).all(|c| botao_em(c, largura).is_some()));
            assert_eq!(botao_em(0, largura), Some(KeyCode::Esc));
            assert_eq!(botao_em(largura - 1, largura), Some(KeyCode::F(6)));
        }
    }
}
