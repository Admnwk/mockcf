// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! O envelope unico de erro. A rota so' diz o que deu errado; quem escreve o corpo (com o numero do pedido) e o registro
//! e' a borda, num lugar so'.

use axum::extract::rejection::{JsonRejection, PathRejection, QueryRejection};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use mockcf_core::Erro;
use serde::Serialize;
use utoipa::ToSchema;
use utoipa::openapi::schema::{Object, ObjectBuilder, Type};

/// Todos os codigos que a API responde. Codigo novo entra aqui: fora da lista, o contrato reprova a resposta.
pub(crate) const CODIGOS: [&str; 33] = [
    "banco_estragado",
    "categoria_em_uso",
    "categoria_inativa",
    "categoria_inexistente",
    "categoria_repetida",
    "cep_invalido",
    "cep_nao_encontrado",
    "chave_excluida",
    "chave_invalida",
    "chave_usada",
    "disco_cheio",
    "erro_interno",
    "host_recusado",
    "metodo_recusado",
    "nao_encontrado",
    "nome_curto",
    "nome_longo",
    "ocupado",
    "origem_recusada",
    "pagina_invalida",
    "parametro_desconhecido",
    "pedido_demorado",
    "pedido_grande",
    "pedido_invalido",
    "por_pagina_invalido",
    "rev_antiga",
    "rev_obrigatoria",
    "rota_desconhecida",
    "somente_leitura",
    "telefone_invalido",
    "texto_longo",
    "uf_invalida",
    "valor_invalido",
];

fn codigo() -> Object {
    ObjectBuilder::new()
        .schema_type(Type::String)
        .enum_values(Some(CODIGOS))
        .build()
}

/// O corpo de toda resposta de erro.
#[derive(Debug, Serialize, ToSchema)]
pub(crate) struct Envelope {
    pub(crate) erro: Detalhe,
}

#[derive(Debug, Serialize, ToSchema)]
pub(crate) struct Detalhe {
    /// Codigo estavel, para programa conferir.
    #[schema(schema_with = codigo)]
    pub(crate) codigo: &'static str,
    /// Texto para a pessoa.
    pub(crate) mensagem: String,
    /// O campo do cadastro que causou o erro, quando ha' um.
    pub(crate) campo: Option<&'static str>,
    /// Numero do pedido, igual ao cabecalho `x-request-id`: acha o detalhe no registro do servidor.
    pub(crate) id: String,
}

/// Erro a caminho da borda. `interno` so' vai para o registro.
#[derive(Debug, Clone)]
pub(crate) struct Falha {
    pub(crate) status: StatusCode,
    pub(crate) codigo: &'static str,
    pub(crate) mensagem: String,
    pub(crate) campo: Option<&'static str>,
    pub(crate) interno: Option<String>,
}

impl Falha {
    pub(crate) fn nova(
        status: StatusCode,
        codigo: &'static str,
        mensagem: impl Into<String>,
    ) -> Self {
        Self {
            status,
            codigo,
            mensagem: mensagem.into(),
            campo: None,
            interno: None,
        }
    }

    pub(crate) fn interna(detalhe: impl Into<String>) -> Self {
        Self {
            interno: Some(detalhe.into()),
            ..Self::nova(
                StatusCode::INTERNAL_SERVER_ERROR,
                "erro_interno",
                "Algo deu errado aqui dentro. Tente de novo.",
            )
        }
    }
}

impl IntoResponse for Falha {
    fn into_response(self) -> Response {
        let mut r = self.status.into_response();
        r.extensions_mut().insert(self);
        r
    }
}

impl From<Erro> for Falha {
    fn from(e: Erro) -> Self {
        let status = match &e {
            Erro::Invalido { .. } => StatusCode::UNPROCESSABLE_ENTITY,
            Erro::NaoEncontrado | Erro::CepNaoEncontrado => StatusCode::NOT_FOUND,
            Erro::RevAntiga
            | Erro::ChaveUsada
            | Erro::ChaveExcluida
            | Erro::CategoriaRepetida
            | Erro::CategoriaEmUso { .. } => StatusCode::CONFLICT,
            Erro::Ocupado(_) => StatusCode::SERVICE_UNAVAILABLE,
            Erro::DiscoCheio(_) => StatusCode::INSUFFICIENT_STORAGE,
            _ => StatusCode::INTERNAL_SERVER_ERROR,
        };
        Self {
            campo: e.campo(),
            interno: std::error::Error::source(&e).map(ToString::to_string),
            ..Self::nova(status, e.codigo(), e.to_string())
        }
    }
}

fn pedido_invalido(status: StatusCode, detalhe: String) -> Falha {
    let (codigo, mensagem) = if status == StatusCode::PAYLOAD_TOO_LARGE {
        ("pedido_grande", "O pedido é grande demais.")
    } else {
        (
            "pedido_invalido",
            "O pedido veio com um campo faltando, sobrando ou no formato errado.",
        )
    };
    Falha {
        interno: Some(detalhe),
        ..Falha::nova(status, codigo, mensagem)
    }
}

impl From<JsonRejection> for Falha {
    fn from(r: JsonRejection) -> Self {
        pedido_invalido(r.status(), r.body_text())
    }
}

impl From<QueryRejection> for Falha {
    fn from(r: QueryRejection) -> Self {
        pedido_invalido(r.status(), r.body_text())
    }
}

impl From<PathRejection> for Falha {
    fn from(r: PathRejection) -> Self {
        pedido_invalido(r.status(), r.body_text())
    }
}
