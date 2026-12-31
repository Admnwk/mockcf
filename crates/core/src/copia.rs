// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! As copias do banco, na pasta `copias` ao lado dele: uma por dia de uso, e uma antes de cada mudanca de estrutura. Cada
//! copia e' um banco inteiro, num arquivo so': para voltar, feche o programa, tire o banco com o `-wal` e o `-shm` dele, e
//! ponha a copia no lugar.

use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

use sqlx::sqlite::SqliteConnectOptions;
use sqlx::{ConnectOptions, Connection, SqliteConnection};

use crate::banco::vez;
use crate::{Banco, Resultado, parametro};

/// Quanto se espera outro programa terminar a copia dele.
const ESPERA_COPIA: Duration = Duration::from_secs(60);

const ANTES_DA_VERSAO: &str = "antes-da-versao-";

#[derive(Debug, Clone)]
pub(crate) struct Copias {
    pasta: PathBuf,
    /// O nome do banco, sem a extensao: e' como o nome de toda copia comeca.
    nome: String,
    opcoes: SqliteConnectOptions,
}

impl Copias {
    pub(crate) fn de(arquivo: &Path, opcoes: SqliteConnectOptions) -> Self {
        Self {
            pasta: arquivo.with_file_name("copias"),
            nome: arquivo
                .file_stem()
                .map_or_else(|| "banco".into(), |n| n.to_string_lossy())
                .into_owned(),
            opcoes,
        }
    }

    /// Fica guardada: nao entra na conta das copias do dia, e nenhuma toma o lugar de outra. A segunda aparece quando se
    /// volta um banco velho e se abre de novo.
    pub(crate) async fn antes_da_versao(&self, versao: i64) -> Resultado<PathBuf> {
        let _vez = self.vez().await?;
        let base = format!("{}-{ANTES_DA_VERSAO}{versao}", self.nome);
        let mut nome = format!("{base}.db");
        let mut outra = 1;
        while self
            .pasta
            .join(&nome)
            .try_exists()
            .map_err(sqlx::Error::from)?
        {
            outra += 1;
            nome = format!("{base}-copia-{outra}.db");
        }
        self.copiar(&nome).await?;
        Ok(self.pasta.join(nome))
    }

    /// Ha' copia, de qualquer tipo, de um banco que ja' existiu aqui?
    pub(crate) fn alguma(&self) -> Resultado<bool> {
        let nossos = self.nossos(".db").map_err(sqlx::Error::from)?;
        Ok(nossos
            .iter()
            .any(|n| e_dia(n) || n.starts_with(ANTES_DA_VERSAO)))
    }

    async fn vez(&self) -> Resultado<File> {
        fs::create_dir_all(&self.pasta).map_err(sqlx::Error::from)?;
        vez(
            &self.pasta.join(format!("{}.trava", self.nome)),
            ESPERA_COPIA,
        )
        .await
    }

    /// So' vira copia o que terminou de ser escrito: quem cai no meio deixa um `.parte`, que a proxima refaz.
    async fn copiar(&self, nome: &str) -> Resultado<()> {
        self.limpar_partes().map_err(sqlx::Error::from)?;
        let destino = self.pasta.join(nome);
        let parte = destino.with_extension("parte");
        let caminho = parte.to_str().ok_or_else(|| {
            sqlx::Error::from(io::Error::new(
                io::ErrorKind::InvalidInput,
                "o caminho da copia tem caractere que o SQLite nao le",
            ))
        })?;
        let mut con = self.opcoes.connect().await?;
        let copiou = sqlx::query("VACUUM INTO ?")
            .bind(caminho)
            .execute(&mut con)
            .await;
        con.close().await?;
        copiou?;
        // o conteudo no disco antes do nome: sem isso uma queda de energia deixaria uma copia vazia com nome de boa
        File::options()
            .write(true)
            .open(&parte)
            .and_then(|f| f.sync_all())
            .and_then(|()| fs::rename(&parte, &destino))
            .map_err(sqlx::Error::from)?;
        Ok(())
    }

