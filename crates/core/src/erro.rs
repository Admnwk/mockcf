// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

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
    #[error("Já existe uma categoria com esse nome.")]
    CategoriaRepetida,
    #[error("{quantos} contato(s) usam esta categoria. Troque a categoria deles antes de excluir.")]
    CategoriaEmUso { quantos: i64 },
    #[error("Não foi possível gravar ou ler os dados.")]
    Banco(#[from] sqlx::Error),
    #[error("Não foi possível preparar o banco de dados.")]
    Migracao(#[from] sqlx::migrate::MigrateError),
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
            Self::CategoriaRepetida => "categoria_repetida",
            Self::CategoriaEmUso { .. } => "categoria_em_uso",
            Self::Banco(_) | Self::Migracao(_) => "erro_interno",
        }
    }

    pub fn campo(&self) -> Option<&'static str> {
        match self {
            Self::Invalido { campo, .. } => Some(campo),
            Self::CategoriaRepetida => Some("nome"),
            _ => None,
        }
    }
}
