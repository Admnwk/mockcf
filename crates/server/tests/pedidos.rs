// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! O que o contrato nao alcanca: os enderecos da tela.

#![allow(clippy::expect_used, clippy::panic, clippy::unwrap_used)]

use axum_server::Handle;
use mockcf::{Estado, parar, reservar, rotas, servir};
use mockcf_core::Banco;
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
use tokio::net::TcpStream;

#[tokio::test]
async fn metodo_recusado_na_tela_tem_o_corpo_de_erro() {
    let dados = tempfile::tempdir().unwrap();
    let banco = Banco::abrir(&dados.path().join("t.db")).await.unwrap();
    let ouvinte = reservar(0).unwrap();
    let endereco = ouvinte.local_addr().unwrap();
    let controle = Handle::new();
    let estado = Estado {
        banco: banco.clone(),
        cifrado: false,
    };
    let servidor = tokio::spawn(servir(ouvinte, rotas(estado), None, controle.clone()));
    for caminho in ["/app/", "/app/nada.js", "/"] {
        let mut c = TcpStream::connect(endereco).await.unwrap();
        let pedido = format!(
            "POST {caminho} HTTP/1.1\r\nhost: {endereco}\r\nconnection: close\r\ncontent-length: 0\r\n\r\n"
        );
        c.write_all(pedido.as_bytes()).await.unwrap();
        let mut resposta = String::new();
        c.read_to_string(&mut resposta).await.unwrap();
        assert!(resposta.starts_with("HTTP/1.1 405 "), "{resposta}");
        assert!(
            resposta.contains(r#"{"erro":{"codigo":"metodo_recusado""#),
            "{resposta}"
        );
    }
    parar(&controle);
    servidor.await.unwrap().unwrap();
    banco.fechar().await;
}
