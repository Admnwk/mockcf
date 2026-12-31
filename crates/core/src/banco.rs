// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::fs::{File, TryLockError};
use std::io;
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use sqlx::migrate::Migrator;
use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePool, SqlitePoolOptions};
use sqlx::{ConnectOptions as _, Connection as _, Sqlite, SqliteConnection, Transaction};
use tokio::sync::Mutex;

use crate::copia::{self, Copias};
use crate::{Erro, Resultado, parametro, semente};

/// Quanto uma copia do programa espera a outra terminar de abrir o mesmo banco.
pub(crate) const ESPERA_ABRIR: Duration = Duration::from_secs(10);
/// Quanto um pedido espera por uma conexao livre.
const ESPERA_VEZ: Duration = Duration::from_secs(10);
/// De quanto em quanto tempo se olha se o dia mudou, para a copia do dia.
const ENTRE_COPIAS: Duration = Duration::from_secs(60 * 60);
const LEITORES: u32 = 4;

static MIGRACOES: Migrator = sqlx::migrate!("./migracoes");

/// O banco aberto e pronto: estrutura na versao do programa, parametros criados e dados de exemplo na primeira vez.
///
/// Uma conexao grava e as outras so' leem. O SQLite deixa gravar um por vez; com todas juntas, quem espera para gravar
/// ocuparia as conexoes, e a leitura pararia sem precisar.
#[derive(Debug, Clone)]
pub struct Banco {
    escrita: SqlitePool,
    leitura: SqlitePool,
    copias: Copias,
    copiando: Arc<Mutex<()>>,
}

impl Banco {
    /// Pede um runtime do tokio: a copia do dia se faz por tras, enquanto o banco esta' aberto.
    pub async fn abrir(arquivo: &Path) -> Resultado<Self> {
        Self::abrir_com(arquivo, false).await
    }

    /// Como [`Banco::abrir`], mas le antes o arquivo inteiro atras de estrago: abrir so' toca numa parte dele, e o resto
    /// apareceria no meio do uso. O estragado se recusa antes de mudar de estrutura e de ganhar a copia do dia, que tomaria a
    /// vez de uma boa.
    pub async fn abrir_conferido(arquivo: &Path) -> Resultado<Self> {
        Self::abrir_com(arquivo, true).await
    }

    async fn abrir_com(arquivo: &Path, conferir: bool) -> Resultado<Self> {
        let _vez = vez(&arquivo.with_extension("trava"), ESPERA_ABRIR).await?;
        let opcoes = SqliteConnectOptions::new()
            .filename(arquivo)
            .foreign_keys(true)
            .busy_timeout(Duration::from_secs(5));
        let copias = Copias::de(arquivo, opcoes.clone());
        copia::terminar_volta(arquivo)?;
        if vazio(arquivo)? && copias.alguma()? {
            return Err(Erro::Sumiu);
        }
        let escrita = SqlitePoolOptions::new()
            .max_connections(1)
            .acquire_timeout(ESPERA_VEZ)
            .connect_with(
                opcoes
                    .clone()
                    .create_if_missing(true)
                    .journal_mode(SqliteJournalMode::Wal),
            )
            .await?;
        if conferir {
            let achado = inteiro(&mut *escrita.acquire().await?).await;
            if achado.is_err() {
                // quem vai trocar o arquivo precisa dele solto
                escrita.close().await;
            }
            achado?;
        }
        let antes = versao_gravada(&mut *escrita.acquire().await?).await?;
        let copia = match falta_migrar(antes) {
            Some(versao) => Some(copias.antes_da_versao(versao).await?),
            None => None,
        };
        if let Err(e) = MIGRACOES.run(&escrita).await {
            // a estrutura ficou como estava: a copia e' igual ao banco, e cada nova tentativa deixaria mais uma
            if let Some(copia) = copia
                && versao_gravada(&mut *escrita.acquire().await?).await? == antes
            {
                copia::apagar(&copia).map_err(sqlx::Error::from)?;
            }
            return Err(e.into());
        }
        let leitura = SqlitePoolOptions::new()
            .max_connections(LEITORES)
            .acquire_timeout(ESPERA_VEZ)
            .connect_with(opcoes.pragma("query_only", "on"))
            .await?;
        let banco = Self {
            escrita,
            leitura,
            copias,
            copiando: Arc::default(),
        };
        let mut tx = banco.gravar().await?;
        parametro::garantir(&mut tx).await?;
        semente::semear(&mut tx).await?;
        tx.commit().await?;
        // o banco que nasceu agora so' tem o exemplo: nao ha' o que copiar
        let espera = antes.map_or(ENTRE_COPIAS, |_| Duration::ZERO);
        tokio::spawn(copiar_todo_dia(banco.clone(), espera));
        Ok(banco)
    }

