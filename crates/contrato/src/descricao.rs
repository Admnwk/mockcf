// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! O corpo de cada resposta contra o `openapi.json`: nem campo a mais, nem campo a menos, nem tipo trocado.

use std::path::Path;

use serde_json::Value;

use crate::FalhaContrato;

const ENVELOPE: &str = "#/components/schemas/Envelope";

/// O `openapi.json`, na parte que descreve as respostas.
#[derive(Debug, Clone)]
pub struct Descricao(Value);

impl Descricao {
    pub fn ler(arquivo: &Path) -> Result<Self, FalhaContrato> {
        let falha = |causa: String| FalhaContrato::Descricao {
            arquivo: arquivo.display().to_string(),
            causa,
        };
        let texto = std::fs::read_to_string(arquivo).map_err(|e| falha(e.to_string()))?;
        let doc: Value = serde_json::from_str(&texto).map_err(|e| falha(e.to_string()))?;
        if doc["paths"].as_object().is_none_or(|p| p.is_empty()) {
            return Err(falha("nenhuma rota descrita".to_owned()));
        }
        Ok(Self(doc))
    }

    /// `caminho` inteiro, sem a consulta. Todo erro tem o mesmo corpo, ate' o de uma rota que nao existe.
    pub(crate) fn conferir(
        &self,
        metodo: &str,
        caminho: &str,
        status: u16,
        tipo: Option<&str>,
        corpo: &Value,
    ) -> Result<(), String> {
        if status >= 400 {
            if tipo.is_some_and(|t| t != crate::JSON) {
                return Err(format!("o erro veio como {tipo:?}, nao {}", crate::JSON));
            }
            return self.corpo(&serde_json::json!({ "$ref": ENVELOPE }), corpo);
        }
        let resposta = self
            .rota(caminho)
            .and_then(|r| r.get(metodo.to_lowercase()))
            .and_then(|m| m["responses"].get(status.to_string()))
            .ok_or_else(|| format!("{metodo} {caminho} com {status} nao esta' no openapi.json"))?;
        let conteudo = resposta.get("content").and_then(Value::as_object);
        match (conteudo, tipo) {
            (None, None) => Ok(()),
            (None, Some(_)) => Err(format!("esta resposta nao tem corpo, veio {corpo}")),
            (Some(c), Some(tipo)) if c.contains_key(tipo) => match &c[tipo]["schema"] {
                // o que ha' dentro de um arquivo e' o cenario que confere
                _ if tipo != crate::JSON => Ok(()),
                esquema => self.corpo(esquema, corpo),
            },
            (Some(c), _) => Err(format!(
                "o corpo veio como {tipo:?}, e o openapi.json diz {:?}",
                c.keys().collect::<Vec<_>>()
            )),
        }
    }

    fn rota(&self, caminho: &str) -> Option<&Value> {
        let pedido: Vec<_> = caminho.split('/').collect();
        self.0["paths"].as_object()?.iter().find_map(|(molde, r)| {
            let molde: Vec<_> = molde.split('/').collect();
            let casa = molde.len() == pedido.len()
                && molde
                    .iter()
                    .zip(&pedido)
                    .all(|(m, p)| m == p || (m.starts_with('{') && !p.is_empty()));
            casa.then_some(r)
        })
    }

    fn corpo(&self, esquema: &Value, veio: &Value) -> Result<(), String> {
        self.conhecido(esquema, &mut Vec::new())?;
        self.valor("", esquema, veio)
    }

    /// Todas as regras do esquema sao das que `valor` confere? Fora do caminho da resposta tambem: dentro de um `oneOf`, a
    /// regra desconhecida pareceria so' um ramo que nao casou.
    fn conhecido(&self, esquema: &Value, vistos: &mut Vec<String>) -> Result<(), String> {
        let regras = esquema
            .as_object()
            .ok_or_else(|| format!("esquema que nao e' objeto: {esquema}"))?;
        for (regra, quer) in regras {
            match regra.as_str() {
                "$ref" => {
                    let (nome, alvo) = self.alvo(quer)?;
                    if !vistos.iter().any(|v| v == nome) {
                        vistos.push(nome.to_owned());
                        self.conhecido(alvo, vistos)?;
                    }
                }
                "items" => self.conhecido(quer, vistos)?,
                "oneOf" => {
                    for e in quer.as_array().into_iter().flatten() {
                        self.conhecido(e, vistos)?;
                    }
                }
                "properties" => {
                    for e in quer.as_object().into_iter().flat_map(|o| o.values()) {
                        self.conhecido(e, vistos)?;
                    }
                }
                // campo solto ja' e' recusado; um mapa de nomes livres pediria outra conta
                "additionalProperties" if *quer == Value::Bool(false) => {}
                "type" | "enum" | "minimum" | "required" | "description" | "format" => {}
                _ => {
                    return Err(format!(
                        "nao sei conferir `{regra}: {quer}` do openapi.json"
                    ));
                }
            }
        }
        Ok(())
    }

