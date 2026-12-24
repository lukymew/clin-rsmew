//! Reserva o rodapé do terminal e desenha a barra.

use std::io::{self, Write};
use std::sync::atomic::Ordering;

use crossterm::{cursor, queue, style};
use ratatui::backend::{Backend, ClearType, CrosstermBackend, WindowSize};
use ratatui::buffer::Cell;
use ratatui::layout::{Position, Size};

use super::botoes::{ALTURA, ALTURA_MINIMA, BOTOES, faixa};
use super::toque::{LARGURA, TOPO};

/// Backend que reserva as últimas linhas do terminal para a barra.
pub(crate) struct MobileBackend<W: Write> {
    inner: CrosstermBackend<W>,
    ligada: bool,
}

impl<W: Write> MobileBackend<W> {
    pub(crate) fn new(inner: CrosstermBackend<W>, ligada: bool) -> Self {
        Self { inner, ligada }
    }

    fn medir(&self) -> io::Result<Size> {
        let real = self.inner.size()?;
        if self.ligada && real.height >= ALTURA_MINIMA {
            let altura = real.height - ALTURA;
            TOPO.store(altura, Ordering::Relaxed);
            LARGURA.store(real.width, Ordering::Relaxed);
            Ok(Size::new(real.width, altura))
        } else {
            TOPO.store(u16::MAX, Ordering::Relaxed);
            Ok(real)
        }
    }

    fn desenhar_barra(&mut self) -> io::Result<()> {
        let topo = TOPO.load(Ordering::Relaxed);
        if topo == u16::MAX {
            return Ok(());
        }
        let largura = LARGURA.load(Ordering::Relaxed);
        queue!(self.inner, cursor::SavePosition, style::ResetColor)?;
        for linha in 0..ALTURA {
            for (i, (nome, _)) in BOTOES.iter().enumerate() {
                let (a, b) = faixa(i as u16, largura);
                // Uma coluna vazia separa os botões.
                let w = usize::from((b - a).saturating_sub(1));
                let texto: String = if linha == 1 {
                    nome.chars().take(w).collect()
                } else {
                    String::new()
                };
                queue!(
                    self.inner,
                    cursor::MoveTo(a, topo + linha),
                    style::SetAttribute(style::Attribute::Reverse),
                    style::Print(format!("{texto:^w$}")),
                    style::SetAttribute(style::Attribute::Reset),
                    style::Print(" ")
                )?;
            }
        }
        queue!(self.inner, cursor::RestorePosition)
    }
}

impl<W: Write> Backend for MobileBackend<W> {
    type Error = io::Error;

    fn draw<'a, I>(&mut self, content: I) -> io::Result<()>
    where
        I: Iterator<Item = (u16, u16, &'a Cell)>,
    {
        self.inner.draw(content)
    }
    fn hide_cursor(&mut self) -> io::Result<()> {
        self.inner.hide_cursor()
    }
    fn show_cursor(&mut self) -> io::Result<()> {
        self.inner.show_cursor()
    }
    fn get_cursor_position(&mut self) -> io::Result<Position> {
        self.inner.get_cursor_position()
    }
    fn set_cursor_position<P: Into<Position>>(&mut self, position: P) -> io::Result<()> {
        self.inner.set_cursor_position(position)
    }
    fn clear(&mut self) -> io::Result<()> {
        self.inner.clear()
    }
    fn clear_region(&mut self, clear_type: ClearType) -> io::Result<()> {
        self.inner.clear_region(clear_type)
    }
    fn append_lines(&mut self, n: u16) -> io::Result<()> {
        self.inner.append_lines(n)
    }
    fn size(&self) -> io::Result<Size> {
        self.medir()
    }
    fn window_size(&mut self) -> io::Result<WindowSize> {
        let mut janela = self.inner.window_size()?;
        let tamanho = self.medir()?;
        if janela.columns_rows.height > 0 {
            janela.pixels.height = (u32::from(janela.pixels.height) * u32::from(tamanho.height)
                / u32::from(janela.columns_rows.height)) as u16;
        }
        janela.columns_rows = tamanho;
        Ok(janela)
    }
    fn flush(&mut self) -> io::Result<()> {
        self.desenhar_barra()?;
        Backend::flush(&mut self.inner)
    }
}
