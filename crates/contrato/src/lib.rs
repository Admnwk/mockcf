// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Executor do contrato: le os cenarios de `contrato/casos` e confere uma implementacao por HTTP. Nao sabe em que linguagem
//! ela foi escrita. O formato dos cenarios esta' em `contrato/LEIAME.md`.

use std::collections::BTreeMap;
use std::path::Path;
use std::time::Duration;

use serde::Deserialize;
use serde_json::{Value, json};
use thiserror::Error;
use ureq::Agent;
use ureq::http::Request;

#[derive(Debug, Error)]
pub enum FalhaContrato {
    #[error("nao consegui ler o cenario {arquivo}: {causa}")]
    Cenario { arquivo: String, causa: String },
    #[error("{cenario} / {passo}: {causa}")]
    Passo {
        cenario: String,
        passo: String,
        causa: String,
    },
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Cenario {
    pub nome: String,
    pub passos: Vec<Passo>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Passo {
    pub faz: String,
    /// Metodo e caminho: `GET /contatos?q=ana`.
    pub pede: String,
    #[serde(default)]
    pub cabecalhos: BTreeMap<String, String>,
    pub corpo: Option<Value>,
    pub status: u16,
    /// Ponteiro JSON (RFC 6901) e o valor esperado ali.
    #[serde(default)]
    pub confere: BTreeMap<String, Value>,
    /// Cabecalhos que a resposta tem de trazer.
    #[serde(default)]
    pub confere_cabecalhos: BTreeMap<String, Value>,
    /// Nome e ponteiro JSON: guarda o valor para os passos seguintes.
    #[serde(default)]
    pub guarda: BTreeMap<String, String>,
}

/// Le todos os `.json` da pasta, em ordem de nome.
pub fn carregar(pasta: &Path) -> Result<Vec<Cenario>, FalhaContrato> {
    let falha = |arquivo: &Path, causa: String| FalhaContrato::Cenario {
        arquivo: arquivo.display().to_string(),
        causa,
    };
    let mut arquivos = Vec::new();
    for item in std::fs::read_dir(pasta).map_err(|e| falha(pasta, e.to_string()))? {
        let caminho = item.map_err(|e| falha(pasta, e.to_string()))?.path();
        if caminho.extension().is_some_and(|e| e == "json") {
            arquivos.push(caminho);
        }
    }
    arquivos.sort();
    arquivos
        .iter()
        .map(|a| {
            let texto = std::fs::read_to_string(a).map_err(|e| falha(a, e.to_string()))?;
            serde_json::from_str(&texto).map_err(|e| falha(a, e.to_string()))
        })
        .collect()
}

/// Roda um cenario contra `base` (`http://127.0.0.1:8641`). Para no primeiro passo que nao confere.
pub fn rodar(base: &str, cenario: &Cenario) -> Result<(), FalhaContrato> {
    let agente: Agent = Agent::config_builder()
        .http_status_as_error(false)
        .timeout_global(Some(Duration::from_secs(15)))
        .build()
        .into();
    let mut guardado = BTreeMap::new();
    for passo in &cenario.passos {
        um_passo(&agente, base, passo, &mut guardado).map_err(|causa| FalhaContrato::Passo {
            cenario: cenario.nome.clone(),
            passo: passo.faz.clone(),
            causa,
        })?;
    }
    Ok(())
}

fn um_passo(
    agente: &Agent,
    base: &str,
    passo: &Passo,
    guardado: &mut BTreeMap<String, Value>,
) -> Result<(), String> {
    let (metodo, caminho) = passo
        .pede
        .split_once(' ')
        .ok_or("`pede` precisa de metodo e caminho")?;
    let caminho = no_caminho(caminho, guardado);
    let mut pedido = Request::builder()
        .method(metodo)
        .uri(format!("{base}/api/v1{caminho}"));
    for (nome, valor) in &passo.cabecalhos {
        pedido = pedido.header(nome, valor);
    }
    let resposta = match &passo.corpo {
        Some(corpo) => {
            if !passo.cabecalhos.contains_key("content-type") {
                pedido = pedido.header("content-type", "application/json");
            }
            // texto puro vai como esta', para dar para mandar um JSON quebrado
            let texto = match trocar(corpo, guardado) {
                Value::String(s) => s,
                v => v.to_string(),
            };
            agente.run(pedido.body(texto).map_err(|e| e.to_string())?)
        }
        None => agente.run(pedido.body(()).map_err(|e| e.to_string())?),
    };
    let mut resposta = resposta.map_err(|e| format!("sem resposta: {e}"))?;
    let status = resposta.status().as_u16();
    let texto = resposta
        .body_mut()
        .read_to_string()
        .map_err(|e| format!("corpo ilegivel: {e}"))?;
    if status != passo.status {
        return Err(format!("esperava {}, veio {status}: {texto}", passo.status));
    }
    let corpo: Value = if texto.is_empty() {
        Value::Null
    } else {
        serde_json::from_str(&texto)
            .map_err(|e| format!("a resposta nao e' JSON ({e}): {texto}"))?
    };
    for (ponteiro, esperado) in &passo.confere {
        conferir(
            ponteiro,
            &trocar(esperado, guardado),
            corpo.pointer(ponteiro),
        )?;
    }
    for (nome, esperado) in &passo.confere_cabecalhos {
        let veio = resposta
            .headers()
            .get(nome)
            .and_then(|v| v.to_str().ok())
            .map(|v| json!(v));
        conferir(nome, esperado, veio.as_ref())?;
    }
    for (nome, ponteiro) in &passo.guarda {
        let valor = corpo
            .pointer(ponteiro)
            .ok_or_else(|| format!("nada em `{ponteiro}` para guardar"))?;
        guardado.insert(nome.clone(), valor.clone());
    }
    Ok(())
}

/// `{id}` no caminho vira o valor guardado.
fn no_caminho(caminho: &str, guardado: &BTreeMap<String, Value>) -> String {
    guardado.iter().fold(caminho.to_owned(), |c, (nome, v)| {
        let texto = v.as_str().map_or_else(|| v.to_string(), str::to_owned);
        c.replace(&format!("{{{nome}}}"), &texto)
    })
}

/// `"$id"` num valor vira o valor guardado, com o tipo dele.
fn trocar(v: &Value, guardado: &BTreeMap<String, Value>) -> Value {
    match v {
        Value::String(s) => s
            .strip_prefix('$')
            .and_then(|nome| guardado.get(nome))
            .unwrap_or(v)
            .clone(),
        Value::Array(a) => a.iter().map(|x| trocar(x, guardado)).collect(),
        Value::Object(o) => o
            .iter()
            .map(|(k, x)| (k.clone(), trocar(x, guardado)))
            .collect(),
        _ => v.clone(),
    }
}

fn conferir(onde: &str, esperado: &Value, veio: Option<&Value>) -> Result<(), String> {
    let regra = esperado
        .as_object()
        .and_then(|o| o.iter().next())
        .filter(|(k, _)| k.starts_with('$'));
    let certo = match (regra, veio) {
        (Some((k, quer)), _) if k == "$existe" => Some(veio.is_some()) == quer.as_bool(),
        (_, None) => false,
        (Some((k, quer)), Some(v)) => match k.as_str() {
            "$contem" => match (v.as_str(), quer.as_str()) {
                (Some(v), Some(q)) => v.contains(q),
                _ => false,
            },
            "$tamanho" => v.as_array().map(|a| a.len() as u64) == quer.as_u64(),
            "$minimo" => v.as_i64().zip(quer.as_i64()).is_some_and(|(v, q)| v >= q),
            _ => return Err(format!("regra desconhecida no cenario: {k}")),
        },
        (None, Some(v)) => v == esperado,
    };
    if certo {
        Ok(())
    } else {
        let veio = veio.map_or_else(|| "nada".to_owned(), Value::to_string);
        Err(format!("em `{onde}` esperava {esperado}, veio {veio}"))
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn a_conferencia_reprova_o_que_difere() {
        let v = json!(["a", "b"]);
        assert!(conferir("x", &json!({"$tamanho": 2}), Some(&v)).is_ok());
        assert!(conferir("x", &json!({"$tamanho": 3}), Some(&v)).is_err());
        assert!(conferir("x", &json!({"$contem": "b"}), Some(&json!("abc"))).is_ok());
        assert!(conferir("x", &json!({"$contem": "z"}), Some(&json!("abc"))).is_err());
        assert!(conferir("x", &json!({"$existe": false}), None).is_ok());
        assert!(conferir("x", &json!({"$existe": false}), Some(&v)).is_err());
        assert!(conferir("x", &json!({"$minimo": 2}), Some(&json!(1))).is_err());
        assert!(conferir("x", &json!(1), None).is_err());
        assert!(conferir("x", &json!(1), Some(&json!("1"))).is_err());
        assert!(conferir("x", &json!({"$errada": 1}), Some(&v)).is_err());
    }

    #[test]
    fn troca_pelo_valor_guardado() {
        let g = BTreeMap::from([("id".to_owned(), json!(7))]);
        assert_eq!(no_caminho("/contatos/{id}?rev=1", &g), "/contatos/7?rev=1");
        assert_eq!(
            trocar(&json!({"a": ["$id", "$x"]}), &g),
            json!({"a": [7, "$x"]})
        );
    }
}