    fn alvo<'a>(&'a self, r: &'a Value) -> Result<(&'a str, &'a Value), String> {
        r.as_str()
            .and_then(|nome| Some((nome, self.0.pointer(nome.trim_start_matches('#'))?)))
            .ok_or_else(|| format!("{r} nao existe no openapi.json"))
    }

    fn valor(&self, onde: &str, esquema: &Value, veio: &Value) -> Result<(), String> {
        let lugar = if onde.is_empty() { "a resposta" } else { onde };
        let regras = esquema
            .as_object()
            .ok_or_else(|| format!("{lugar}: esquema que nao e' objeto"))?;
        for (regra, quer) in regras {
            let certo = match regra.as_str() {
                "$ref" => {
                    self.valor(onde, self.alvo(quer)?.1, veio)?;
                    true
                }
                "type" => match quer {
                    Value::Array(tipos) => tipos.iter().any(|t| e_do_tipo(t, veio)),
                    t => e_do_tipo(t, veio),
                },
                "enum" => quer.as_array().is_some_and(|v| v.contains(veio)),
                "oneOf" => {
                    let casam = quer.as_array().map_or(0, |v| {
                        v.iter()
                            .filter(|e| self.valor(onde, e, veio).is_ok())
                            .count()
                    });
                    casam == 1
                }
                "minimum" => match (veio.as_i64(), quer.as_i64()) {
                    (Some(v), Some(q)) => v >= q,
                    // `null` passou pelo `type`; numero que nao cabe em i64 nao passa
                    (None, Some(_)) => !veio.is_number(),
                    _ => false,
                },
                "items" => {
                    for (i, item) in veio.as_array().into_iter().flatten().enumerate() {
                        self.valor(&format!("{onde}/{i}"), quer, item)?;
                    }
                    true
                }
                "properties" => {
                    self.campos(onde, quer, veio)?;
                    true
                }
                // `properties` ja' pede todos os campos e recusa os outros; o resto e' explicacao. Regra nova parou em
                // `conhecido`
                _ => true,
            };
            if !certo {
                return Err(format!("{lugar}: esperava {regra} {quer}, veio {veio}"));
            }
        }
        Ok(())
    }

    /// Campo que pode ser `null` tambem tem de vir: quem le' nao adivinha se ele e' vazio ou se foi esquecido.
    fn campos(&self, onde: &str, descritos: &Value, veio: &Value) -> Result<(), String> {
        let (Some(descritos), Some(veio)) = (descritos.as_object(), veio.as_object()) else {
            return Ok(());
        };
        if let Some(sobra) = veio.keys().find(|k| !descritos.contains_key(*k)) {
            return Err(format!("campo que o openapi.json nao tem: {onde}/{sobra}"));
        }
        for (nome, esquema) in descritos {
            let valor = veio
                .get(nome)
                .ok_or_else(|| format!("faltou o campo {onde}/{nome}"))?;
            self.valor(&format!("{onde}/{nome}"), esquema, valor)?;
        }
        Ok(())
    }
}

fn e_do_tipo(tipo: &Value, v: &Value) -> bool {
    match tipo.as_str() {
        Some("object") => v.is_object(),
        Some("array") => v.is_array(),
        Some("string") => v.is_string(),
        Some("boolean") => v.is_boolean(),
        Some("integer") => v.is_i64(),
        Some("null") => v.is_null(),
        _ => false,
    }
}

#[cfg(test)]
mod testes {
    use serde_json::json;

    use super::*;

    const J: Option<&str> = Some(crate::JSON);

