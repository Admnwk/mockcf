// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! As regras puras contra `contrato/regras.json`, o mesmo arquivo que outra implementacao usa.

#![allow(clippy::expect_used, clippy::panic, clippy::unwrap_used)]

use mockcf_core::{Resultado, pagina, texto};
use serde_json::{Value, json};

fn casos(funcao: &str) -> Vec<(Value, Value)> {
    let tudo: Value =
        serde_json::from_str(include_str!("../../../contrato/regras.json")).expect("json valido");
    let lista = tudo[funcao].as_array().expect("funcao no arquivo");
    assert!(!lista.is_empty(), "{funcao} sem caso");
    lista.iter().map(|c| (c[0].clone(), c[1].clone())).collect()
}

fn confere(funcao: &str, regra: impl Fn(&str) -> Value) {
    for (entrada, saida) in casos(funcao) {
        let entrada = entrada.as_str().expect("entrada em texto");
        assert_eq!(regra(entrada), saida, "{funcao}({entrada:?})");
    }
}

fn valor(r: Resultado<String>) -> Value {
    match r {
        Ok(s) => json!(s),
        Err(e) => json!({ "erro": e.codigo() }),
    }
}

#[test]
fn textos() {
    confere("limpar", |s| json!(texto::limpar(s)));
    confere("chave_busca", |s| json!(texto::chave_busca(s)));
    confere("busca_numerica", |s| json!(texto::busca_numerica(s)));
    confere("telefone", |s| valor(texto::telefone(s)));
    confere("cep", |s| valor(texto::cep(s)));
    confere("uf", |s| valor(texto::uf(s)));
    confere("nome", |s| valor(texto::nome(s, 120)));
}

#[test]
fn paginas() {
    for (e, saida) in casos("recortar") {
        let n = |c: &str| e[c].as_i64().expect("numero");
        let r = pagina::recortar(n("total"), n("por_pagina"), n("pagina"));
        assert_eq!(
            json!({"pagina": r.pagina, "paginas": r.paginas, "pular": r.pular}),
            saida,
            "{e}"
        );
    }
}
