// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! HTTPS local com troca de chaves hibrida pos-quantica.
//!
//! O certificado nasce a cada partida e so' vive na memoria. So' TLS 1.3 e so' o grupo X25519MLKEM768: um cliente que nao
//! fala o grupo hibrido e' recusado, em vez de cair calado para a troca classica. O que e' pos-quantico aqui e' a troca de
//! chaves; a assinatura do certificado continua classica (ECDSA), porque os navegadores ainda nao aceitam outra.

use std::sync::Arc;

use aws_lc_rs::digest::{SHA256, digest};
use axum_server::tls_rustls::RustlsConfig;
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use rcgen::{CertificateParams, KeyPair, PublicKeyData};
use rustls::crypto::{CryptoProvider, aws_lc_rs as provedor};
use rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer};
use rustls::{ServerConfig, version::TLS13};
use thiserror::Error;

/// O unico grupo aceito.
pub const GRUPO: &str = "X25519MLKEM768";

#[derive(Debug, Error)]
#[error("nao consegui preparar o HTTPS local: {0}")]
pub enum ErroTls {
    Certificado(#[from] rcgen::Error),
    Configuracao(#[from] rustls::Error),
}

pub struct Tls {
    pub config: RustlsConfig,
    /// O certificado, para um cliente de teste confiar nele.
    pub certificado: CertificateDer<'static>,
    /// Resumo SHA-256 da chave publica, em base64: e' como a janela reconhece este certificado e nenhum outro.
    pub impressao: String,
}

/// Provedor de criptografia que so' oferece a troca de chaves hibrida.
pub fn so_hibrido() -> CryptoProvider {
    CryptoProvider {
        kx_groups: vec![provedor::kx_group::X25519MLKEM768],
        ..provedor::default_provider()
    }
}

pub fn preparar() -> Result<Tls, ErroTls> {
    let chave = KeyPair::generate()?;
    let nomes = vec!["localhost".to_owned(), "127.0.0.1".to_owned()];
    let certificado = CertificateParams::new(nomes)?.self_signed(&chave)?;
    let certificado = certificado.der().clone();
    let impressao = STANDARD.encode(digest(&SHA256, &chave.subject_public_key_info()));
    let privada = PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(chave.serialize_der()));
    let mut config = ServerConfig::builder_with_provider(Arc::new(so_hibrido()))
        .with_protocol_versions(&[&TLS13])?
        .with_no_client_auth()
        .with_single_cert(vec![certificado.clone()], privada)?;
    config.alpn_protocols = vec![b"h2".to_vec(), b"http/1.1".to_vec()];
    Ok(Tls {
        config: RustlsConfig::from_config(Arc::new(config)),
        certificado,
        impressao,
    })
}
