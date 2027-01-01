// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! O que se guarda de uma execucao e a tabela que sai dela.

use std::collections::BTreeSet;
use std::path::Path;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use sysinfo::{Disks, System};

use crate::Falha;
use crate::conta::{Faixa, Veredito, comparar};
use crate::servidor::Programa;
use crate::telas::{NO_RITMO, QUADROS, Tela};
use crate::testes::{Anulado, Linha, Medidas};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ambiente {
    pub sistema: String,
    pub processador: String,
    pub nucleos: usize,
    pub memoria_gb: u64,
    pub disco: String,
}

impl Ambiente {
    pub fn daqui(pasta: &Path) -> Result<Self, Falha> {
        let s = System::new_all()?;
        let disco = Disks::new_with_refreshed_list()?
            .iter()
            .filter(|d| pasta.starts_with(d.mount_point()))
            .max_by_key(|d| d.mount_point().as_os_str().len())
            .map(|d| format!("{} {}", d.kind(), d.file_system().to_string_lossy()));
        let nao_sei = || "nao sei".to_owned();
        Ok(Self {
            sistema: System::long_os_version()?,
            processador: s
                .cpus()
                .first()
                .map_or_else(nao_sei, |c| c.brand().trim().to_owned()),
            nucleos: s.cpus().len(),
            memoria_gb: (s.total_memory() + (1 << 29)) >> 30,
            disco: disco.unwrap_or_else(nao_sei),
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Executavel {
    pub nome: String,
    pub sha256: String,
    pub bytes: u64,
}

impl Executavel {
    pub fn de(p: &Programa) -> Result<Self, Falha> {
        let conteudo = std::fs::read(&p.exe)?;
        let sha256 = Sha256::digest(&conteudo)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        Ok(Self {
            nome: p.nome.clone(),
            sha256,
            bytes: conteudo.len() as u64,
        })
    }
}

/// O arquivo bruto de uma execucao.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Execucao {
    pub ambiente: Ambiente,
    pub executaveis: Vec<Executavel>,
    pub medidas: Medidas,
    pub linhas: Vec<Linha>,
    pub anulados: Vec<Anulado>,
    /// O que interrompeu a execucao, se algo interrompeu. O que ja' estava medido fica.
    #[serde(default)]
    pub falha: Option<String>,
    /// So' nas medidas de janela.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tela: Option<Tela>,
}

impl Execucao {
    /// Por que esta execucao nao serve para publicar. `None`: serve.
    fn ressalva(&self) -> Option<String> {
        let (fez, pede) = (self.medidas.rodadas, Medidas::default().rodadas);
        if let Some(f) = &self.falha {
            return Some(format!("execução interrompida: {}", f.replace('|', "/")));
        }
        if self.medidas.ensaio {
            return Some(format!("ensaio curto, com {fez} rodadas"));
        }
        (fez < pede).then(|| format!("{fez} rodadas, e a metodologia pede {pede}"))
    }
}

/// O maior e' melhor so' nestas; nas outras (tempo, memoria, disco), o menor.
const MAIOR_GANHA: [&str; 3] = ["pedidos por segundo", QUADROS, NO_RITMO];

/// A tabela em Markdown. Os tres primeiros executaveis sao os dois comparados e a copia do primeiro, que serve de prova de
/// ruido; sem a copia, a tabela sai dizendo que a prova nao foi feita.
#[must_use]
pub fn tabela(e: &Execucao) -> String {
    let nomes: Vec<&str> = e.executaveis.iter().map(|x| x.nome.as_str()).collect();
    let (Some(a), Some(b)) = (nomes.first(), nomes.get(1)) else {
        return "Falta programa para comparar.\n".to_owned();
    };
    let mut vistos = BTreeSet::new();
    let ordem: Vec<(&str, &str)> = e
        .linhas
        .iter()
        .map(|l| (l.teste.as_str(), l.medida.as_str()))
        .filter(|t| vistos.insert(*t))
        .collect();
    let mut s = e.ressalva().map_or_else(String::new, |r| {
        format!("**Não serve para publicar:** {r}.\n\n")
    });
    if e.tela.as_ref().and_then(|t| t.mesma_placa) == Some(false) {
        s += "**Placas de vídeo diferentes:** cada programa desenhou numa, e a diferença entre eles é também a das placas.\n\n";
    }
    s += &format!("| teste | medida | {a} | {b} | resultado |\n|---|---|---:|---:|---|\n");
    for (teste, medida) in ordem {
        let valores = |programa: &str| -> Vec<f64> {
            e.linhas
                .iter()
                .filter(|l| l.teste == teste && l.medida == medida && l.programa == programa)
                .map(|l| l.valor)
                .collect()
        };
        let faixa = |programa: &str| Faixa::de(&valores(programa));
        // com rodada faltando, a mediana seria so' das que deram certo
        let faltou: Vec<String> = nomes
            .iter()
            .map(|n| {
                let rodadas: BTreeSet<u32> = e
                    .linhas
                    .iter()
                    .filter(|l| l.teste == teste && l.medida == medida && l.programa == *n)
                    .map(|l| l.rodada)
                    .collect();
                (*n, rodadas.len())
            })
            .filter(|(_, tem)| *tem < e.medidas.rodadas as usize)
            .map(|(n, tem)| format!("{n} {tem}"))
            .collect();
        let menor = !MAIOR_GANHA.contains(&medida);
        let (fa, fb) = (faixa(a), faixa(b));
        let anulado = e.anulados.iter().find(|x| x.teste == teste);
        let ruido = nomes
            .get(2)
            .and_then(|c| faixa(c))
            .zip(fa)
            .map(|(c, a)| comparar(a, c, menor));
        let resultado = match (anulado, fa.zip(fb), ruido) {
            (Some(x), _, _) => format!("anulado: {}", x.motivo.replace('|', "/")),
            _ if !faltou.is_empty() => format!(
                "sem veredito, de {} rodadas: {}",
                e.medidas.rodadas,
                faltou.join(", ")
            ),
            (_, None, _) => "faltou medida".to_owned(),
            (_, _, Some(Veredito::Primeiro(v) | Veredito::Segundo(v))) => {
                format!("não vale: {a} contra ele mesmo deu {}", vezes(v))
            }
            (_, Some((fa, fb)), r) => {
                let sem_prova = if r.is_none() {
                    " (sem prova de ruído)"
                } else {
                    ""
                };
                match comparar(fa, fb, menor) {
                    Veredito::Empate => format!("empate{sem_prova}"),
                    Veredito::Primeiro(v) => format!("**{a}**, {}{sem_prova}", vezes(v)),
                    Veredito::Segundo(v) => format!("**{b}**, {}{sem_prova}", vezes(v)),
                }
            }
        };
        s += &format!(
            "| {teste} | {medida} | {} | {} | {resultado} |\n",
            texto(fa),
            texto(fb)
        );
    }
    for x in e
        .anulados
        .iter()
        .filter(|x| !vistos.iter().any(|(t, _)| *t == x.teste))
    {
        s += &format!(
            "| {} | | | | anulado: {} |\n",
            x.teste,
            x.motivo.replace('|', "/")
        );
    }
    s
}

fn texto(f: Option<Faixa>) -> String {
    f.map_or_else(String::new, |f| {
        format!(
            "{} ({} a {})",
            numero(f.mediana),
            numero(f.menor),
            numero(f.maior)
        )
    })
}

/// Quem gastou zero nao gastou tantas vezes menos.
fn vezes(v: f64) -> String {
    if v.is_finite() {
        format!("{}x", numero(v))
    } else {
        "zero contra algum".to_owned()
    }
}

/// Com virgula, e tantas casas quantas dizem alguma coisa.
fn numero(v: f64) -> String {
    let casas = match v.abs() {
        0.0 => 0,
        x if x >= 100.0 => 0,
        x if x >= 10.0 => 1,
        x if x >= 1.0 => 2,
        _ => 3,
    };
    format!("{v:.casas$}").replace('.', ",")
}

#[cfg(test)]
mod testes {
    use super::*;

    fn execucao(valores: &[(&str, f64)], anulados: Vec<Anulado>) -> Execucao {
        let linhas = valores
            .iter()
            .flat_map(|(programa, v)| {
                (1..=10).map(move |rodada| Linha {
                    teste: "lista".to_owned(),
                    medida: "p50 (ms)".to_owned(),
                    programa: (*programa).to_owned(),
                    rodada,
                    valor: *v + f64::from(rodada) / 1000.0,
                    pedidos: 300,
                })
            })
            .collect();
        Execucao {
            ambiente: Ambiente {
                sistema: String::new(),
                processador: String::new(),
                nucleos: 1,
                memoria_gb: 1,
                disco: String::new(),
            },
            executaveis: valores
                .iter()
                .map(|(n, _)| Executavel {
                    nome: (*n).to_owned(),
                    sha256: String::new(),
                    bytes: 0,
                })
                .collect(),
            medidas: Medidas::default(),
            linhas,
            anulados,
            falha: None,
            tela: None,
        }
    }

    #[test]
    fn a_tabela_diz_quando_nao_serve_para_publicar() {
        let tres = [("Rust", 2.0), ("Blood", 1.0), ("Rust de novo", 2.0)];
        let mut e = execucao(&tres, vec![]);
        assert!(!tabela(&e).contains("Não serve"));
        // o p99 de um programa so' saiu em 2 das 10 rodadas
        e.linhas.retain(|l| l.programa != "Blood" || l.rodada <= 2);
        let faltou = tabela(&e);
        assert!(
            faltou.contains("sem veredito, de 10 rodadas: Blood 2 |"),
            "{faltou}"
        );
        let repetidas: Vec<_> = e
            .linhas
            .iter()
            .filter(|l| l.programa == "Blood")
            .cloned()
            .collect();
        for _ in 0..4 {
            e.linhas.extend(repetidas.clone());
        }
        assert!(tabela(&e).contains("sem veredito, de 10 rodadas: Blood 2 |"));
        e.medidas.rodadas = 2;
        assert!(tabela(&e).contains("**Não serve para publicar:** 2 rodadas"));
        e.medidas.ensaio = true;
        assert!(tabela(&e).contains("ensaio curto"));
        e.falha = Some("o servidor fechou".to_owned());
        assert!(tabela(&e).contains("interrompida: o servidor fechou"));
    }

    #[test]
    fn a_tabela_diz_quem_ganhou_e_quando_nao_vale() {
        let ganhou = tabela(&execucao(
            &[("Rust", 2.0), ("Blood", 1.0), ("Rust de novo", 2.0)],
            vec![],
        ));
        assert!(ganhou.contains("**Blood**, 1,99x |"), "{ganhou}");
        let ruido = tabela(&execucao(
            &[("Rust", 2.0), ("Blood", 1.0), ("Rust de novo", 3.0)],
            vec![],
        ));
        assert!(
            ruido.contains("não vale: Rust contra ele mesmo deu 1,50x"),
            "{ruido}"
        );
        let mut zero = execucao(
            &[("Rust", 0.0), ("Blood", 1.0), ("Rust de novo", 0.0)],
            vec![],
        );
        zero.linhas
            .iter_mut()
            .for_each(|l| l.valor = l.valor.floor());
        assert!(tabela(&zero).contains("**Rust**, zero contra algum |"));
        let mut placas = execucao(&[("Rust", 2.0), ("Blood", 1.0)], vec![]);
        for (mesma, avisa) in [(None, false), (Some(true), false), (Some(false), true)] {
            placas.tela = Some(Tela {
                mesma_placa: mesma,
                ..Tela::default()
            });
            assert_eq!(
                tabela(&placas).contains("**Placas de vídeo diferentes:**"),
                avisa
            );
        }
        let sem = tabela(&execucao(&[("Rust", 2.0), ("Blood", 1.0)], vec![]));
        assert!(sem.contains("(sem prova de ruído)"), "{sem}");
        let fora = Anulado {
            teste: "lista".to_owned(),
            motivo: "status 500".to_owned(),
        };
        let anulado = tabela(&execucao(
            &[("Rust", 2.0), ("Blood", 1.0), ("Rust de novo", 2.0)],
            vec![fora],
        ));
        assert!(
            anulado.contains("anulado: status 500") && !anulado.contains("**Blood**"),
            "{anulado}"
        );
    }
}
