// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! O dado bruto de uma execucao nao se perde para a seguinte.

#![allow(clippy::unwrap_used)]

use std::path::Path;
use std::process::{Command, Output};

/// Os programas existem, para chegar ate' a criacao do arquivo; nenhum chega a abrir.
fn medir(saida: &Path) -> Output {
    let este = env!("CARGO_BIN_EXE_mockcf-medida");
    Command::new(este)
        .args([
            "medir", "--rust", este, "--blood", este, "--tela", "x", "--saida",
        ])
        .arg(saida)
        .output()
        .unwrap()
}

#[test]
fn resultado_que_ja_existe_nao_se_troca() {
    let pasta = tempfile::tempdir().unwrap();
    let saida = pasta.path().join("bom.json");
    std::fs::write(&saida, "o resultado bom").unwrap();
    let r = medir(&saida);
    assert!(!r.status.success());
    assert!(String::from_utf8_lossy(&r.stderr).contains("nao da' para criar"));
    assert_eq!(std::fs::read_to_string(&saida).unwrap(), "o resultado bom");
}

#[test]
fn caminho_ruim_se_descobre_antes_de_medir() {
    let pasta = tempfile::tempdir().unwrap();
    let r = medir(&pasta.path().join("nao-ha").join("x.json"));
    assert!(String::from_utf8_lossy(&r.stderr).contains("nao da' para criar"));
}

#[test]
fn falha_no_meio_guarda_o_motivo() {
    let pasta = tempfile::tempdir().unwrap();
    let saida = pasta.path().join("x.json");
    // sem `--regras-blood`, o primeiro grupo ja' falha
    assert!(!medir(&saida).status.success());
    assert!(
        std::fs::read_to_string(&saida)
            .unwrap()
            .contains("--regras-blood")
    );
}
