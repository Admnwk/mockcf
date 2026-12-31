// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! A `chave` do pedido de criacao depois que o registro foi excluido. Sem ela guardada, a repeticao atrasada do pedido
//! traria o excluido de volta.

use sqlx::SqliteConnection;

use crate::{Erro, Resultado};

#[derive(Debug, Clone, Copy)]
pub(crate) enum Cadastro {
    Contatos,
    Categorias,
}

impl Cadastro {
    fn nome(self) -> &'static str {
        match self {
            Self::Contatos => "contatos",
            Self::Categorias => "categorias",
        }
    }
}

/// Recusa a chave de um registro que ja' foi excluido.
pub(crate) async fn conferir(
    con: &mut SqliteConnection,
    cadastro: Cadastro,
    chave: &str,
) -> Resultado<()> {
    let excluida: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM chaves_excluidas WHERE cadastro = ? AND chave = ?)",
    )
    .bind(cadastro.nome())
    .bind(chave)
    .fetch_one(con)
    .await?;
    if excluida {
        Err(Erro::ChaveExcluida)
    } else {
        Ok(())
    }
}

/// Guarda a chave do registro que vai ser excluido, na mesma transacao. O registro sem chave nao tem o que guardar.
pub(crate) async fn guardar(
    con: &mut SqliteConnection,
    cadastro: Cadastro,
    id: i64,
) -> Resultado<()> {
    let sql = match cadastro {
        Cadastro::Contatos => {
            "INSERT INTO chaves_excluidas (cadastro, chave)
             SELECT ?, chave FROM contatos WHERE id = ? AND chave IS NOT NULL"
        }
        Cadastro::Categorias => {
            "INSERT INTO chaves_excluidas (cadastro, chave)
             SELECT ?, chave FROM categorias WHERE id = ? AND chave IS NOT NULL"
        }
    };
    sqlx::query(sql)
        .bind(cadastro.nome())
        .bind(id)
        .execute(con)
        .await?;
    Ok(())
}
