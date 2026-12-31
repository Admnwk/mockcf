// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::io;

use sqlx::migrate::MigrateError;
use thiserror::Error;

pub type Resultado<T> = Result<T, Erro>;

/// O que pode dar errado. Cada caso tem um codigo estavel (o contrato confere o codigo, nao o texto) e uma mensagem que
/// pode ir para a tela. O detalhe do banco fica em `source` e so' vai para o registro.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum Erro {
    #[error("{mensagem}")]
    Invalido {
        campo: &'static str,
        codigo: &'static str,
        mensagem: String,
    },
    #[error("Registro não encontrado. Ele pode ter sido excluído.")]
    NaoEncontrado,
    #[error("CEP não encontrado na tabela de exemplo.")]
    CepNaoEncontrado,
    #[error("Outra pessoa alterou este registro. Abra de novo para ver a versão atual.")]
    RevAntiga,
    #[error(
        "Este cadastro já foi criado, mas com dados diferentes dos que estão na tela. Procure na lista antes de salvar de novo."
    )]
    ChaveUsada,
    #[error(
        "Este cadastro já foi criado e depois excluído. Para criar de novo assim mesmo, salve como outro cadastro."
    )]
    ChaveExcluida,
    #[error("Já existe uma categoria com esse nome.")]
    CategoriaRepetida,
    #[error("{}", em_uso(.quantos))]
    CategoriaEmUso { quantos: i64 },
    /// Outra gravacao segura o banco. Passa sozinho.
    #[error("O banco está ocupado. Espere um pouco e tente de novo.")]
    Ocupado(#[source] sqlx::Error),
    #[error("O disco está cheio, e nada foi gravado. Libere espaço e tente de novo.")]
    DiscoCheio(#[source] sqlx::Error),
    #[error(
        "Não dá para gravar: o banco está só para leitura. Confira a permissão do arquivo e da pasta."
    )]
    SomenteLeitura(#[source] sqlx::Error),
    #[error(
        "O arquivo do banco está estragado. Se houver uma cópia na pasta \"copias\", tire o banco e os arquivos \"-wal\" e \"-shm\" dele, e ponha a cópia no lugar."
    )]
    Estragado(#[source] sqlx::Error),
    /// Nascer de novo, so' com o exemplo, esconderia a perda, e as copias boas sairiam uma a uma para dar lugar as dele.
    #[error(
        "O arquivo do banco sumiu, mas há cópias dele na pasta \"copias\". Tire os arquivos \"-wal\" e \"-shm\" que sobraram e ponha a cópia mais nova no lugar do banco. Para começar do zero, tire também essa pasta."
    )]
    Sumiu,
    #[error("Este banco é de uma versão mais nova do programa. Atualize o programa para abrir.")]
    MaisNovo,
    #[error("Não foi possível gravar ou ler os dados.")]
    Banco(#[source] sqlx::Error),
    #[error("Não foi possível preparar o banco de dados.")]
    Migracao(#[source] MigrateError),
}

fn em_uso(quantos: &i64) -> String {
    if *quantos == 1 {
        "1 contato usa esta categoria. Troque a categoria dele antes de excluir.".to_owned()
    } else {
        format!(
            "{quantos} contatos usam esta categoria. Troque a categoria deles antes de excluir."
        )
    }
}

/// O codigo principal do SQLite: o que vem nos 8 bits de baixo, sem o detalhe.
fn codigo_do_sqlite(e: &sqlx::Error) -> Option<i32> {
    let codigo: i32 = e.as_database_error()?.code()?.parse().ok()?;
    Some(codigo & 0xff)
}

/// Separa o que a pessoa resolve (esperar, liberar espaco, dar permissao) do que so' o registro explica.
impl From<sqlx::Error> for Erro {
    fn from(e: sqlx::Error) -> Self {
        let kind = match &e {
            sqlx::Error::Io(io) => Some(io.kind()),
            _ => None,
        };
        match (e, kind) {
            (sqlx::Error::Migrate(m), _) => (*m).into(),
            (e @ sqlx::Error::PoolTimedOut, _) => Self::Ocupado(e),
            (e, Some(io::ErrorKind::StorageFull)) => Self::DiscoCheio(e),
            (e, Some(io::ErrorKind::PermissionDenied | io::ErrorKind::ReadOnlyFilesystem)) => {
                Self::SomenteLeitura(e)
            }
            (e, _) => match codigo_do_sqlite(&e) {
                // SQLITE_BUSY e SQLITE_LOCKED
                Some(5 | 6) => Self::Ocupado(e),
                // SQLITE_FULL
                Some(13) => Self::DiscoCheio(e),
                // SQLITE_READONLY
                Some(8) => Self::SomenteLeitura(e),
                // SQLITE_CORRUPT e SQLITE_NOTADB
                Some(11 | 26) => Self::Estragado(e),
                _ => Self::Banco(e),
            },
        }
    }
}

impl From<MigrateError> for Erro {
    fn from(e: MigrateError) -> Self {
        match e {
            MigrateError::VersionMissing(_) => Self::MaisNovo,
            MigrateError::Execute(e) | MigrateError::ExecuteMigration(e, _) => e.into(),
            outro => Self::Migracao(outro),
        }
    }
}

impl Erro {
    pub(crate) fn invalido(
        campo: &'static str,
        codigo: &'static str,
        mensagem: impl Into<String>,
    ) -> Self {
        Self::Invalido {
            campo,
            codigo,
            mensagem: mensagem.into(),
        }
    }

    pub fn codigo(&self) -> &'static str {
        match self {
            Self::Invalido { codigo, .. } => codigo,
            Self::NaoEncontrado => "nao_encontrado",
            Self::CepNaoEncontrado => "cep_nao_encontrado",
            Self::RevAntiga => "rev_antiga",
            Self::ChaveUsada => "chave_usada",
            Self::ChaveExcluida => "chave_excluida",
            Self::CategoriaRepetida => "categoria_repetida",
            Self::CategoriaEmUso { .. } => "categoria_em_uso",
            Self::Ocupado(_) => "ocupado",
            Self::DiscoCheio(_) => "disco_cheio",
            Self::SomenteLeitura(_) => "somente_leitura",
            Self::Estragado(_) => "banco_estragado",
            Self::Sumiu => "banco_sumiu",
            Self::MaisNovo => "banco_mais_novo",
            Self::Banco(_) | Self::Migracao(_) => "erro_interno",
        }
    }

    /// O banco falhou, e nao o que a pessoa pediu: a causa (`source`) interessa ao registro.
    pub fn do_banco(&self) -> bool {
        matches!(
            self,
            Self::Ocupado(_)
                | Self::DiscoCheio(_)
                | Self::SomenteLeitura(_)
                | Self::Estragado(_)
                | Self::Sumiu
                | Self::MaisNovo
                | Self::Banco(_)
                | Self::Migracao(_)
        )
    }

    pub fn campo(&self) -> Option<&'static str> {
        match self {
            Self::Invalido { campo, .. } => Some(campo),
            Self::CategoriaRepetida => Some("nome"),
            _ => None,
        }
    }
}
