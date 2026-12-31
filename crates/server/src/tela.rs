// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! A tela (o resultado do build de `web/`), embutida no executavel e servida em `/app`.

use axum::Router;
use axum::extract::Path;
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Redirect, Response};
use axum::routing::get;
use rust_embed::RustEmbed;

use crate::api::metodo_recusado;
use crate::erro::Falha;

#[derive(RustEmbed)]
#[folder = "../../web/dist"]
#[allow_missing = true]
struct Dist;

const SEM_TELA: &str = "A tela ainda nao foi montada. Rode `pnpm install` e `pnpm build` na pasta web e compile de novo.";

pub(crate) fn rotas() -> Router {
    Router::new()
        .route("/", get(|| async { Redirect::to("/app/") }))
        .route("/app", get(|| async { Redirect::to("/app/") }))
        .route("/app/", get(pagina))
        .route("/app/{*arquivo}", get(arquivo))
        .method_not_allowed_fallback(metodo_recusado)
        .fallback(|| async {
            Falha::nova(
                StatusCode::NOT_FOUND,
                "rota_desconhecida",
                "Este endereço não existe.",
            )
        })
}

async fn pagina() -> Response {
    match Dist::get("index.html") {
        Some(f) => (
            [
                (header::CONTENT_TYPE, "text/html; charset=utf-8"),
                (header::CACHE_CONTROL, "no-cache"),
            ],
            f.data,
        )
            .into_response(),
        None => (StatusCode::SERVICE_UNAVAILABLE, SEM_TELA).into_response(),
    }
}

/// Arquivo do build, ou a pagina quando o caminho e' uma rota da tela. O que esta' em `assets/` leva o resumo do conteudo
/// no nome: pode ficar guardado para sempre, e se faltar e' erro, nao pagina.
async fn arquivo(Path(caminho): Path<String>) -> Response {
    match Dist::get(&caminho) {
        Some(f) => {
            let guarda = if caminho.starts_with("assets/") {
                "public, max-age=31536000, immutable"
            } else {
                "no-cache"
            };
            (
                [
                    (header::CONTENT_TYPE, f.metadata.mimetype().to_owned()),
                    (header::CACHE_CONTROL, guarda.to_owned()),
                ],
                f.data,
            )
                .into_response()
        }
        None if caminho.starts_with("assets/") => StatusCode::NOT_FOUND.into_response(),
        None => pagina().await,
    }
}
