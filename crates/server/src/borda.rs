// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! O que vale para todo pedido: numero do pedido, conferencia de quem chama, cabecalhos de protecao e corpo de erro.

use std::any::Any;

use axum::extract::{DefaultBodyLimit, Request, State};
use axum::http::uri::Authority;
use axum::http::{HeaderMap, HeaderName, HeaderValue, Method, StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::{Json, Router};
use tower_http::catch_panic::CatchPanicLayer;

use crate::Estado;
use crate::erro::{Detalhe, Envelope, Falha};

const PEDIDO_ID: HeaderName = HeaderName::from_static("x-request-id");
/// O maior corpo aceito. A maior ficha cabe em menos de 4 KB.
const CORPO_MAXIMO: usize = 64 * 1024;

const PROTECOES: [(HeaderName, &str); 6] = [
    (
        header::CONTENT_SECURITY_POLICY,
        "default-src 'none'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; \
         font-src 'self'; connect-src 'self'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'",
    ),
    (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
    (header::X_FRAME_OPTIONS, "DENY"),
    (header::REFERRER_POLICY, "no-referrer"),
    (
        HeaderName::from_static("cross-origin-opener-policy"),
        "same-origin",
    ),
    (
        HeaderName::from_static("cross-origin-resource-policy"),
        "same-origin",
    ),
];

pub(crate) fn aplicar(rotas: Router, estado: &Estado) -> Router {
    rotas
        .layer(DefaultBodyLimit::max(CORPO_MAXIMO))
        .layer(CatchPanicLayer::custom(panico))
        .layer(middleware::from_fn_with_state(estado.cifrado, envolver))
}

fn panico(causa: Box<dyn Any + Send + 'static>) -> Response {
    let detalhe = causa
        .downcast_ref::<String>()
        .map(String::as_str)
        .or_else(|| causa.downcast_ref::<&str>().copied())
        .unwrap_or("panico sem mensagem");
    Falha::interna(detalhe).into_response()
}

async fn envolver(State(cifrado): State<bool>, pedido: Request, proximo: Next) -> Response {
    let id = numero();
    let metodo = pedido.method().clone();
    let caminho = pedido.uri().path().to_owned();
    let na_api = caminho.starts_with("/api/");
    let resposta = match conferir_origem(&metodo, destino(&pedido), pedido.headers(), cifrado) {
        Ok(()) => proximo.run(pedido).await,
        Err(f) => f.into_response(),
    };
    let mut resposta = com_corpo_de_erro(resposta, &id, &metodo, &caminho);
    let cabecalhos = resposta.headers_mut();
    for (nome, valor) in PROTECOES {
        cabecalhos.insert(nome, HeaderValue::from_static(valor));
    }
    if na_api {
        cabecalhos.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    }
    if let Ok(v) = HeaderValue::from_str(&id) {
        cabecalhos.insert(PEDIDO_ID, v);
    }
    resposta
}

/// Troca o recado da rota pelo envelope, e registra. Sem dado do cadastro no registro: so' o codigo e o caminho.
fn com_corpo_de_erro(mut resposta: Response, id: &str, metodo: &Method, caminho: &str) -> Response {
    let Some(f) = resposta.extensions_mut().remove::<Falha>() else {
        return resposta;
    };
    let interno = f.interno.as_deref().unwrap_or_default();
    if f.status.is_server_error() {
        tracing::error!(id, %metodo, caminho, codigo = f.codigo, interno, "pedido falhou");
    } else {
        tracing::debug!(id, %metodo, caminho, codigo = f.codigo, interno, "pedido recusado");
    }
    let corpo = Envelope {
        erro: Detalhe {
            codigo: f.codigo,
            mensagem: f.mensagem,
            campo: f.campo,
            id: id.to_owned(),
        },
    };
    (f.status, Json(corpo)).into_response()
}

/// Sem login, a protecao contra outro site e' esta: o endereco pedido tem de ser o deste computador (barra um nome de
/// fora apontado para 127.0.0.1), e quem grava tem de ser a propria tela ou um programa sem navegador.
fn conferir_origem(
    metodo: &Method,
    destino: Option<&str>,
    c: &HeaderMap,
    cifrado: bool,
) -> Result<(), Falha> {
    let recusar = |codigo, mensagem| Err(Falha::nova(StatusCode::FORBIDDEN, codigo, mensagem));
    let Some(destino) = destino.filter(|d| e_local(d)) else {
        return recusar("host_recusado", "Endereço não aceito.");
    };
    if matches!(*metodo, Method::GET | Method::HEAD) {
        return Ok(());
    }
    let esquema = if cifrado { "https" } else { "http" };
    let origem_ok = match c.get(header::ORIGIN) {
        None => true,
        Some(o) => o.as_bytes() == format!("{esquema}://{destino}").as_bytes(),
    };
    let site_ok = match c.get("sec-fetch-site") {
        None => true,
        Some(s) => s == "same-origin",
    };
    if origem_ok && site_ok {
        Ok(())
    } else {
        recusar("origem_recusada", "Este pedido não veio da própria tela.")
    }
}

/// O endereco que o cliente pediu. No HTTP/2 ele vem no proprio pedido (`:authority`), sem o cabecalho `Host`.
fn destino(pedido: &Request) -> Option<&str> {
    pedido.uri().authority().map(Authority::as_str).or_else(|| {
        pedido
            .headers()
            .get(header::HOST)
            .and_then(|v| v.to_str().ok())
    })
}

fn e_local(destino: &str) -> bool {
    destino
        .parse::<Authority>()
        .is_ok_and(|a| matches!(a.host(), "127.0.0.1" | "localhost"))
}

fn numero() -> String {
    let mut b = [0_u8; 8];
    if aws_lc_rs::rand::fill(&mut b).is_err() {
        return "sem-numero".to_owned();
    }
    b.iter().map(|x| format!("{x:02x}")).collect()
}

#[cfg(test)]
mod testes {
    use super::*;

    fn pedido(metodo: &Method, url: &str, pares: &[(&str, &str)]) -> Request {
        let mut p = Request::builder().method(metodo).uri(url);
        for (nome, valor) in pares {
            p = p.header(*nome, *valor);
        }
        p.body(axum::body::Body::empty()).unwrap()
    }

    fn passa(metodo: &Method, pares: &[(&str, &str)], cifrado: bool) -> bool {
        let p = pedido(metodo, "/api/v1/contatos", pares);
        conferir_origem(metodo, destino(&p), p.headers(), cifrado).is_ok()
    }

    #[test]
    fn no_http2_o_endereco_vem_no_pedido_e_nao_no_host() {
        let vai = |url: &str, pares: &[(&str, &str)]| {
            let p = pedido(&Method::POST, url, pares);
            conferir_origem(&Method::POST, destino(&p), p.headers(), true).is_ok()
        };
        let tela = ("origin", "https://127.0.0.1:8641");
        assert!(vai("https://127.0.0.1:8641/api/v1/contatos", &[tela]));
        assert!(!vai("https://site.example/api/v1/contatos", &[tela]));
        // o do pedido manda: um `Host` posto por cima nao engana
        let host = ("host", "127.0.0.1:8641");
        assert!(!vai("https://site.example/api/v1/contatos", &[host, tela]));
    }

    #[test]
    fn so_o_proprio_computador_e_a_propria_tela() {
        let casa = ("host", "127.0.0.1:8641");
        assert!(passa(&Method::GET, &[casa], false));
        assert!(passa(&Method::POST, &[casa], false));
        assert!(passa(
            &Method::POST,
            &[casa, ("origin", "http://127.0.0.1:8641")],
            false
        ));
        assert!(passa(
            &Method::POST,
            &[casa, ("origin", "https://127.0.0.1:8641")],
            true
        ));
        assert!(!passa(&Method::GET, &[], false));
        assert!(!passa(&Method::GET, &[("host", "site.example")], false));
        assert!(!passa(
            &Method::GET,
            &[("host", "127.0.0.1.site.example")],
            false
        ));
        assert!(!passa(
            &Method::POST,
            &[casa, ("origin", "http://site.example")],
            false
        ));
        assert!(!passa(&Method::POST, &[casa, ("origin", "null")], false));
        // outra porta deste computador e' outro programa
        assert!(!passa(
            &Method::POST,
            &[casa, ("origin", "http://127.0.0.1:9999")],
            false
        ));
        assert!(!passa(
            &Method::DELETE,
            &[casa, ("sec-fetch-site", "cross-site")],
            false
        ));
        assert!(!passa(
            &Method::DELETE,
            &[casa, ("sec-fetch-site", "same-site")],
            false
        ));
    }
}
