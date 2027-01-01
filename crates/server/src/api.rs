// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! As rotas de `/api/v1`. So' leem o pedido, chamam o nucleo e escrevem a resposta.

use axum::extract::{FromRequest, FromRequestParts, Request, State};
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::{Json, Router};
use mockcf_core::categoria::{self, Categoria};
use mockcf_core::cep::{self, Cep};
use mockcf_core::contato::{self, Contato};
use mockcf_core::dicionario::{self, Cadastro};
use mockcf_core::pagina::{Lista, TAMANHOS, Vizinhos};
use mockcf_core::parametro::{self, Mudanca, Parametro};
use mockcf_core::relatorio;
use mockcf_core::resumo::{self, Resumo};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use tokio::sync::Semaphore;
use tokio::time::timeout;
use utoipa::openapi::schema::{KnownFormat, Object, ObjectBuilder, SchemaFormat, Type};
use utoipa::openapi::{Content, OpenApi as Documento, Ref, RefOr, Response as Descrita};
use utoipa::{IntoParams, OpenApi, ToSchema};
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use crate::erro::{Envelope, Falha};
use crate::relatorio::desenhar;
use crate::tls::GRUPO;
use crate::{ESPERA_PEDIDO, Estado};

/// O corpo em JSON, que tem de chegar dentro do prazo.
struct Corpo<T>(T);

impl<T, S> FromRequest<S> for Corpo<T>
where
    T: DeserializeOwned,
    S: Send + Sync,
{
    type Rejection = Falha;

    async fn from_request(pedido: Request, estado: &S) -> Result<Self, Falha> {
        match timeout(ESPERA_PEDIDO, Json::from_request(pedido, estado)).await {
            Ok(Ok(Json(corpo))) => Ok(Self(corpo)),
            Ok(Err(recusa)) => Err(recusa.into()),
            Err(_) => Err(Falha::nova(
                StatusCode::REQUEST_TIMEOUT,
                "pedido_demorado",
                "O pedido demorou demais para chegar. Tente de novo.",
            )),
        }
    }
}

#[derive(FromRequestParts)]
#[from_request(via(axum::extract::Query), rejection(Falha))]
struct Consulta<T>(T);

#[derive(FromRequestParts)]
#[from_request(via(axum::extract::Path), rejection(Falha))]
struct Caminho<T>(T);

type Resposta<T> = Result<Json<T>, Falha>;

#[derive(OpenApi)]
#[openapi(
    info(
        title = "mockcf",
        description = "Contrato do CRUD de referencia. O arquivo `contrato/openapi.json` e' gerado daqui."
    ),
    components(schemas(Envelope))
)]
struct Descricao;

#[derive(Debug, Serialize, ToSchema)]
struct Saude {
    /// Nome da implementacao que respondeu.
    implementacao: &'static str,
    versao: &'static str,
    /// O grupo da troca de chaves da conexao cifrada; vazio quando a conexao e' HTTP.
    troca_de_chaves: Option<&'static str>,
}

#[derive(Debug, Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
struct ListaContatos {
    /// Procura em nome e cidade, sem ligar para acento; so' com numero e pontuacao, tambem em telefone e CEP.
    #[serde(default)]
    q: String,
    categoria_id: Option<i64>,
    #[serde(default)]
    so_ativos: bool,
    #[param(schema_with = tamanhos)]
    por_pagina: Option<i64>,
    /// Depois do fim vira a ultima.
    #[param(minimum = 1)]
    pagina: Option<i64>,
}

#[derive(Debug, Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
struct FiltroContatos {
    #[serde(default)]
    q: String,
    categoria_id: Option<i64>,
    #[serde(default)]
    so_ativos: bool,
}

#[derive(Debug, Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
struct ListaCategorias {
    #[serde(default)]
    q: String,
    #[serde(default)]
    so_ativos: bool,
    #[param(schema_with = tamanhos)]
    por_pagina: Option<i64>,
    /// Depois do fim vira a ultima.
    #[param(minimum = 1)]
    pagina: Option<i64>,
}

#[derive(Debug, Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
struct FiltroCategorias {
    #[serde(default)]
    q: String,
    #[serde(default)]
    so_ativos: bool,
}

#[derive(Debug, Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
struct Versao {
    /// A versao que a pessoa estava vendo.
    rev: i64,
}

/// Os tamanhos de pagina que a lista aceita.
fn tamanhos() -> Object {
    ObjectBuilder::new()
        .schema_type(Type::Integer)
        .format(Some(SchemaFormat::KnownFormat(KnownFormat::Int64)))
        .enum_values(Some(TAMANHOS))
        .description(Some("Sem ele, vale o parametro `por_pagina`."))
        .build()
}

