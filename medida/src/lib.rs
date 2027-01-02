// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Mede duas implementacoes do mockcf pelas regras de `docs/METODOLOGIA.md`.

pub mod conferencia;
pub mod conta;
#[cfg(windows)]
mod janela;
#[cfg(target_os = "linux")]
#[path = "janela_linux.rs"]
mod janela;
pub mod massa;
pub mod navegador;
pub mod pedido;
pub mod prazo;
pub mod regras;
pub mod relatorio;
pub mod servidor;
pub mod telas;
pub mod testes;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum Falha {
    #[error("{0}")]
    Arquivo(#[from] std::io::Error),
    #[error("banco: {0}")]
    Sqlite(#[from] sqlx::Error),
    #[error("banco: {0}")]
    Banco(String),
    #[error("servidor: {0}")]
    Servidor(String),
    #[error("pedido: {0}")]
    Pedido(String),
    #[error("resposta: {0}")]
    Resposta(String),
    #[error("nao consegui ver o computador: {0}")]
    Sistema(#[from] sysinfo::Error),
    #[error("resultado: {0}")]
    Resultado(#[from] serde_json::Error),
}
