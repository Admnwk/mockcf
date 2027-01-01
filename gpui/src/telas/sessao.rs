// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! O que esta janela ainda nao terminou, e quem precisa saber disso antes de o sistema encerrar a sessao.

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

#[cfg(windows)]
#[path = "sessao_windows.rs"]
mod windows;
#[cfg(windows)]
pub(super) use windows::vigiar;

/// O que ainda nao terminou nesta janela.
#[derive(Debug, Default)]
pub(super) struct Pendente {
    /// A ficha tem alteracao por salvar, ou esta' gravando.
    pub(super) por_salvar: AtomicBool,
    /// Quantas exclusoes pedidas numa lista ainda nao voltaram. A pessoa pode ja' estar em outra tela.
    pub(super) excluindo: AtomicUsize,
}

impl Pendente {
    pub(super) fn excluindo(&self) -> bool {
        self.excluindo.load(Ordering::Relaxed) > 0
    }
}

/// No Linux ninguem pergunta a' janela antes de encerrar a sessao: o que esta' por salvar se perde. O README diz.
#[cfg(not(windows))]
pub(super) fn vigiar(_: &gpui_kit::Window, _: std::sync::Arc<Pendente>) {
    tracing::info!("este sistema encerra a sessao sem esperar a ficha por salvar");
}
