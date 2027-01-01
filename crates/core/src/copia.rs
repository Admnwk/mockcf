// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! As copias do banco, na pasta `copias` ao lado dele: uma por dia de uso, e uma antes de cada mudanca de estrutura. Cada
//! copia e' um banco inteiro, num arquivo so': para voltar, feche o programa, tire o banco com o `-wal` e o `-shm` dele, e
//! ponha a copia no lugar. Onde a pessoa nao alcanca a pasta, [`para_voltar`] e [`voltar`] fazem isso.

use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use sqlx::sqlite::SqliteConnectOptions;
use sqlx::{ConnectOptions, Connection, SqliteConnection};

use crate::banco::{ESPERA_ABRIR, serve, vazio, vez};
use crate::{Banco, Erro, Resultado, parametro};

/// Quanto se espera outro programa terminar a copia dele.
const ESPERA_COPIA: Duration = Duration::from_secs(60);

const ANTES_DA_VERSAO: &str = "antes-da-versao-";

/// A copia ja' conferida, pronta para tomar o lugar do banco. Com este nome, falta so' a troca.
const VOLTA: &str = "volta";
const PARTE_DA_VOLTA: &str = "volta-parte";

/// O que o SQLite deixa ao lado do banco com dado dentro.
const AO_LADO: [&str; 2] = ["-wal", "-journal"];

/// Uma copia que abre e esta' inteira.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Copia {
    /// O nome do arquivo, na pasta `copias`.
    pub nome: String,
    /// Quando ela saiu, na hora deste aparelho: `2026-12-31 14:05`.
    pub quando: String,
}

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
        Ok(!self.todas().map_err(sqlx::Error::from)?.is_empty())
    }

    /// O nome do arquivo de cada copia, de qualquer tipo.
    fn todas(&self) -> io::Result<Vec<String>> {
        let mut nomes = self.nossos(".db")?;
        nomes.retain(|n| e_dia(n) || n.starts_with(ANTES_DA_VERSAO));
        Ok(nomes
            .into_iter()
            .map(|n| format!("{}-{n}.db", self.nome))
            .collect())
    }

    /// As copias e quando sairam, da mais nova para a mais velha. O relogio pode ter andado adiantado: as que dizem ter saido
    /// depois de agora ficam para o fim.
    fn das_mais_novas(&self) -> io::Result<Vec<(String, SystemTime)>> {
        let agora = SystemTime::now();
        let mut todas = Vec::new();
        for nome in self.todas()? {
            let quando = fs::metadata(self.pasta.join(&nome))?.modified()?;
            todas.push((nome, quando));
        }
        todas.sort_by_key(|(_, q)| std::cmp::Reverse((*q <= agora, *q)));
        Ok(todas)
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

/// A copia mais nova que abre e esta' inteira. `None`: nao ha' copia, ou todas estao estragadas. Se alguma ainda pode estar boa,
/// por ser de uma versao mais nova do programa ou por nao se deixar ler agora, a falta de outra e' erro: quem le' `None` pode
/// decidir comecar do zero.
pub async fn para_voltar(arquivo: &Path) -> Resultado<Option<Copia>> {
    let copias = Copias::de(arquivo, SqliteConnectOptions::new());
    let mut em_duvida = None;
    for (nome, quando) in copias.das_mais_novas().map_err(sqlx::Error::from)? {
        match serve(&copias.pasta.join(&nome), true).await {
            Ok(()) => {
                let quando = por_extenso(quando).await?;
                return Ok(Some(Copia { nome, quando }));
            }
            Err(e) => {
                tracing::warn!(codigo = e.codigo(), "a copia {nome} nao serve");
                if !matches!(e, Erro::Estragado(_)) {
                    em_duvida.get_or_insert(e);
                }
            }
        }
    }
    em_duvida.map_or(Ok(None), Err)
}

/// Poe a copia `nome` no lugar do banco que nao abre, e guarda o que estava la' na pasta das copias, como
/// `{banco}-estragado-N.db`. Se o banco que esta' la' serve, nao mexe em nada. So' com o banco fechado.
///
/// Uma queda no meio nao deixa sem banco: ate' a copia estar inteira e conferida ao lado dele, nada sai do lugar; depois disso,
/// quem abrir termina a troca. `false`: nao foi preciso trocar por esta copia.
pub async fn voltar(arquivo: &Path, nome: &str) -> Resultado<bool> {
    let _vez = vez(&arquivo.with_extension("trava"), ESPERA_ABRIR).await?;
    let copias = Copias::de(arquivo, SqliteConnectOptions::new());
    // o nome vem da tela: so' vale o de uma copia que esta' na lista
    if !copias
        .todas()
        .map_err(sqlx::Error::from)?
        .iter()
        .any(|n| n == nome)
    {
        return Err(Erro::NaoEncontrado);
    }
    if terminar_volta(arquivo)? {
        return Ok(false);
    }
    if !vazio(arquivo)? {
        match serve(arquivo, false).await {
            Ok(()) => return Ok(false),
            Err(Erro::Estragado(_)) => {}
            // ocupado, ou de uma versao mais nova: pode estar bom
            Err(e) => return Err(e),
        }
    }
    let volta = arquivo.with_extension(VOLTA);
    let parte = arquivo.with_extension(PARTE_DA_VOLTA);
    let trouxe = trazer(&copias.pasta.join(nome), &parte).await;
    if let Err(e) = trouxe {
        // sem isto, um disco cheio continuaria cheio por causa do pedaco
        if let Err(sobrou) = apagar(&parte) {
            tracing::warn!("nao apaguei o pedaco da copia: {sobrou}");
        }
        return Err(e);
    }
    let trocou = fs::rename(&parte, &volta)
        .and_then(|()| guardar_estragado(arquivo, &copias))
        .and_then(|()| por_no_lugar(arquivo, &volta));
    if trocou.is_err() && arquivo.try_exists().map_err(sqlx::Error::from)? {
        largar_volta(arquivo).map_err(sqlx::Error::from)?;
    }
    trocou
        .map(|()| true)
        .map_err(|e| sqlx::Error::from(e).into())
}

/// Tira o que sobrou de uma volta que nao chegou a trocar o banco.
fn largar_volta(arquivo: &Path) -> io::Result<()> {
    apagar(&arquivo.with_extension(VOLTA))?;
    apagar(&arquivo.with_extension(PARTE_DA_VOLTA))
}

/// A copia inteira no disco, e conferida la': o que se leu dela pode ter vindo errado.
async fn trazer(copia: &Path, parte: &Path) -> Resultado<()> {
    fs::copy(copia, parte)
        .and_then(|_| File::options().write(true).open(parte)?.sync_all())
        .map_err(sqlx::Error::from)?;
    serve(parte, true).await
}

/// Uma volta que caiu depois de tirar o banco do lugar: poe a copia, que ja' estava conferida. Com um banco no lugar, a
/// troca nem comecou, e fica por decidir de novo: larga o que sobrou dela. `true`: terminou agora. So' se chama com a vez de abrir.
pub(crate) fn terminar_volta(arquivo: &Path) -> Resultado<bool> {
    let volta = arquivo.with_extension(VOLTA);
    let terminou = || -> io::Result<bool> {
        if arquivo.try_exists()? {
            largar_volta(arquivo)?;
            return Ok(false);
        }
        if !volta.try_exists()? {
            return Ok(false);
        }
        let copias = Copias::de(arquivo, SqliteConnectOptions::new());
        guardar_estragado(arquivo, &copias)?;
        por_no_lugar(arquivo, &volta)?;
        Ok(true)
    };
    terminou().map_err(|e| sqlx::Error::from(e).into())
}

/// Tira o banco do lugar, e depois o que o SQLite deixa ao lado dele: um `-wal` do estragado junto da copia seria lido como
/// parte dela. O banco sai primeiro: sem o `-wal`, ele poderia abrir com dado velho, como se estivesse bom.
fn guardar_estragado(arquivo: &Path, copias: &Copias) -> io::Result<()> {
    fs::create_dir_all(&copias.pasta)?;
    let mut n = 1;
    let destino = loop {
        let d = copias
            .pasta
            .join(format!("{}-estragado-{n}.db", copias.nome));
        // com o banco sumido, so' o `-wal` se guarda: o numero dele tambem esta' tomado
        let mut tomado = d.try_exists()?;
        for fim in AO_LADO {
            tomado |= com_fim(&d, fim).try_exists()?;
        }
        if !tomado {
            break d;
        }
        n += 1;
    };
    mover(arquivo, &destino)?;
    for fim in AO_LADO {
        mover(&com_fim(arquivo, fim), &com_fim(&destino, fim))?;
    }
    apagar(&com_fim(arquivo, "-shm"))?;
    // as saidas no disco antes da entrada da copia
    sincronizar_pasta(arquivo)
}

fn por_no_lugar(arquivo: &Path, volta: &Path) -> io::Result<()> {
    fs::rename(volta, arquivo)?;
    sincronizar_pasta(arquivo)
}

fn com_fim(arquivo: &Path, fim: &str) -> PathBuf {
    let mut nome = arquivo.as_os_str().to_owned();
    nome.push(fim);
    nome.into()
}

/// Quem nao existe ja' saiu do lugar.
fn mover(de: &Path, para: &Path) -> io::Result<()> {
    match fs::rename(de, para) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
        _ => Ok(()),
    }
}