    /// Fecha as conexoes. Uma copia em andamento termina antes, e quem grava sai por ultimo: e' ao fechar a ultima conexao que o
    /// SQLite junta o `-wal` ao arquivo principal.
    pub async fn fechar(&self) {
        self.leitura.close().await;
        drop(self.copiando.lock().await);
        self.escrita.close().await;
    }

    /// Para ler. A conexao recusa gravacao.
    pub(crate) fn pool(&self) -> &SqlitePool {
        &self.leitura
    }

    pub(crate) fn copias(&self) -> &Copias {
        &self.copias
    }

    /// Transacao que ja' nasce com a vez de gravar: o que ela confere continua valendo ate' o `commit`.
    pub(crate) async fn gravar(&self) -> Resultado<Transaction<'static, Sqlite>> {
        Ok(self.escrita.begin_with("BEGIN IMMEDIATE").await?)
    }
}

/// Faz a copia do dia ao abrir e quando o dia vira, ate' o banco se fechar. A falha vai para o registro e a data da ultima
/// copia aparece no resumo: o programa segue sem ela.
async fn copiar_todo_dia(banco: Banco, mut espera: Duration) {
    loop {
        tokio::select! {
            () = banco.leitura.close_event() => return,
            () = tokio::time::sleep(espera) => {}
        }
        let _vez = banco.copiando.lock().await;
        if banco.leitura.is_closed() {
            return;
        }
        if let Err(e) = copia::do_dia(&banco).await {
            let causa = std::error::Error::source(&e).map(ToString::to_string);
            tracing::error!(codigo = e.codigo(), causa, "a copia do dia nao saiu");
        }
        espera = ENTRE_COPIAS;
    }
}

async fn inteiro(con: &mut SqliteConnection) -> Resultado<()> {
    let achado: String = sqlx::query_scalar("PRAGMA quick_check(1)")
        .fetch_one(con)
        .await?;
    if achado == "ok" {
        Ok(())
    } else {
        Err(Erro::Estragado(sqlx::Error::Protocol(achado)))
    }
}

/// O arquivo e' um banco nosso, inteiro, e de uma versao que este programa abre? So' le: nao cria nem muda nada.
/// `parado`: ninguem mais mexe nele, e o SQLite nao precisa deixar arquivos ao lado.
pub(crate) async fn serve(arquivo: &Path, parado: bool) -> Resultado<()> {
    let mut con = SqliteConnectOptions::new()
        .filename(arquivo)
        .read_only(true)
        .immutable(parado)
        .busy_timeout(Duration::from_secs(5))
        .connect()
        .await?;
    let conferido = async {
        inteiro(&mut con).await?;
        let ultima = MIGRACOES.iter().map(|m| m.version).max();
        match versao_gravada(&mut con).await? {
            None => Err(Erro::Estragado(sqlx::Error::Protocol(
                "o banco nao tem a nossa estrutura".to_owned(),
            ))),
            Some(v) if Some(v) > ultima => Err(Erro::MaisNovo),
            Some(_) => Ok(()),
        }
    }
    .await;
    con.close().await?;
    conferido
}

/// O arquivo nao existe, ou nao tem nada dentro.
pub(crate) fn vazio(arquivo: &Path) -> Resultado<bool> {
    match std::fs::metadata(arquivo) {
        Ok(m) => Ok(m.len() == 0),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(true),
        Err(e) => Err(sqlx::Error::from(e).into()),
    }
}

