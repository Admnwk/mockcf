// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Uma pessoa usando o servidor: uma conexao, um pedido de cada vez.

use std::time::{Duration, Instant};

use ureq::Agent;
use ureq::http::Request;

use crate::Falha;

const LIMITE: Duration = Duration::from_secs(30);

#[derive(Debug)]
pub struct Cliente {
    agente: Agent,
    base: String,
}

#[derive(Debug, Clone)]
pub struct Resposta {
    pub status: u16,
    pub corpo: Vec<u8>,
    /// Do envio do pedido ate' o ultimo byte da resposta.
    pub tempo: Duration,
}

impl Cliente {
    #[must_use]
    pub fn novo(base: &str) -> Self {
        let agente = Agent::config_builder()
            .http_status_as_error(false)
            .proxy(None)
            .max_redirects(0)
            .timeout_global(Some(LIMITE))
            .build()
            .into();
        Self {
            agente,
            base: format!("{base}/api/v1"),
        }
    }

    pub fn ler(&self, rota: &str) -> Result<Resposta, Falha> {
        self.pedir("GET", rota, None)
    }

    pub fn pedir(&self, metodo: &str, rota: &str, corpo: Option<&str>) -> Result<Resposta, Falha> {
        let falha = |e: String| Falha::Pedido(format!("{metodo} {rota}: {e}"));
        let pedido = Request::builder()
            .method(metodo)
            .uri(format!("{}{rota}", self.base));
        let inicio;
        let mut resposta = match corpo {
            Some(c) => {
                let p = pedido
                    .header("content-type", "application/json")
                    .body(c)
                    .map_err(|e| falha(e.to_string()))?;
                inicio = Instant::now();
                self.agente.run(p)
            }
            None => {
                let p = pedido.body(()).map_err(|e| falha(e.to_string()))?;
                inicio = Instant::now();
                self.agente.run(p)
            }
        }
        .map_err(|e| falha(e.to_string()))?;
        let corpo = resposta
            .body_mut()
            .read_to_vec()
            .map_err(|e| falha(e.to_string()))?;
        Ok(Resposta {
            status: resposta.status().as_u16(),
            corpo,
            tempo: inicio.elapsed(),
        })
    }
}
