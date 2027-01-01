// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! O dado bruto de uma execucao nao se perde para a seguinte.

#![allow(clippy::unwrap_used)]

use std::process::Command;

#[test]
fn resultado_que_ja_existe_nao_se_troca() {
    let pasta = tempfile::tempdir().unwrap();
    let saida = pasta.path().join("bom.json");
    std::fs::write(&saida, "o resultado bom").unwrap();
    let r = Command::new(env!("CARGO_BIN_EXE_mockcf-medida"))
        .args([
            "medir", "--rust", "x", "--blood", "x", "--tela", "x", "--saida",
        ])
        .arg(&saida)
        .output()
        .unwrap();
    assert!(!r.status.success());
    assert!(String::from_utf8_lossy(&r.stderr).contains("ja' existe"));
    assert_eq!(std::fs::read_to_string(&saida).unwrap(), "o resultado bom");
}
