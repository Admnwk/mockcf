// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Servidor do mockcf. So' ouve no proprio computador: nao ha' login, entao nada daqui pode ir para a rede.

pub mod api;
mod borda;
mod erro;
pub mod janela;
mod tela;
pub mod tls;

use std::io;
use std::net::{Ipv4Addr, SocketAddr, TcpListener};
use std::time::Duration;

use axum::Router;
use axum_server::Handle;
use axum_server::tls_rustls::RustlsConfig;
use mockcf_core::Banco;

/// O que as rotas recebem.
#[derive(Debug, Clone)]
pub struct Estado {
    pub banco: Banco,
    /// Se a conexao com o navegador e' cifrada. Muda o esquema aceito na conferencia de origem.
    pub cifrado: bool,
}

/// Todas as rotas, com as protecoes da borda.
pub fn rotas(estado: Estado) -> Router {
    borda::aplicar(api::rotas(estado.clone()).merge(tela::rotas()), &estado)
}

/// Reserva a porta em `127.0.0.1`. Nao existe opcao de ouvir em outro endereco.
pub fn reservar(porta: u16) -> io::Result<TcpListener> {
    let ouvinte = TcpListener::bind(SocketAddr::from((Ipv4Addr::LOCALHOST, porta)))?;
    ouvinte.set_nonblocking(true)?;
    Ok(ouvinte)
}

/// Atende ate' alguem pedir para parar pelo `controle`.
pub async fn servir(
    ouvinte: TcpListener,
    rotas: Router,
    tls: Option<RustlsConfig>,
    controle: Handle<SocketAddr>,
) -> io::Result<()> {
    let servico = rotas.into_make_service();
    match tls {
        Some(config) => {
            axum_server::from_tcp_rustls(ouvinte, config)?
                .handle(controle)
                .serve(servico)
                .await
        }
        None => {
            axum_server::from_tcp(ouvinte)?
                .handle(controle)
                .serve(servico)
                .await
        }
    }
}

/// Para de aceitar e espera o que estava em andamento terminar.
pub fn parar(controle: &Handle<SocketAddr>) {
    controle.graceful_shutdown(Some(Duration::from_secs(5)));
}
