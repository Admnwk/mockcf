// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! A janela nativa do mockcf. Usa o nucleo direto, sem servidor e sem HTTP. O banco e' o da versao web quando os dois usam a
//! mesma pasta de dados: a que esta' ao lado dos programas, ou a que se diz em `--dados`.
//!
//! * [`regras`]: como um valor se mostra e como se anda pela lista, sem janela;
//! * [`servicos`]: a ponte com o nucleo;
//! * [`preferencias`]: o tema e o menu fixo desta pessoa;
//! * `telas`: a janela, no Windows e no Linux.

#![cfg_attr(test, allow(clippy::expect_used, clippy::panic, clippy::unwrap_used))]

pub mod preferencias;
pub mod regras;
pub mod servicos;
#[cfg(any(windows, target_os = "linux"))]
pub mod telas;
