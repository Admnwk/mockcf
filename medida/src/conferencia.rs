// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! O medidor contra o `oha`, ferramenta de outra autoria: os dois pedem a mesma coisa ao mesmo servidor e tem de chegar ao
//! mesmo tempo.

use std::path::Path;
use std::process::Command;
use std::time::Duration;

use serde_json::Value;

use crate::conta::{EMPATE, Faixa, percentil};
use crate::pedido::Cliente;
use crate::{Falha, prazo};

const PEDIDOS: usize = 300;
const VOLTAS: usize = 5;
const PRAZO: Duration = Duration::from_secs(60);
/// Num pedido muito curto, o proprio programa que mede pesa: abaixo disto a diferenca nao diz nada.
const FOLGA_MS: f64 = 0.1;

#[derive(Debug, Clone, Copy)]
pub struct Conferido {
    pub nosso: f64,
    pub oha: f64,
}

impl Conferido {
    #[must_use]
    pub fn bate(&self) -> bool {
        let diferenca = (self.nosso - self.oha).abs();
        diferenca <= FOLGA_MS || diferenca <= self.oha * EMPATE
    }
}

/// A mediana do p50 de cinco voltas de cada, intercaladas, com uma pessoa so'.
pub fn conferir(oha: &Path, base: &str, rota: &str) -> Result<Conferido, Falha> {
    let cliente = Cliente::novo(base);
    let (mut nossos, mut deles) = (Vec::new(), Vec::new());
    for _ in 0..VOLTAS {
        let mut tempos = Vec::with_capacity(PEDIDOS);
        for _ in 0..PEDIDOS {
            tempos.push(cliente.ler(rota)?.tempo.as_secs_f64() * 1000.0);
        }
        nossos.extend(percentil(&tempos, 50));
        deles.push(pelo_oha(oha, &format!("{base}/api/v1{rota}"))?);
    }
    let meio = |v: &[f64]| {
        Faixa::de(v)
            .map(|f| f.mediana)
            .ok_or_else(|| Falha::Resposta("nenhuma volta medida".to_owned()))
    };
    Ok(Conferido {
        nosso: meio(&nossos)?,
        oha: meio(&deles)?,
    })
}

fn pelo_oha(oha: &Path, url: &str) -> Result<f64, Falha> {
    let mut comando = Command::new(oha);
    comando.args([
        "-n",
        &PEDIDOS.to_string(),
        "-c",
        "1",
        "--no-tui",
        "--output-format",
        "json",
        url,
    ]);
    let saida = prazo::rodar(&mut comando, PRAZO)?;
    if !saida.status.success() {
        return Err(Falha::Resposta(format!(
            "o oha falhou: {}",
            String::from_utf8_lossy(&saida.stderr)
        )));
    }
    let v: Value = serde_json::from_slice(&saida.stdout)?;
    let certas = v["statusCodeDistribution"]["200"].as_u64();
    let p50 = v["latencyPercentiles"]["p50"].as_f64();
    match p50 {
        Some(p) if certas == Some(PEDIDOS as u64) => Ok(p * 1000.0),
        _ => Err(Falha::Resposta(format!(
            "o oha nao contou {PEDIDOS} respostas certas: {certas:?}, p50 {p50:?}"
        ))),
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn bate_com_dez_por_cento_ou_um_decimo_de_ms() {
        let c = |nosso, oha| Conferido { nosso, oha }.bate();
        assert!(c(10.9, 10.0) && c(9.1, 10.0) && c(0.28, 0.2));
        assert!(!c(11.2, 10.0) && !c(0.35, 0.2));
    }
}
