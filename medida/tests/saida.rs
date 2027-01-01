// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! O dado bruto de uma execucao nao se perde para a seguinte.

#![allow(clippy::unwrap_used)]

use std::path::Path;
use std::process::Command;

/// O arquivo de casos nao existe: o primeiro grupo falha depois de comecar.
const SEM_CASOS: [&str; 6] = [
    "--grupos",
    "regras",
    "--regras-blood",
    "x",
    "--casos",
    "nao-ha.json",
];

/// Os programas existem, para chegar ate' a criacao do arquivo; nenhum chega a abrir.
fn medir(saida: &Path, mais: &[&str]) -> (bool, String) {
    let este = env!("CARGO_BIN_EXE_mockcf-medida");
    let r = Command::new(este)
        .args([
            "medir", "--rust", este, "--blood", este, "--tela", "x", "--fontes", "x", "--saida",
        ])
        .arg(saida)
        .args(mais)
        .output()
        .unwrap();
    (
        r.status.success(),
        String::from_utf8_lossy(&r.stderr).into_owned(),
    )
}

#[test]
fn resultado_que_ja_existe_nao_se_troca() {
    let pasta = tempfile::tempdir().unwrap();
    let saida = pasta.path().join("bom.json");
    std::fs::write(&saida, "o resultado bom").unwrap();
    let (certo, erro) = medir(&saida, &SEM_CASOS);
    assert!(!certo && erro.contains("nao da' para criar"), "{erro}");
    assert_eq!(std::fs::read_to_string(&saida).unwrap(), "o resultado bom");
}

#[test]
fn caminho_ruim_se_descobre_antes_de_medir() {
    let pasta = tempfile::tempdir().unwrap();
    let (certo, erro) = medir(&pasta.path().join("nao-ha").join("x.json"), &SEM_CASOS);
    assert!(!certo && erro.contains("nao da' para criar"), "{erro}");
}

#[test]
fn falha_no_meio_guarda_o_motivo() {
    let pasta = tempfile::tempdir().unwrap();
    let saida = pasta.path().join("x.json");
    assert!(!medir(&saida, &SEM_CASOS).0);
    let guardado = std::fs::read_to_string(&saida).unwrap();
    assert!(
        guardado.contains("as regras em Rust nao rodaram"),
        "{guardado}"
    );
}

#[test]
fn opcao_que_falta_nao_gasta_o_nome_do_resultado() {
    let pasta = tempfile::tempdir().unwrap();
    let saida = pasta.path().join("x.json");
    let (certo, erro) = medir(&saida, &[]);
    assert!(!certo && erro.contains("--regras-blood"), "{erro}");
    assert!(!saida.exists());
}

#[test]
fn opcao_que_falta_nao_cria_o_arquivo() {
    let pasta = tempfile::tempdir().unwrap();
    let saida = pasta.path().join("x.json");
    let (certo, erro) = medir(&saida, &["--grupos", "navegador"]);
    assert!(!certo && erro.contains("--modulos"), "{erro}");
    assert!(!saida.exists());
}