fn criado<T: Serialize>((registro, novo): (T, bool)) -> Response {
    let status = if novo {
        StatusCode::CREATED
    } else {
        StatusCode::OK
    };
    (status, Json(registro)).into_response()
}

async fn tamanho(e: &Estado, pedido: Option<i64>) -> Result<i64, Falha> {
    match pedido {
        Some(n) => Ok(n),
        None => Ok(parametro::por_pagina(&e.banco).await?),
    }
}

/// Quem respondeu e como a conexao esta' cifrada
#[utoipa::path(get, path = "/saude", responses((status = 200, body = Saude)))]
async fn saude(State(e): State<Estado>) -> Json<Saude> {
    Json(Saude {
        implementacao: "rust-axum",
        versao: env!("CARGO_PKG_VERSION"),
        troca_de_chaves: e.cifrado.then_some(GRUPO),
    })
}

/// Os numeros da tela inicial
#[utoipa::path(get, path = "/resumo", responses((status = 200, body = Resumo)))]
async fn resumo_ler(State(e): State<Estado>) -> Resposta<Resumo> {
    Ok(Json(resumo::ler(&e.banco).await?))
}

/// A descricao dos cadastros, para a tela se montar
#[utoipa::path(get, path = "/dicionario", responses((status = 200, body = Vec<Cadastro>)))]
async fn dicionario_ler() -> Json<Vec<Cadastro>> {
    Json(dicionario::cadastros())
}

/// Lista de contatos
#[utoipa::path(get, path = "/contatos", params(ListaContatos),
    responses((status = 200, body = Lista<Contato>)))]
async fn contatos_listar(
    State(e): State<Estado>,
    Consulta(c): Consulta<ListaContatos>,
) -> Resposta<Lista<Contato>> {
    let f = contato::Filtro {
        q: c.q,
        categoria_id: c.categoria_id,
        so_ativos: c.so_ativos,
    };
    let por_pagina = tamanho(&e, c.por_pagina).await?;
    Ok(Json(
        contato::listar(&e.banco, &f, por_pagina, c.pagina.unwrap_or(1)).await?,
    ))
}

/// Cria um contato. Repetir a mesma `chave` devolve o que ja' foi criado, com 200
#[utoipa::path(post, path = "/contatos", request_body = contato::Entrada,
    responses((status = 201, body = Contato), (status = 200, body = Contato)))]
async fn contato_criar(
    State(e): State<Estado>,
    Corpo(c): Corpo<contato::Entrada>,
) -> Result<Response, Falha> {
    Ok(criado(contato::criar(&e.banco, &c).await?))
}

/// Um contato
#[utoipa::path(get, path = "/contatos/{id}", params(("id" = i64, Path)),
    responses((status = 200, body = Contato)))]
async fn contato_abrir(State(e): State<Estado>, Caminho(id): Caminho<i64>) -> Resposta<Contato> {
    Ok(Json(contato::abrir(&e.banco, id).await?))
}

/// Altera um contato. `rev` antiga e' recusada com 409
#[utoipa::path(put, path = "/contatos/{id}", params(("id" = i64, Path)), request_body = contato::Entrada,
    responses((status = 200, body = Contato)))]
async fn contato_alterar(
    State(e): State<Estado>,
    Caminho(id): Caminho<i64>,
    Corpo(c): Corpo<contato::Entrada>,
) -> Resposta<Contato> {
    Ok(Json(contato::alterar(&e.banco, id, &c).await?))
}

/// Exclui um contato
#[utoipa::path(delete, path = "/contatos/{id}", params(("id" = i64, Path), Versao),
    responses((status = 204)))]
async fn contato_excluir(
    State(e): State<Estado>,
    Caminho(id): Caminho<i64>,
    Consulta(v): Consulta<Versao>,
) -> Result<StatusCode, Falha> {
    contato::excluir(&e.banco, id, v.rev).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Primeiro, anterior, proximo e ultimo dentro do mesmo filtro da lista
#[utoipa::path(get, path = "/contatos/{id}/vizinhos", params(("id" = i64, Path), FiltroContatos),
    responses((status = 200, body = Vizinhos)))]
async fn contato_vizinhos(
    State(e): State<Estado>,
    Caminho(id): Caminho<i64>,
    Consulta(c): Consulta<FiltroContatos>,
) -> Resposta<Vizinhos> {
    let f = contato::Filtro {
        q: c.q,
        categoria_id: c.categoria_id,
        so_ativos: c.so_ativos,
    };
    Ok(Json(contato::vizinhos(&e.banco, id, &f).await?))
}

/// Lista de categorias
#[utoipa::path(get, path = "/categorias", params(ListaCategorias),
    responses((status = 200, body = Lista<Categoria>)))]
