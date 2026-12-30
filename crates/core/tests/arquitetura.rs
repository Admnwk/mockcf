// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! O que o nucleo nao pode virar.

#![allow(clippy::expect_used, clippy::panic, clippy::unwrap_used)]

use std::path::{Path, PathBuf};

fn arquivos_rs(pasta: &Path, saida: &mut Vec<PathBuf>) {
    for item in std::fs::read_dir(pasta).expect("pasta legivel") {
        let caminho = item.expect("item legivel").path();
        if caminho.is_dir() {
            arquivos_rs(&caminho, saida);
        } else if caminho.extension().is_some_and(|e| e == "rs") {
            saida.push(caminho);
        }
    }
}

#[test]
fn o_nucleo_nao_conhece_transporte() {
    let manifesto = include_str!("../Cargo.toml");
    for proibido in ["axum", "hyper", "reqwest", "tower", "clap"] {
        assert!(
            !manifesto.contains(proibido),
            "o nucleo depende de {proibido}"
        );
    }
}

#[test]
fn todo_fonte_tem_o_aviso_da_licenca() {
    let raiz = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut fontes = Vec::new();
    for pasta in ["crates", "gpui/src"] {
        let antes = fontes.len();
        arquivos_rs(&raiz.join(pasta), &mut fontes);
        assert!(fontes.len() > antes + 5, "poucos arquivos em {pasta}");
    }
    for f in fontes {
        let texto = std::fs::read_to_string(&f).expect("fonte legivel");
        assert!(
            texto.starts_with(
                "// This Source Code Form is subject to the terms of the Mozilla Public"
            ),
            "sem aviso da licenca: {}",
            f.display()
        );
    }
}