/// A ultima migracao que o banco ja' tem. `None`: nasceu agora.
async fn versao_gravada(con: &mut SqliteConnection) -> Resultado<Option<i64>> {
    let anotadas: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM sqlite_master WHERE name = '_sqlx_migrations')",
    )
    .fetch_one(&mut *con)
    .await?;
    if !anotadas {
        return Ok(None);
    }
    Ok(
        sqlx::query_scalar("SELECT MAX(version) FROM _sqlx_migrations")
            .fetch_one(con)
            .await?,
    )
}

/// A versao para onde o banco vai, se ele ja' tem dados e a estrutura vai mudar.
fn falta_migrar(gravada: Option<i64>) -> Option<i64> {
    let ultima = MIGRACOES.iter().map(|m| m.version).max()?;
    gravada.filter(|v| *v < ultima).map(|_| ultima)
}

/// Um programa por vez. Ao abrir, porque a troca para o WAL e a criacao das tabelas nao esperam a vez no SQLite, e a segunda
/// copia cairia; ao copiar o banco, para dois nao escreverem o mesmo arquivo. A vez acaba quando o arquivo devolvido se fecha.
pub(crate) async fn vez(trava: &Path, espera: Duration) -> Resultado<File> {
    let trava = File::create(trava).map_err(sqlx::Error::from)?;
    let inicio = Instant::now();
    loop {
        match trava.try_lock() {
            Ok(()) => return Ok(trava),
            Err(TryLockError::Error(e)) => return Err(sqlx::Error::from(e).into()),
            Err(TryLockError::WouldBlock) if inicio.elapsed() > espera => {
                let e = io::Error::new(
                    io::ErrorKind::TimedOut,
                    "outra copia do programa esta' com a vez",
                );
                return Err(Erro::Ocupado(e.into()));
            }
            Err(TryLockError::WouldBlock) => tokio::time::sleep(Duration::from_millis(20)).await,
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::contato::{self, Entrada, Filtro};

    fn cheio(nome: &str) -> Entrada {
        Entrada {
            nome: nome.to_owned(),
            telefone: String::new(),
            cep: String::new(),
            logradouro: "x".repeat(120),
            bairro: "y".repeat(120),
            cidade: "z".repeat(120),
            uf: String::new(),
            categoria_id: None,
            ativo: true,
            chave: None,
            rev: None,
        }
    }

    async fn paginas(banco: &Banco, maximo: i64) {
        sqlx::query(sqlx::AssertSqlSafe(format!(
            "PRAGMA max_page_count = {maximo}"
        )))
        .execute(&banco.escrita)
        .await
        .unwrap();
    }

    /// Disco cheio: diz o que e', nada fica pela metade, e com espaco volta a gravar.
    #[tokio::test]
    async fn disco_cheio_se_diz_e_passa() {
        let pasta = tempfile::tempdir().unwrap();
        let banco = Banco::abrir(&pasta.path().join("t.db")).await.unwrap();
        paginas(&banco, 1).await;
        let mut boas = 0;
        let erro = loop {
            match contato::criar(&banco, &cheio("Zz Cheio")).await {
                Ok(_) => boas += 1,
                Err(e) => break e,
            }
            assert!(boas < 1000);
        };
        assert_eq!(erro.codigo(), "disco_cheio");
        let f = Filtro {
            q: "zz cheio".to_owned(),
            ..Filtro::default()
        };
        assert_eq!(
            contato::listar(&banco, &f, 10, 1).await.unwrap().total,
            boas
        );
        paginas(&banco, 100_000).await;
        contato::criar(&banco, &cheio("Zz Cheio")).await.unwrap();
        banco.fechar().await;
    }

    #[tokio::test]
    async fn quem_le_nao_grava() {
        let pasta = tempfile::tempdir().unwrap();
        let banco = Banco::abrir(&pasta.path().join("t.db")).await.unwrap();
        let e: Erro = sqlx::query("DELETE FROM contatos")
            .execute(banco.pool())
            .await
            .unwrap_err()
            .into();
        assert_eq!(e.codigo(), "somente_leitura");
        banco.fechar().await;
    }
}
