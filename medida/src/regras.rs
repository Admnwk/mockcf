// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! As regras puras cronometradas, sem rede nem banco. O par em Blood e' `blood/medida/main.blood`: a mesma conta, na mesma
//! ordem, e a soma no fim tem de ser igual.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use mockcf_core::{Resultado, pagina, texto};
use serde_json::Value;

use crate::{Falha, prazo};

const PRAZO: Duration = Duration::from_secs(600);

/// As regras de texto, na ordem em que todos os programas as cronometram; a conta das paginas vem por ultimo.
pub(crate) const DE_TEXTO: [&str; 5] = ["limpar", "chave_busca", "nome", "telefone", "cep"];
pub(crate) const RECORTAR: &str = "recortar";

/// Um dos dois programas que cronometram as regras.
#[derive(Debug, Clone)]
pub struct Cronometro {
    pub nome: String,
    pub exe: PathBuf,
    /// Antes do arquivo de casos e do numero de voltas.
    pub argumentos: Vec<String>,
}

/// Menos que isto por chamada, em nanossegundos, nenhum processador faz a conta: so' soma um resultado ja' pronto.
const PISO: f64 = 0.1;

/// O que um programa diz de uma regra.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cronometrada {
    pub regra: String,
    pub chamadas: u64,
    pub nanos: u64,
    /// O tamanho de tudo que a regra devolveu. Diferente entre os dois, eles nao fizeram a mesma conta.
    pub soma: u64,
}

impl Cronometrada {
    /// Nanossegundos de cada chamada.
    #[must_use]
    #[allow(clippy::cast_precision_loss)]
    pub fn cada(&self) -> f64 {
        self.nanos as f64 / self.chamadas as f64
    }

    /// A conta foi feita em todas as voltas? Se o compilador a fizesse uma vez so' e multiplicasse, com `curta`, que teve um
    /// decimo das voltas, cada chamada sairia 10 vezes mais cara que aqui; se guardasse o resultado e so' o somasse a cada volta,
    /// cada chamada ficaria abaixo do `PISO`.
    #[must_use]
    pub fn fez_todas(&self, curta: &Self) -> bool {
        self.cada() >= PISO && self.cada() * 3.0 > curta.cada()
    }
}

impl Cronometro {
    pub fn rodar(&self, casos: &Path, voltas: u32) -> Result<Vec<Cronometrada>, Falha> {
        let mut comando = Command::new(&self.exe);
        comando
            .args(&self.argumentos)
            .arg(casos)
            .arg(voltas.to_string());
        let saida = prazo::rodar(&mut comando, PRAZO)?;
        let texto = String::from_utf8_lossy(&saida.stdout);
        let lidas: Option<Vec<_>> = texto.lines().map(ler).collect();
        match lidas {
            Some(l) if saida.status.success() && !l.is_empty() => Ok(l),
            _ => Err(Falha::Resposta(format!(
                "as regras em {} nao rodaram: {texto}{}",
                self.nome,
                String::from_utf8_lossy(&saida.stderr)
            ))),
        }
    }
}

fn ler(linha: &str) -> Option<Cronometrada> {
    let mut partes = linha.split(' ');
    let regra = partes.next()?.to_owned();
    // CALADO-OK: linha torta vira None, e `rodar` mostra a saida inteira do programa
    let mut numero = || partes.next()?.parse().ok();
    Some(Cronometrada {
        regra,
        chamadas: numero()?,
        nanos: numero()?,
        soma: numero()?,
    })
}

/// Uma linha por regra: nome, chamadas, nanossegundos e soma. Nenhum dos dois lados esconde do compilador o que entra na conta:
/// fazer isso de um lado so' o deixaria mais lento.
pub fn cronometrar(casos: &Path, voltas: u32) -> Result<(), Falha> {
    let casos: Value = serde_json::from_str(&std::fs::read_to_string(casos)?)?;
    for regra in DE_TEXTO {
        let textos = lidos(&casos, regra)?;
        match regra {
            "limpar" => uma(regra, &textos, voltas, |s| texto::limpar(s).len()),
            "chave_busca" => uma(regra, &textos, voltas, |s| texto::chave_busca(s).len()),
            "nome" => uma(regra, &textos, voltas, |s| peso(texto::nome(s, 120))),
            "telefone" => uma(regra, &textos, voltas, |s| peso(texto::telefone(s))),
            _ => uma(regra, &textos, voltas, |s| peso(texto::cep(s))),
        }
    }
    let (contas, mut soma) = (1_000, 0);
    let inicio = Instant::now();
    for _ in 0..voltas {
        for total in 0..contas {
            soma += pagina::recortar(total, 20, total).pular;
        }
    }
    let gasto = inicio.elapsed().as_nanos();
    println!("{RECORTAR} {} {gasto} {soma}", i64::from(voltas) * contas);
    Ok(())
}

fn uma(regra: &str, textos: &[&str], voltas: u32, conta: impl Fn(&str) -> usize) {
    let mut soma = 0;
    let inicio = Instant::now();
    for _ in 0..voltas {
        for t in textos {
            soma += conta(t);
        }
    }
    let gasto = inicio.elapsed().as_nanos();
    println!("{regra} {} {gasto} {soma}", voltas as usize * textos.len());
}

/// Sem nenhum caso, ou com um que nao e' texto, a regra pareceria medida sem ter sido.
pub(crate) fn lidos<'c>(casos: &'c Value, regra: &str) -> Result<Vec<&'c str>, Falha> {
    casos[regra]
        .as_array()
        .filter(|l| !l.is_empty())
        .and_then(|l| l.iter().map(|caso| caso[0].as_str()).collect())
        .ok_or_else(|| Falha::Resposta(format!("os casos de \"{regra}\" faltam ou nao sao texto")))
}

/// O tamanho do texto aceito, ou o do codigo da recusa.
fn peso(r: Resultado<String>) -> usize {
    r.map_or_else(|e| e.codigo().len(), |s| s.len())
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn regra_sem_caso_nao_passa_por_medida() {
        let casos =
            serde_json::json!({"cep": [["13015-000", "13015000"]], "uf": [], "nome": [[1, "x"]]});
        assert!(lidos(&casos, "cep").is_ok_and(|l| l == ["13015-000"]));
        for regra in ["uf", "nome", "limpar"] {
            assert!(lidos(&casos, regra).is_err(), "{regra}");
        }
    }

    #[test]
    fn conta_feita_uma_vez_so_se_descobre() {
        let com = |chamadas, nanos| Cronometrada {
            regra: "recortar".to_owned(),
            chamadas,
            nanos,
            soma: 1,
        };
        assert!(com(1_000, 1_000).fez_todas(&com(100, 130)));
        assert!(!com(1_000, 100).fez_todas(&com(100, 100)));
        // uma soma por volta de mil contas: cresce com as voltas, e mesmo assim ninguem fez a conta
        assert!(!com(1_000_000, 1_000).fez_todas(&com(100_000, 100)));
    }

    #[test]
    fn le_a_linha_dos_dois_programas() {
        let certa = Cronometrada {
            regra: "cep".to_owned(),
            chamadas: 80,
            nanos: 65,
            soma: 64,
        };
        assert_eq!(ler("cep 80 65 64"), Some(certa));
        assert_eq!(ler("cep 80 65"), None);
        assert_eq!(ler("uso: regras regras.json VOLTAS"), None);
    }
}
