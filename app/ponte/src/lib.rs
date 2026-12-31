// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! A ponte entre o aplicativo de celular (Flutter) e o nucleo. O [`api`] e' escrito a mao e so' traduz: nenhuma regra mora
//! aqui. O `frb_generated.rs` sai do gerador do `flutter_rust_bridge`, a partir dele.

#[forbid(unsafe_code)]
pub mod api;
// o gerador fecha cada lista de opcoes com um ramo que nunca roda, e o escreve com `unimplemented!`
#[allow(
    clippy::unimplemented,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic
)]
mod frb_generated;
