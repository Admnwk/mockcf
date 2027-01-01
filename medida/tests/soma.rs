// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Um programa que nao faz a conta certa nao sai na tabela como rapido.

#![allow(clippy::unwrap_used)]

use std::path::Path;

use mockcf_medida::regras::Cronometro;
use mockcf_medida::testes::{Medidas, Medidor};

/// Um programa que so' escreve `linha`, sem conta nenhuma.
fn de_mentira(nome: &str, linha: &str) -> Cronometro {
    let (exe, argumentos) = if cfg!(windows) {
        // o que vem depois de `rem`, que sao os casos e as voltas, o `cmd` ignora
        let tudo = format!("/c echo {linha}&rem");
        ("cmd", tudo.split(' ').map(str::to_owned).collect())
    } else {
        ("sh", vec!["-c".to_owned(), format!("echo {linha}")])
    };
    Cronometro {
        nome: nome.to_owned(),
        exe: exe.into(),
        argumentos,
    }
}

#[test]
fn soma_diferente_da_referencia_anula_os_dois() {
    let medidas = Medidas {
        rodadas: 2,
        ..Medidas::default()
    };
    let programas = [
        de_mentira("Rust", "cep 4 100 7"),
        de_mentira("Blood", "cep 4 50 7"),
    ];
    let medir = |certa: &str| {
        let mut medidor = Medidor::novo(&[], medidas, Path::new("."));
        let referencia = de_mentira("fora", certa);
        medidor
            .regras("navegador,", &programas, Some(&referencia), Path::new("x"))
            .unwrap();
        (medidor.linhas, medidor.anulados)
    };
    let (linhas, anulados) = medir("cep 4 900 7");
    assert_eq!(linhas.len(), 4);
    assert!(anulados.is_empty() && linhas.iter().all(|l| l.teste == "navegador, cep"));
    assert_eq!(linhas.first().map(|l| l.valor), Some(25.0));
    // os dois concordam entre si, e mesmo assim erraram
    let (linhas, anulados) = medir("cep 4 900 8");
    assert!(linhas.is_empty());
    assert_eq!(anulados.len(), 1);
}