/// Os nomes trocados na pasta deste arquivo chegam ao disco. O Windows nao abre pasta como arquivo, e grava os nomes em ordem.
fn sincronizar_pasta(arquivo: &Path) -> io::Result<()> {
    match arquivo.parent() {
        Some(pasta) if cfg!(unix) => File::open(pasta)?.sync_all(),
        _ => Ok(()),
    }
}

/// A hora deste aparelho, como `2026-12-31 14:05`.
async fn por_extenso(quando: SystemTime) -> Resultado<String> {
    let segundos = quando
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_secs()).unwrap_or(i64::MAX));
    let mut con = SqliteConnectOptions::new()
        .in_memory(true)
        .connect()
        .await?;
    let texto =
        sqlx::query_scalar("SELECT strftime('%Y-%m-%d %H:%M', ?, 'unixepoch', 'localtime')")
            .bind(segundos)
            .fetch_one(&mut con)
            .await?;
    con.close().await?;
    Ok(texto)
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
    let velhos = &dias[..dias.len().saturating_sub(quantas)];
    if velhos.is_empty() {
        return Ok(());
    }
    // o nome da copia nova no disco antes de apagar uma velha por causa dela
    if let Err(causa) = sincronizar_pasta(&copias.pasta.join("copia")) {
        tracing::warn!(%causa, "a copia do dia saiu, mas a pasta nao se confirmou no disco: nenhuma velha se apaga");
        return Ok(());
    }
    // a que nao se deixa apagar nao segura as outras: amanha se tenta de novo
    for velho in velhos {
        let arquivo = copias.do_dia(velho);
        if let Err(causa) = apagar(&copias.pasta.join(&arquivo)) {
            tracing::warn!(%causa, arquivo, "a copia do dia saiu, mas esta velha nao se apagou");
        }
    }
    Ok(())
}
