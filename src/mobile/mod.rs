//! Interface de celular: uma barra de botões grandes no rodapé.
//!
//! O resto do app desenha numa tela 3 linhas menor. Um toque na barra vira a
//! tecla correspondente, então nenhuma tela precisa saber que a barra existe.
//! Liga e desliga com `mobile_bar = true` na seção `[ui]` da configuração.

mod botoes;
pub(crate) mod painel;
mod tela;
pub(crate) mod topo;
mod toque;

pub(crate) use tela::MobileBackend;
pub(crate) use toque::traduzir;
