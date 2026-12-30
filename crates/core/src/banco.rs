// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::fs::{File, TryLockError};
use std::io;
use std::path::Path;
use std::time::{Duration, Instant};

use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePool, SqlitePoolOptions};
use sqlx::{Sqlite, Transaction};

use crate::{Resultado, parametro, semente};

/// Quanto uma copia do programa espera a outra terminar de abrir o mesmo banco.
const ESPERA_ABRIR: Duration = Duration::from_secs(10);

/// O banco aberto e pronto: estrutura na versao do programa, parametros criados e dados de exemplo na primeira vez.
#[derive(Debug, Clone)]
pub struct Banco {
    pool: SqlitePool,
}

impl Banco {
    pub async fn abrir(arquivo: &Path) -> Resultado<Self> {
        let _vez = vez_de_abrir(arquivo).await?;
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

/// Uma copia do programa por vez abre o banco: a troca para o WAL e a criacao das tabelas nao esperam a vez no SQLite, e a
/// segunda copia cairia. A vez acaba quando o arquivo devolvido se fecha.
async fn vez_de_abrir(arquivo: &Path) -> Result<File, sqlx::Error> {
    let trava = File::create(arquivo.with_extension("trava"))?;
    let inicio = Instant::now();
    loop {
        match trava.try_lock() {
            Ok(()) => return Ok(trava),
            Err(TryLockError::Error(e)) => return Err(e.into()),
            Err(TryLockError::WouldBlock) if inicio.elapsed() > ESPERA_ABRIR => {
                return Err(io::Error::new(
                    io::ErrorKind::TimedOut,
                    "outra copia nao termina de abrir o banco",
                )
                .into());
            }
            Err(TryLockError::WouldBlock) => tokio::time::sleep(Duration::from_millis(20)).await,
        }
    }
}