async fn categorias_listar(
    State(e): State<Estado>,
    Consulta(c): Consulta<ListaCategorias>,
) -> Resposta<Lista<Categoria>> {
    let f = categoria::Filtro {
        q: c.q,
        so_ativos: c.so_ativos,
    };
    let por_pagina = tamanho(&e, c.por_pagina).await?;
    Ok(Json(
        categoria::listar(&e.banco, &f, por_pagina, c.pagina.unwrap_or(1)).await?,
    ))
}

/// Cria uma categoria. Repetir a mesma `chave` devolve a que ja' foi criada, com 200
#[utoipa::path(post, path = "/categorias", request_body = categoria::Entrada,
    responses((status = 201, body = Categoria), (status = 200, body = Categoria)))]
async fn categoria_criar(
    State(e): State<Estado>,
    Corpo(c): Corpo<categoria::Entrada>,
) -> Result<Response, Falha> {
    Ok(criado(categoria::criar(&e.banco, &c).await?))
}

/// Uma categoria
#[utoipa::path(get, path = "/categorias/{id}", params(("id" = i64, Path)),
    responses((status = 200, body = Categoria)))]
async fn categoria_abrir(
    State(e): State<Estado>,
    Caminho(id): Caminho<i64>,
) -> Resposta<Categoria> {
    Ok(Json(categoria::abrir(&e.banco, id).await?))
}

/// Altera uma categoria. `rev` antiga e' recusada com 409
#[utoipa::path(put, path = "/categorias/{id}", params(("id" = i64, Path)), request_body = categoria::Entrada,
    responses((status = 200, body = Categoria)))]
async fn categoria_alterar(
    State(e): State<Estado>,
    Caminho(id): Caminho<i64>,
    Corpo(c): Corpo<categoria::Entrada>,
) -> Resposta<Categoria> {
    Ok(Json(categoria::alterar(&e.banco, id, &c).await?))
}

/// Exclui uma categoria. Em uso por algum contato, e' recusada com 409
#[utoipa::path(delete, path = "/categorias/{id}", params(("id" = i64, Path), Versao),
    responses((status = 204)))]
async fn categoria_excluir(
    State(e): State<Estado>,
    Caminho(id): Caminho<i64>,
    Consulta(v): Consulta<Versao>,
) -> Result<StatusCode, Falha> {
    categoria::excluir(&e.banco, id, v.rev).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Primeira, anterior, proxima e ultima dentro do mesmo filtro da lista
#[utoipa::path(get, path = "/categorias/{id}/vizinhos", params(("id" = i64, Path), FiltroCategorias),
    responses((status = 200, body = Vizinhos)))]
async fn categoria_vizinhos(
    State(e): State<Estado>,
    Caminho(id): Caminho<i64>,
    Consulta(c): Consulta<FiltroCategorias>,
) -> Resposta<Vizinhos> {
    let f = categoria::Filtro {
        q: c.q,
        so_ativos: c.so_ativos,
    };
    Ok(Json(categoria::vizinhos(&e.banco, id, &f).await?))
}

/// Endereco de um CEP, pela tabela local de exemplo
#[utoipa::path(get, path = "/ceps/{cep}", params(("cep" = String, Path)),
    responses((status = 200, body = Cep)))]
async fn cep_buscar(State(e): State<Estado>, Caminho(c): Caminho<String>) -> Resposta<Cep> {
    Ok(Json(cep::buscar(&e.banco, &c).await?))
}

/// Os parametros, com a explicacao de cada um
#[utoipa::path(get, path = "/parametros", responses((status = 200, body = Vec<Parametro>)))]
async fn parametros_ler(State(e): State<Estado>) -> Resposta<Vec<Parametro>> {
    Ok(Json(parametro::listar(&e.banco).await?))
}

/// Grava os parametros que mudaram: todos ou nenhum
#[utoipa::path(put, path = "/parametros", request_body = Vec<Mudanca>,
    responses((status = 200, body = Vec<Parametro>)))]
async fn parametros_gravar(
    State(e): State<Estado>,
    Corpo(m): Corpo<Vec<Mudanca>>,
) -> Resposta<Vec<Parametro>> {
    Ok(Json(parametro::gravar(&e.banco, &m).await?))
}

/// So' para a descricao: o corpo e' o arquivo.
#[derive(ToSchema)]
#[schema(value_type = String, format = Binary)]
struct Pdf(#[allow(dead_code)] Vec<u8>);

/// Quantos relatorios se fazem ao mesmo tempo: cada um segura na memoria todos os contatos do filtro.
static VEZ: Semaphore = Semaphore::const_new(2);

/// O relatorio de contatos em PDF, com o filtro da lista: agrupado por categoria, sem limite de linhas
#[utoipa::path(get, path = "/relatorios/contatos", params(FiltroContatos),
    responses((status = 200, body = inline(Pdf), content_type = "application/pdf")))]