    /// O que sobrou de copia que nao terminou. So' se chama com a vez: nenhuma outra esta' sendo escrita.
    fn limpar_partes(&self) -> io::Result<()> {
        for n in self.nossos(".parte")? {
            if e_dia(&n) || n.starts_with(ANTES_DA_VERSAO) {
                apagar(&self.pasta.join(format!("{}-{n}.parte", self.nome)))?;
            }
        }
        Ok(())
    }

    /// O meio do nome dos arquivos `{nome}-{meio}{fim}`. Sem a pasta, nenhum.
    fn nossos(&self, fim: &str) -> io::Result<Vec<String>> {
        let pasta = match fs::read_dir(&self.pasta) {
            Ok(p) => p,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(e) => return Err(e),
        };
        let mut nomes = Vec::new();
        for item in pasta {
            let nome = item?.file_name();
            let meio = nome
                .to_str()
                .and_then(|n| n.strip_prefix(&self.nome)?.strip_prefix('-'))
                .and_then(|n| n.strip_suffix(fim));
            nomes.extend(meio.map(str::to_owned));
        }
        Ok(nomes)
    }

    /// Os dias que tem copia, do mais velho ao mais novo. So' o nome exato conta: o resto da pasta nao e' nosso.
    fn dias(&self) -> io::Result<Vec<String>> {
        let mut dias = self.nossos(".db")?;
        dias.retain(|d| e_dia(d));
        dias.sort();
        Ok(dias)
    }

    fn do_dia(&self, dia: &str) -> String {
        format!("{}-{dia}.db", self.nome)
    }

    /// Os dias ate' `hoje`. O relogio pode ter andado adiantado: a copia com data que ainda nao chegou nao e' a ultima, nao
    /// toma a vez de outra e nao se apaga.
    fn dias_ate(&self, hoje: &str) -> Resultado<Vec<String>> {
        let mut dias = self.dias().map_err(sqlx::Error::from)?;
        dias.retain(|d| d.as_str() <= hoje);
        Ok(dias)
    }

    /// O dia da copia mais nova, como `2026-12-31`.
    pub(crate) fn ultima(&self, hoje: &str) -> Resultado<Option<String>> {
        Ok(self.dias_ate(hoje)?.pop())
    }
}

/// `AAAA-MM-DD`: nesta forma, a ordem do texto e' a do tempo.
fn e_dia(s: &str) -> bool {
    s.len() == 10
        && s.char_indices().all(|(i, c)| {
            if i == 4 || i == 7 {
                c == '-'
            } else {
                c.is_ascii_digit()
            }
        })
}

/// A data deste computador, como `2026-12-31`.
pub(crate) async fn hoje(con: &mut SqliteConnection) -> Resultado<String> {
    Ok(
        sqlx::query_scalar("SELECT strftime('%Y-%m-%d', 'now', 'localtime')")
            .fetch_one(con)
            .await?,
    )
}

pub(crate) fn apagar(arquivo: &Path) -> io::Result<()> {
    match fs::remove_file(arquivo) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
        _ => Ok(()),
    }
}

/// A copia de hoje, se esta' ligada e ainda nao saiu; as mais velhas que passam da conta se apagam depois dela.
pub(crate) async fn do_dia(banco: &Banco) -> Resultado<()> {
    if !parametro::copia_diaria(banco).await? {
        return Ok(());
    }
    let quantas = parametro::copias_guardadas(banco).await?;
    let hoje = hoje(&mut *banco.pool().acquire().await?).await?;
    let copias = banco.copias();
    if copias.dias_ate(&hoje)?.contains(&hoje) {
        return Ok(());
    }
    let _vez = copias.vez().await?;
    let mut dias = copias.dias_ate(&hoje)?;
    // outro programa pode ter copiado enquanto este esperava a vez
    if !dias.contains(&hoje) {
        copias.copiar(&copias.do_dia(&hoje)).await?;
        dias.push(hoje);
    }
    // sem saber quantas guardar, nenhuma se apaga
    let Some(quantas) = quantas else {
        tracing::warn!("copias_guardadas tem um valor desconhecido: nenhuma copia se apaga");
        return Ok(());
    };
    for velho in &dias[..dias.len().saturating_sub(quantas)] {
        apagar(&copias.pasta.join(copias.do_dia(velho))).map_err(sqlx::Error::from)?;
    }
    Ok(())
}
