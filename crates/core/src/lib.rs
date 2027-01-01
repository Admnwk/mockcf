// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Nucleo do mockcf: as regras do cadastro e o banco. Nao conhece HTTP, tela nem linha de comando, para servir igual a um
//! servidor, a uma janela nativa ou a um aplicativo.

mod banco;
pub mod categoria;
pub mod cep;
mod chave;
pub mod contato;
pub mod copia;
pub mod dicionario;
mod erro;
pub mod mascara;
pub mod pagina;
pub mod parametro;
mod recorte;
pub mod relatorio;
pub mod resumo;
mod semente;
pub mod texto;

pub use banco::Banco;
pub use erro::{Erro, Resultado};
