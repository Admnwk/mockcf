// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! O servidor contra o contrato: cada cenario num banco novo, por HTTP de verdade, e todos em seguida no mesmo banco.

#![allow(clippy::expect_used, clippy::panic, clippy::unwrap_used)]

use std::path::Path;

use axum_server::Handle;
use mockcf::{Estado, api, parar, reservar, rotas, servir};
use mockcf_contrato::{Cenario, Descricao, Executor};
use mockcf_core::Banco;

fn pasta() -> &'static Path {
    Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../contrato"))
}

async fn conferir(cenarios: Vec<Cenario>) -> Vec<String> {
    let dados = tempfile::tempdir().unwrap();
    let banco = Banco::abrir(&dados.path().join("t.db")).await.unwrap();
    let ouvinte = reservar(0).unwrap();
    let base = format!("http://{}", ouvinte.local_addr().unwrap());
    let controle = Handle::new();
    let estado = Estado {
        banco: banco.clone(),
        cifrado: false,
    };
    let servidor = tokio::spawn(servir(ouvinte, rotas(estado), None, controle.clone()));
    let descricao = Descricao::ler(&pasta().join("openapi.json")).unwrap();
    let mut executor = Executor::novo(&base, descricao).unwrap();
    let falhas = tokio::task::spawn_blocking(move || {
        cenarios
            .iter()
            .filter_map(|c| executor.rodar(c).err())
            .map(|e| e.to_string())
            .collect()
    })
    .await
    .unwrap();
    parar(&controle);
    servidor.await.unwrap().unwrap();
    banco.fechar().await;
    falhas
}

#[tokio::test]
async fn cada_cenario_num_banco_novo() {
    let cenarios = mockcf_contrato::carregar(&pasta().join("casos")).unwrap();
    assert!(cenarios.len() >= 11, "poucos cenarios: {}", cenarios.len());
    let mut falhas = Vec::new();
    for c in cenarios {
        falhas.extend(conferir(vec![c]).await);
    }
    assert!(falhas.is_empty(), "{}", falhas.join("\n"));
}

#[tokio::test]
async fn todos_no_mesmo_banco() {
    let cenarios = mockcf_contrato::carregar(&pasta().join("casos")).unwrap();
    let falhas = conferir(cenarios).await;
    assert!(falhas.is_empty(), "{}", falhas.join("\n"));
}

/// Mudou uma rota ou um tipo? Rode com `ATUALIZAR_OPENAPI=1`, confira o diff e envie o arquivo junto.
#[test]
fn o_openapi_do_repositorio_e_o_do_codigo() {
    let arquivo = pasta().join("openapi.json");
    let agora = api::documento().to_pretty_json().unwrap() + "\n";
    if std::env::var_os("ATUALIZAR_OPENAPI").is_some() {
        std::fs::write(&arquivo, &agora).unwrap();
    }
    let gravado = std::fs::read_to_string(&arquivo).unwrap_or_default();
    assert!(
        gravado == agora,
        "contrato/openapi.json esta' velho: rode com ATUALIZAR_OPENAPI=1"
    );
}

/// O limite escrito no OpenAPI e o do dicionario, que e' o que o nucleo confere, sao o mesmo.
#[test]
fn o_tamanho_de_cada_texto_e_o_do_dicionario() {
    let doc = serde_json::to_value(api::documento()).unwrap();
    let mut conferidos = 0;
    for (cadastro, entrada) in mockcf_core::dicionario::cadastros()
        .iter()
        .zip(["ContatoEntrada", "CategoriaEntrada"])
    {
        let campos = &doc["components"]["schemas"][entrada]["properties"];
        for c in cadastro.campos.iter().filter(|c| c.maximo.is_some()) {
            let escrito = campos[c.nome]["maxLength"].as_u64();
            assert_eq!(escrito, c.maximo.map(|m| m as u64), "{entrada}.{}", c.nome);
            conferidos += 1;
        }
    }
    assert!(conferidos >= 6, "so' {conferidos} campos com limite");
}

/// Dois tipos com o mesmo nome viram um so' no OpenAPI, calado: um cadastro ficaria descrito com os campos do outro.
#[test]
fn cada_entrada_tem_a_propria_descricao() {
    let doc = serde_json::to_value(api::documento()).unwrap();
    for (rota, campo, alheio) in [
        ("contatos", "telefone", "cor"),
        ("categorias", "cor", "telefone"),
    ] {
        let corpo = &doc["paths"][format!("/api/v1/{rota}")]["post"]["requestBody"];
        let nome = corpo["content"]["application/json"]["schema"]["$ref"]
            .as_str()
            .unwrap();
        let campos = &doc.pointer(nome.trim_start_matches('#')).unwrap()["properties"];
        assert!(campos.get(campo).is_some(), "{rota} sem {campo}");
        assert!(campos.get(alheio).is_none(), "{rota} com {alheio}");
    }
}
