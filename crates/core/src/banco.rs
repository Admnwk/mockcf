// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::path::Path;
use std::time::Duration;

use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePool, SqlitePoolOptions};
use sqlx::{Sqlite, Transaction};

use crate::{Resultado, parametro, semente};

/// O banco aberto e pronto: estrutura na versao do programa, parametros criados e dados de exemplo na primeira vez.
#[derive(Debug, Clone)]
pub struct Banco {
    pool: SqlitePool,
}

impl Banco {
    pub async fn abrir(arquivo: &Path) -> Resultado<Self> {
        let opcoes = SqliteConnectOptions::new()
            .filename(arquivo)
            .create_if_missing(true)
            .foreign_keys(true)
            .journal_mode(SqliteJournalMode::Wal)
            .busy_timeout(Duration::from_secs(5));
        let pool = SqlitePoolOptions::new()
            .max_connections(5)
            .acquire_timeout(Duration::from_secs(10))
            .connect_with(opcoes)
            .await?;
        sqlx::migrate!("./migracoes").run(&pool).await?;
        let banco = Self { pool };
        let mut tx = banco.gravar().await?;
        parametro::garantir(&mut tx).await?;
        semente::semear(&mut tx).await?;
        tx.commit().await?;
        Ok(banco)
    }

    /// Fecha as conexoes; o SQLite junta o `-wal` ao arquivo principal.
    pub async fn fechar(&self) {
        self.pool.close().await;
    }

    pub(crate) fn pool(&self) -> &SqlitePool {
        &self.pool
    }

    /// Transacao que ja' nasce com a vez de gravar: o que ela confere continua valendo ate' o `commit`.
    pub(crate) async fn gravar(&self) -> Resultado<Transaction<'static, Sqlite>> {
        Ok(self.pool.begin_with("BEGIN IMMEDIATE").await?)
    }
}
