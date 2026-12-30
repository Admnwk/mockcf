// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! A conexao cifrada: troca de chaves hibrida, e recusa de quem nao a fala.

#![allow(clippy::expect_used, clippy::panic, clippy::unwrap_used)]

use std::net::SocketAddr;
use std::sync::Arc;

use axum_server::Handle;
use mockcf::{Estado, parar, reservar, rotas, servir, tls};
use mockcf_core::Banco;
use rustls::crypto::{CryptoProvider, aws_lc_rs};
use rustls::pki_types::{CertificateDer, ServerName};
use rustls::{ClientConfig, ClientConnection, RootCertStore, Stream};

/// Abre a conexao com o provedor dado, pede `/saude` e devolve o grupo negociado e a resposta.
fn pedir(
    onde: SocketAddr,
    certificado: CertificateDer<'static>,
    provedor: CryptoProvider,
) -> std::io::Result<(String, String)> {
    use std::io::{Read, Write};
    let mut raizes = RootCertStore::empty();
    raizes.add(certificado).unwrap();
    let config = ClientConfig::builder_with_provider(Arc::new(provedor))
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_root_certificates(raizes)
        .with_no_client_auth();
    let nome = ServerName::try_from("127.0.0.1").unwrap();
    let mut conexao = ClientConnection::new(Arc::new(config), nome).unwrap();
    let mut tcp = std::net::TcpStream::connect(onde)?;
    let mut fluxo = Stream::new(&mut conexao, &mut tcp);
    write!(
        fluxo,
        "GET /api/v1/saude HTTP/1.1\r\nHost: {onde}\r\nConnection: close\r\n\r\n"
    )?;
    let mut texto = String::new();
    fluxo.read_to_string(&mut texto)?;
    let grupo = conexao.negotiated_key_exchange_group().unwrap();
    Ok((format!("{:?}", grupo.name()), texto))
}

#[tokio::test]
async fn so_fala_a_troca_de_chaves_hibrida() {
    let dados = tempfile::tempdir().unwrap();
    let banco = Banco::abrir(&dados.path().join("t.db")).await.unwrap();
    let ouvinte = reservar(0).unwrap();
    let onde = ouvinte.local_addr().unwrap();
    let t = tls::preparar().unwrap();
    let controle = Handle::new();
    let estado = Estado {
        banco: banco.clone(),
        cifrado: true,
    };
    let servidor = tokio::spawn(servir(
        ouvinte,
        rotas(estado),
        Some(t.config),
        controle.clone(),
    ));

    let certificado = t.certificado.clone();
    let (grupo, texto) = tokio::task::spawn_blocking(move || {
        pedir(onde, certificado, aws_lc_rs::default_provider())
    })
    .await
    .unwrap()
    .unwrap();
    assert_eq!(grupo, tls::GRUPO);
    assert!(texto.starts_with("HTTP/1.1 200"), "{texto}");
    assert!(
        texto.contains(r#""troca_de_chaves":"X25519MLKEM768""#),
        "{texto}"
    );

    let classico = CryptoProvider {
        kx_groups: vec![aws_lc_rs::kx_group::X25519],
        ..aws_lc_rs::default_provider()
    };
    let recusa = tokio::task::spawn_blocking(move || pedir(onde, t.certificado, classico))
        .await
        .unwrap();
    assert!(
        recusa.is_err(),
        "cliente so' com a troca classica foi atendido"
    );

    parar(&controle);
    servidor.await.unwrap().unwrap();
    banco.fechar().await;
}
