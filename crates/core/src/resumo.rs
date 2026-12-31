// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

use serde::Serialize;
use sqlx::FromRow;

use crate::{Banco, Resultado, copia};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, FromRow)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct Resumo {
    pub contatos: i64,
    pub ativos: i64,
    pub categorias: i64,
    /// O dia da copia mais nova do banco, como `2026-12-31`. Vazio: ainda nao ha' nenhuma.
    #[sqlx(skip)]
    pub ultima_copia: Option<String>,
}

pub async fn ler(banco: &Banco) -> Resultado<Resumo> {
    let mut con = banco.pool().acquire().await?;
    let mut resumo: Resumo = sqlx::query_as(
        "SELECT (SELECT COUNT(*) FROM contatos) AS contatos,
                (SELECT COUNT(*) FROM contatos WHERE ativo = 1) AS ativos,
                (SELECT COUNT(*) FROM categorias) AS categorias",
    )
    .fetch_one(&mut *con)
    .await?;
    let hoje = copia::hoje(&mut con).await?;
    resumo.ultima_copia = banco.copias().ultima(&hoje)?;
    Ok(resumo)
}