    fn descricao() -> Descricao {
        Descricao(json!({
            "paths": {"/api/v1/x/{id}": {
                "get": {"responses": {"200": {"content": {"application/json": {"schema": {
                    "type": "object", "required": ["id"], "properties": {
                        "id": {"type": "integer", "minimum": 1},
                        "cor": {"oneOf": [{"type": "null"}, {"type": "string", "enum": ["ok", "ruim"]}]},
                        "itens": {"type": "array", "items": {"type": ["string", "null"]}}
                    }
                }}}}}},
                "post": {"responses": {"200": {"content": {"application/pdf": {"schema": {"type": "string"}}}}}},
                "delete": {"responses": {"204": {"description": ""}}},
                "put": {"responses": {"200": {"content": {"application/json": {"schema": {"pattern": "a"}}}}}}
            }},
            "components": {"schemas": {"Envelope": {"type": "object", "properties": {"erro": {"type": "string"}}}}}
        }))
    }

    #[test]
    fn a_resposta_tem_de_ser_a_descrita() {
        let d = descricao();
        let get = |v: Value| d.conferir("GET", "/api/v1/x/7", 200, J, &v);
        let certo = json!({"id": 1, "cor": null, "itens": ["a", null]});
        assert_eq!(get(certo.clone()), Ok(()));
        for (ponteiro, ruim) in [
            ("/id", json!("1")),
            ("/id", json!(0)),
            ("/id", json!(1.5)),
            ("/cor", json!("rosa")),
            ("/itens", json!([1])),
            ("/itens", json!({})),
        ] {
            let mut v = certo.clone();
            *v.pointer_mut(ponteiro).unwrap() = ruim;
            assert!(get(v.clone()).is_err(), "{v}");
        }
        let mut sobra = certo.clone();
        sobra["z"] = json!(1);
        assert!(get(sobra).unwrap_err().contains("/z"));
        assert!(
            get(json!({"id": 1, "itens": []}))
                .unwrap_err()
                .contains("/cor")
        );
        assert!(get(Value::Null).is_err());
        assert!(get(json!([])).is_err());
    }

    #[test]
    fn status_rota_e_regra_que_nao_estao_na_descricao() {
        let d = descricao();
        let x = "/api/v1/x/7";
        assert!(d.conferir("GET", x, 201, J, &json!({})).is_err());
        assert!(d.conferir("PATCH", x, 200, J, &json!({})).is_err());
        assert!(
            d.conferir("GET", "/api/v1/y/7", 200, J, &json!({}))
                .is_err()
        );
        assert!(d.conferir("GET", "/api/v1/x/", 200, J, &json!({})).is_err());
        assert_eq!(d.conferir("DELETE", x, 204, None, &Value::Null), Ok(()));
        assert!(d.conferir("DELETE", x, 204, J, &json!({})).is_err());
        // o arquivo so' serve onde a descricao diz que vem um arquivo, e nunca num erro
        let pdf = Some(crate::PDF);
        assert_eq!(d.conferir("POST", x, 200, pdf, &json!({})), Ok(()));
        assert!(d.conferir("POST", x, 200, J, &json!({})).is_err());
        assert!(d.conferir("POST", x, 200, None, &Value::Null).is_err());
        assert!(d.conferir("GET", x, 200, pdf, &json!({"id": 1})).is_err());
        assert!(
            d.conferir("POST", x, 404, pdf, &json!({"erro": "a"}))
                .is_err()
        );
        // regra nova no openapi.json nao passa calada
        assert!(d.conferir("PUT", x, 200, J, &json!("a")).is_err());
        for esquema in [
            json!({"type": "object", "additionalProperties": {"type": "string"}}),
            json!({"oneOf": [{"type": "null"}, {"pattern": "a"}]}),
            json!({"oneOf": [{"type": "null"}, {"$ref": "#/nada"}]}),
        ] {
            assert!(d.corpo(&esquema, &json!({"a": 1})).is_err(), "{esquema}");
            assert!(d.corpo(&esquema, &Value::Null).is_err(), "{esquema}");
        }
        // todo erro tem o mesmo corpo, com rota ou sem
        assert_eq!(
            d.conferir("GET", "/nada", 404, J, &json!({"erro": "a"})),
            Ok(())
        );
        assert!(
            d.conferir("GET", x, 404, J, &json!({"error": "a"}))
                .is_err()
        );
    }
}