async fn relatorio_contatos(
    State(e): State<Estado>,
    Consulta(c): Consulta<FiltroContatos>,
) -> Result<Response, Falha> {
    let f = contato::Filtro {
        q: c.q,
        categoria_id: c.categoria_id,
        so_ativos: c.so_ativos,
    };
    let vez = VEZ
        .acquire()
        .await
        .map_err(|e| Falha::interna(e.to_string()))?;
    let r = relatorio::contatos(&e.banco, &f).await?;
    // desenhar ocupa o processador: fora da linha de execucao que atende os outros. A vez vai junto, porque o desenho segue
    // mesmo se quem pediu desistir
    let pdf = tokio::task::spawn_blocking(move || {
        let _vez = vez;
        desenhar(&r)
    })
    .await
    .map_err(|e| Falha::interna(e.to_string()))?
    .map_err(Falha::interna)?;
    let cabecalhos = [
        (header::CONTENT_TYPE, "application/pdf"),
        (
            header::CONTENT_DISPOSITION,
            "attachment; filename=\"contatos.pdf\"",
        ),
    ];
    Ok((cabecalhos, pdf).into_response())
}

async fn rota_desconhecida() -> Falha {
    Falha::nova(
        StatusCode::NOT_FOUND,
        "rota_desconhecida",
        "Este endereço não existe na API.",
    )
}

pub(crate) async fn metodo_recusado() -> Falha {
    Falha::nova(
        StatusCode::METHOD_NOT_ALLOWED,
        "metodo_recusado",
        "Este endereço não aceita esse tipo de pedido.",
    )
}

fn montar() -> (Router<Estado>, Documento) {
    OpenApiRouter::with_openapi(Descricao::openapi())
        .nest(
            "/api/v1",
            OpenApiRouter::new()
                .routes(routes!(saude))
                .routes(routes!(resumo_ler))
                .routes(routes!(dicionario_ler))
                .routes(routes!(contatos_listar, contato_criar))
                .routes(routes!(contato_abrir, contato_alterar, contato_excluir))
                .routes(routes!(contato_vizinhos))
                .routes(routes!(categorias_listar, categoria_criar))
                .routes(routes!(
                    categoria_abrir,
                    categoria_alterar,
                    categoria_excluir
                ))
                .routes(routes!(categoria_vizinhos))
                .routes(routes!(cep_buscar))
                .routes(routes!(parametros_ler, parametros_gravar))
                .routes(routes!(relatorio_contatos)),
        )
        .split_for_parts()
}

/// Toda rota pode recusar (a borda responde 403 a quem vem de fora) e pode falhar, sempre com o mesmo corpo. Escrito aqui,
/// nenhuma rota fica sem.
fn com_as_falhas(mut doc: Documento) -> Documento {
    for rota in doc.paths.paths.values_mut() {
        let operacoes = [
            &mut rota.get,
            &mut rota.post,
            &mut rota.put,
            &mut rota.delete,
        ];
        for op in operacoes.into_iter().flatten() {
            for (faixa, descricao) in [
                ("4XX", "Recusado: o pedido nao serve, ou o registro mudou"),
                (
                    "5XX",
                    "Falhou: o motivo esta' no registro do servidor, pelo `id`",
                ),
            ] {
                let corpo = Content::new(Some(Ref::from_schema_name("Envelope")));
                let resposta = Descrita::builder()
                    .description(descricao)
                    .content("application/json", corpo)
                    .build();
                op.responses
                    .responses
                    .insert(faixa.to_owned(), RefOr::T(resposta));
            }
        }
    }
    doc
}

/// A descricao da API, a mesma de `contrato/openapi.json`.
pub fn documento() -> Documento {
    com_as_falhas(montar().1)
}

pub(crate) fn rotas(estado: Estado) -> Router {
    montar()
        .0
        .route("/api/{*resto}", axum::routing::any(rota_desconhecida))
        .method_not_allowed_fallback(metodo_recusado)
        .with_state(estado)
}

#[cfg(test)]
mod testes {
    use axum::body::Body;

    use super::*;

    /// O corpo comeca e nao termina: o relogio do teste pula sozinho ate' o prazo.
    #[tokio::test(start_paused = true)]
    async fn corpo_que_para_no_meio_e_recusado_no_prazo() {
        let (_quem_manda, corpo) = tokio::io::duplex(64);
        let corpo = Body::from_stream(tokio_util::io::ReaderStream::new(corpo));
        let pedido = Request::post("/")
            .header("content-type", "application/json")
            .body(corpo)
            .unwrap();
        let inicio = tokio::time::Instant::now();
        let falha = Corpo::<Vec<Mudanca>>::from_request(pedido, &())
            .await
            .err()
            .unwrap();
        assert_eq!(falha.codigo, "pedido_demorado");
        assert_eq!(inicio.elapsed(), ESPERA_PEDIDO);
    }
}
