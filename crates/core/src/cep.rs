// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

use serde::Serialize;
use sqlx::FromRow;

use crate::{Banco, Erro, Resultado, texto};

/// Endereco da tabela local. Sao dados de exemplo: nenhum pedido sai da maquina.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, FromRow)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct Cep {
    pub cep: String,
    pub logradouro: String,
    pub bairro: String,
    pub cidade: String,
    pub uf: String,
}

pub async fn buscar(banco: &Banco, cep: &str) -> Resultado<Cep> {
    let cep = texto::cep(cep)?;
    sqlx::query_as("SELECT cep, logradouro, bairro, cidade, uf FROM ceps WHERE cep = ?")
        .bind(cep)
        .fetch_optional(banco.pool())
        .await?
        .ok_or(Erro::CepNaoEncontrado)
}
