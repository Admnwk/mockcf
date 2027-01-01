// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Executor do contrato: le os cenarios de `contrato/casos` e confere uma implementacao por HTTP. Nao sabe em que linguagem
//! ela foi escrita. O formato dos cenarios esta' em `contrato/LEIAME.md`.

mod descricao;

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::time::Duration;

use serde::Deserialize;
use serde_json::{Value, json};
use thiserror::Error;
use ureq::Agent;
use ureq::http::{HeaderMap, Request};

pub use descricao::Descricao;

#[derive(Debug, Error)]
pub enum FalhaContrato {
    #[error("nao consegui ler o cenario {arquivo}: {causa}")]
    Cenario { arquivo: String, causa: String },
    #[error("nao consegui ler a descricao das respostas em {arquivo}: {causa}")]
    Descricao { arquivo: String, causa: String },
    #[error("o endereco precisa ser como http://127.0.0.1:8641, veio {0}")]
    Endereco(String),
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
    /// Ponteiro JSON (RFC 6901) e o valor esperado ali. De um PDF se confere `paginas` (quantas), `texto` (o de cada uma) e
    /// `tudo` (o texto delas em seguida).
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
            let cenario: Cenario =
                serde_json::from_str(&texto).map_err(|e| falha(a, e.to_string()))?;
            if cenario.passos.is_empty() {
                return Err(falha(a, "cenario sem passo nenhum".to_owned()));
            }
            Ok(cenario)
        })
        .collect()
}

/// O que toda resposta traz, a de erro tambem.
const CABECALHOS: [(&str, &str); 6] = [
    ("x-content-type-options", "nosniff"),
    ("x-frame-options", "DENY"),
    ("referrer-policy", "no-referrer"),
    ("cross-origin-opener-policy", "same-origin"),
    ("cross-origin-resource-policy", "same-origin"),
    ("cache-control", "no-store"),
];

/// Pedaco de mensagem de dentro (banco, linguagem, caminho de arquivo), que nao diz nada a quem usa e ensina quem ataca. A
/// lista nao tem como ser completa: o texto cru que escapa dela quase nunca e' uma frase, e `e_frase` o reprova.
const DE_DENTRO: [&str; 10] = [
    "sql",
    "constraint",
    "no such",
    "panic",
    "exception",
    "traceback",
    "expected",
    ".rs:",
    ".blood:",
    ":\\",
];

type Guardado = BTreeMap<String, Value>;

/// Roda os cenarios contra um servidor e lembra os numeros que ele ja' deu aos pedidos, de um cenario para o outro.
#[derive(Debug)]
pub struct Executor {
    agente: Agent,
    base: String,
    porta: u16,
    descricao: Descricao,
    numeros: BTreeSet<String>,
}

impl Executor {
    /// `base` e' o endereco do servidor, como `http://127.0.0.1:8641`.
    pub fn novo(base: &str, descricao: Descricao) -> Result<Self, FalhaContrato> {
        let base = base.trim_end_matches('/');
        let porta = base
            .strip_prefix("http://")
            .and_then(|b| b.split_once(':'))
            .and_then(|(_, p)| p.parse().ok())
            .ok_or_else(|| FalhaContrato::Endereco(base.to_owned()))?;
        // sem intermediario e sem seguir desvio: quem responde e' o proprio servidor, na primeira resposta
        let agente = Agent::config_builder()
            .http_status_as_error(false)
            .proxy(None)
            .max_redirects(0)
            .timeout_global(Some(Duration::from_secs(15)))
            .build()
            .into();
        Ok(Self {
            agente,
            base: base.to_owned(),
            porta,
            descricao,
            numeros: BTreeSet::new(),
        })
    }

    /// Para no primeiro passo que nao confere.
    pub fn rodar(&mut self, cenario: &Cenario) -> Result<(), FalhaContrato> {
        let mut guardado = Guardado::from([
            ("base".to_owned(), json!(self.base)),
            ("porta".to_owned(), json!(self.porta.to_string())),
        ]);
        for passo in &cenario.passos {
            um_passo(
                &self.agente,
                &self.base,
                &self.descricao,
                passo,
                &mut guardado,
            )
            .and_then(|numero| self.numero_novo(numero))
            .map_err(|causa| FalhaContrato::Passo {
                cenario: cenario.nome.clone(),
                passo: passo.faz.clone(),
                causa,
            })?;
        }
        Ok(())
    }

    /// Com o numero repetido, o erro da tela nao leva a um pedido so' no registro.
    fn numero_novo(&mut self, numero: String) -> Result<(), String> {
        if self.numeros.contains(&numero) {
            return Err(format!("o x-request-id {numero} ja' foi de outro pedido"));
        }
        self.numeros.insert(numero);
        Ok(())
    }
}

/// Devolve o numero que o servidor deu ao pedido.
fn um_passo(
    agente: &Agent,
    base: &str,
    descricao: &Descricao,
    passo: &Passo,
    guardado: &mut Guardado,
) -> Result<String, String> {
    let (metodo, caminho) = passo
        .pede
        .split_once(' ')
        .ok_or("`pede` precisa de metodo e caminho")?;
    let caminho = format!("/api/v1{}", no_texto(caminho, guardado)?);
    let mut pedido = Request::builder()
        .method(metodo)
        .uri(format!("{base}{caminho}"));
    for (nome, valor) in &passo.cabecalhos {
        pedido = pedido.header(nome, no_texto(valor, guardado)?);
    }
    let resposta = match &passo.corpo {
        Some(corpo) => {
            if !passo.cabecalhos.contains_key("content-type") {
                pedido = pedido.header("content-type", "application/json");
            }
            // texto puro vai como esta', para dar para mandar um JSON quebrado
            let texto = match trocar(corpo, guardado)? {
                Value::String(s) => s,
                v => v.to_string(),
            };
            agente.run(pedido.body(texto).map_err(|e| e.to_string())?)
        }
        None => agente.run(pedido.body(()).map_err(|e| e.to_string())?),
    };
    let mut resposta = resposta.map_err(|e| format!("sem resposta: {e}"))?;
    let status = resposta.status().as_u16();
    let bytes = resposta
        .body_mut()
        .read_to_vec()
        .map_err(|e| format!("corpo ilegivel: {e}"))?;
    if status != passo.status {
        return Err(format!(
            "esperava {}, veio {status}: {}",
            passo.status,
            String::from_utf8_lossy(&bytes)
        ));
    }
    let tipo = tipo_do_corpo(resposta.headers(), &bytes)?;
    let corpo = match tipo {
        None => Value::Null,
        Some(PDF) => ler_pdf(&bytes)?,
        Some(_) => serde_json::from_slice(&bytes).map_err(|e| {
            format!(
                "a resposta nao e' JSON ({e}): {}",
                String::from_utf8_lossy(&bytes)
            )
        })?,
    };
    let numero = toda_resposta(resposta.headers(), &corpo)?.to_owned();
    let sem_consulta = caminho.split_once('?').map_or(caminho.as_str(), |(c, _)| c);
    descricao.conferir(metodo, sem_consulta, status, tipo, &corpo)?;
    for (ponteiro, esperado) in &passo.confere {
        conferir(
            ponteiro,
            &trocar(esperado, guardado)?,
            corpo.pointer(ponteiro),
        )?;
    }
    for (nome, esperado) in &passo.confere_cabecalhos {
        let veio = cabecalho(resposta.headers(), nome).map(|v| json!(v));
        conferir(nome, esperado, veio.as_ref())?;
    }
    for (nome, ponteiro) in &passo.guarda {
        let valor = corpo
            .pointer(ponteiro)
            .ok_or_else(|| format!("nada em `{ponteiro}` para guardar"))?;
        guardado.insert(nome.clone(), valor.clone());
    }
    Ok(numero)
}

const JSON: &str = "application/json";
const PDF: &str = "application/pdf";

/// `None`: a resposta veio sem corpo.
fn tipo_do_corpo(cabecalhos: &HeaderMap, bytes: &[u8]) -> Result<Option<&'static str>, String> {
    if bytes.is_empty() {
        return Ok(None);
    }
    let veio = cabecalho(cabecalhos, "content-type");
    let puro = veio.and_then(|t| t.split(';').next()).map(str::trim);
    [JSON, PDF]
        .into_iter()
        .find(|t| puro.is_some_and(|p| p.eq_ignore_ascii_case(t)))
        .map(Some)
        .ok_or_else(|| format!("o corpo veio como {veio:?}, nao {JSON} nem {PDF}"))
}

/// Quantas paginas e o texto de cada uma, com um espaco so' entre as palavras: cada gerador separa as celulas a seu modo.
fn ler_pdf(bytes: &[u8]) -> Result<Value, String> {
    let doc = lopdf::Document::load_mem(bytes).map_err(|e| format!("o PDF nao abre: {e}"))?;
    let paginas: Vec<u32> = doc.get_pages().into_keys().collect();
    let texto = paginas
        .iter()
        .map(|n| {
            doc.extract_text(&[*n])
                .map(|t| t.split_whitespace().collect::<Vec<_>>().join(" "))
                .map_err(|e| format!("a pagina {n} do PDF nao se le: {e}"))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let tudo = texto.join(" ");
    Ok(json!({ "paginas": paginas.len(), "texto": texto, "tudo": tudo }))
}

fn cabecalho<'a>(cabecalhos: &'a HeaderMap, nome: &str) -> Option<&'a str> {
    cabecalhos.get(nome).and_then(|v| v.to_str().ok())
}

/// O que vale para toda resposta, sem o cenario precisar pedir. Devolve o numero do pedido.
fn toda_resposta<'a>(cabecalhos: &'a HeaderMap, corpo: &Value) -> Result<&'a str, String> {
    for (nome, quer) in CABECALHOS {
        conferir(
            nome,
            &json!(quer),
            cabecalho(cabecalhos, nome).map(|v| json!(v)).as_ref(),
        )?;
    }
    let politica = cabecalho(cabecalhos, "content-security-policy");
    if !politica.is_some_and(|p| p.contains("frame-ancestors 'none'")) {
        return Err(format!(
            "content-security-policy sem frame-ancestors 'none': {politica:?}"
        ));
    }
    let numero = cabecalho(cabecalhos, "x-request-id")
        .filter(|n| !n.is_empty())
        .ok_or("resposta sem x-request-id")?;
    let Some(erro) = corpo.get("erro") else {
        return Ok(numero);
    };
    if erro["id"] != numero {
        return Err(format!(
            "o erro diz o numero {}, e o x-request-id diz {numero}",
            erro["id"]
        ));
    }
    let mensagem = &erro["mensagem"];
    let serve = mensagem.as_str().is_some_and(|m| {
        let baixa = m.to_lowercase();
        e_frase(m) && !DE_DENTRO.iter().any(|d| baixa.contains(d))
    });
    if serve {
        Ok(numero)
    } else {
        Err(format!("mensagem que nao serve para a pessoa: {mensagem}"))
    }
}

/// Comeca com maiuscula ou numero e termina com ponto.
fn e_frase(m: &str) -> bool {
    m.starts_with(|c: char| c.is_uppercase() || c.is_ascii_digit()) && m.ends_with('.')
}

/// `{id}` no caminho ou num cabecalho vira o valor guardado.
fn no_texto(texto: &str, guardado: &Guardado) -> Result<String, String> {
    let texto = guardado.iter().fold(texto.to_owned(), |c, (nome, v)| {
        let valor = v.as_str().map_or_else(|| v.to_string(), str::to_owned);
        c.replace(&format!("{{{nome}}}"), &valor)
    });
    if texto.contains(['{', '}']) {
        return Err(format!("nenhum passo guardou o que `{texto}` usa"));
    }
    Ok(texto)
}

/// `"$id"` num valor vira o valor guardado, com o tipo dele; `{"$repete": ["a", 3]}` vira `"aaa"`.
fn trocar(v: &Value, guardado: &Guardado) -> Result<Value, String> {
    Ok(match v {
        Value::String(s) => match s.strip_prefix('$') {
            Some(nome) => guardado
                .get(nome)
                .ok_or_else(|| format!("nenhum passo guardou `{s}`"))?
                .clone(),
            None => v.clone(),
        },
        Value::Array(a) => a
            .iter()
            .map(|x| trocar(x, guardado))
            .collect::<Result<_, _>>()?,
        Value::Object(o) => match o.get("$repete") {
            Some(r) => json!(
                repetir(r)
                    .filter(|_| o.len() == 1)
                    .ok_or_else(|| format!("$repete malfeito: {v}"))?
            ),
            None => o
                .iter()
                .map(|(k, x)| Ok((k.clone(), trocar(x, guardado)?)))
                .collect::<Result<_, String>>()?,
        },
        _ => v.clone(),
    })
}

fn repetir(r: &Value) -> Option<String> {
    let [texto, vezes] = r.as_array()?.as_slice() else {
        return None;
    };
    let vezes = usize::try_from(vezes.as_u64()?).ok()?;
    Some(texto.as_str()?.repeat(vezes))
}

fn conferir(onde: &str, esperado: &Value, veio: Option<&Value>) -> Result<(), String> {
    let regras = esperado
        .as_object()
        .filter(|o| o.keys().any(|k| k.starts_with('$')));
    let certo = match regras {
        None => veio == Some(esperado),
        // todas as regras do valor, nao so' a primeira
        Some(regras) => {
            let mut todas = true;
            for (k, quer) in regras {
                todas &= regra(k, quer, veio)?;
            }
            todas
        }
    };
    if certo {
        Ok(())
    } else {
        let veio = veio.map_or_else(|| "nada".to_owned(), Value::to_string);
        Err(format!("em `{onde}` esperava {esperado}, veio {veio}"))
    }
}

/// Uma lista de textos, com pelo menos um, e nenhum vazio: o vazio esta' em todo lugar.
fn textos(v: &Value) -> Option<Vec<&str>> {
    let lista: Option<Vec<&str>> = v.as_array()?.iter().map(Value::as_str).collect();
    lista.filter(|l| !l.is_empty() && l.iter().all(|t| !t.is_empty()))
}

/// Uma regra no lugar do valor. `Err`: o cenario esta' malfeito, e nao a resposta.
fn regra(nome: &str, quer: &Value, veio: Option<&Value>) -> Result<bool, String> {
    let malfeita = || format!("regra malfeita no cenario: {nome} {quer}");
    Ok(match nome {
        "$existe" => veio.is_some() == quer.as_bool().ok_or_else(malfeita)?,
        "$contem" => {
            let quer = quer.as_str().ok_or_else(malfeita)?;
            veio.and_then(Value::as_str)
                .is_some_and(|v| v.contains(quer))
        }
        "$em_ordem" => {
            let quer = textos(quer).ok_or_else(malfeita)?;
            let resto = quer.iter().try_fold(veio.and_then(Value::as_str), |v, q| {
                Some(v?.split_once(q).map(|(_, depois)| depois))
            });
            resto.flatten().is_some()
        }
        "$nenhum" => {
            let quer = textos(quer).ok_or_else(malfeita)?;
            veio.and_then(Value::as_str)
                .is_some_and(|v| !quer.iter().any(|q| v.contains(q)))
        }
        "$tamanho" => {
            let quer = quer.as_u64().ok_or_else(malfeita)?;
            veio.and_then(Value::as_array)
                .is_some_and(|a| a.len() as u64 == quer)
        }
        "$minimo" => {
            let quer = quer.as_i64().ok_or_else(malfeita)?;
            veio.and_then(Value::as_i64).is_some_and(|v| v >= quer)
        }
        _ => return Err(format!("regra desconhecida no cenario: {nome}")),
    })
}

#[cfg(test)]
mod testes {
    use std::io::{Read as _, Write as _};
    use std::net::TcpListener;

    use super::*;

    #[test]
    fn a_conferencia_reprova_o_que_difere() {
        let v = json!(["a", "b"]);
        assert!(conferir("x", &json!({"$tamanho": 2}), Some(&v)).is_ok());
        assert!(conferir("x", &json!({"$tamanho": 3}), Some(&v)).is_err());
        assert!(conferir("x", &json!({"$contem": "b"}), Some(&json!("abc"))).is_ok());
        assert!(conferir("x", &json!({"$contem": "z"}), Some(&json!("abc"))).is_err());
        for (certo, lista) in [
            (true, json!(["a", "c"])),
            (false, json!(["c", "a"])),
            (false, json!(["a", "z"])),
            (false, json!([])),
            (false, json!(["a", ""])),
            (false, json!("a")),
        ] {
            let r = conferir("x", &json!({"$em_ordem": lista}), Some(&json!("abc")));
            assert_eq!(r.is_ok(), certo, "{lista}");
        }
        assert!(conferir("x", &json!({"$nenhum": ["y", "z"]}), Some(&json!("abc"))).is_ok());
        assert!(conferir("x", &json!({"$nenhum": ["y", "b"]}), Some(&json!("abc"))).is_err());
        assert!(conferir("x", &json!({"$nenhum": ["y"]}), None).is_err());
        assert!(conferir("x", &json!({"$existe": false}), None).is_ok());
        assert!(conferir("x", &json!({"$existe": false}), Some(&v)).is_err());
        assert!(conferir("x", &json!({"$minimo": 2}), Some(&json!(1))).is_err());
        assert!(conferir("x", &json!(1), None).is_err());
        assert!(conferir("x", &json!(1), Some(&json!("1"))).is_err());
        assert!(conferir("x", &json!({"$errada": 1}), Some(&v)).is_err());
        assert!(conferir("x", &json!({"$tamanho": "2"}), Some(&v)).is_err());
        // as duas regras do valor contam
        let entre = json!({"$existe": true, "$minimo": 5});
        assert!(conferir("x", &entre, Some(&json!(5))).is_ok());
        assert!(conferir("x", &entre, Some(&json!(4))).is_err());
    }

    #[test]
    fn troca_pelo_valor_guardado() {
        let g = Guardado::from([("id".to_owned(), json!(7))]);
        assert_eq!(
            no_texto("/contatos/{id}?rev=1", &g).unwrap(),
            "/contatos/7?rev=1"
        );
        assert!(no_texto("/contatos/{outro}", &g).is_err());
        assert_eq!(
            trocar(&json!({"a": ["$id", {"$repete": ["ab", 2]}]}), &g).unwrap(),
            json!({"a": [7, "abab"]})
        );
        assert!(trocar(&json!(["$x"]), &g).is_err());
        for malfeito in [
            json!({"$repete": "a"}),
            json!({"$repete": ["a", 2, 3]}),
            json!({"$repete": ["a", 2], "$minimo": 9}),
        ] {
            assert!(trocar(&malfeito, &g).is_err(), "{malfeito}");
        }
    }

    fn resposta(trocas: &[(&'static str, &str)], corpo: &Value) -> Result<(), String> {
        let mut c = HeaderMap::new();
        for (nome, valor) in CABECALHOS.into_iter().chain([
            ("content-security-policy", "frame-ancestors 'none'"),
            ("x-request-id", "a1"),
            ("content-type", "application/json"),
        ]) {
            c.insert(nome, valor.parse().unwrap());
        }
        for (nome, valor) in trocas {
            c.insert(*nome, valor.parse().unwrap());
        }
        tipo_do_corpo(&c, corpo.to_string().as_bytes())?;
        toda_resposta(&c, corpo).map(|numero| assert_eq!(numero, "a1"))
    }

    #[test]
    fn o_que_vale_para_toda_resposta() {
        let erro = |id: &str, mensagem: &str| json!({"erro": {"id": id, "mensagem": mensagem}});
        let bom = erro("a1", "O nome é curto.");
        assert_eq!(resposta(&[], &bom), Ok(()));
        assert_eq!(resposta(&[], &json!([])), Ok(()));
        let utf8 = ("content-type", "application/json; charset=utf-8");
        assert_eq!(resposta(&[utf8], &bom), Ok(()));
        assert!(ler_pdf(b"%PDF-1.7 nada").is_err());
        for troca in [
            ("content-type", "text/plain"),
            ("x-content-type-options", ""),
            ("cache-control", "public"),
            ("content-security-policy", "default-src 'none'"),
            ("x-request-id", ""),
            ("x-request-id", "b2"),
        ] {
            assert!(resposta(&[troca], &bom).is_err(), "{troca:?}");
        }
        for ruim in [
            "",
            "  ",
            "UNIQUE constraint failed",
            "UNIQUE constraint failed.",
            "database is locked",
            "disk I/O error",
            "Acesso negado. (os error 5)",
            "/var/lib/x/t.db",
            "Nao abriu :\\dados\\x.",
        ] {
            assert!(resposta(&[], &erro("a1", ruim)).is_err(), "{ruim:?}");
        }
    }

    fn executor(base: &str) -> Result<Executor, FalhaContrato> {
        let pasta = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../contrato"));
        Executor::novo(base, Descricao::ler(&pasta.join("openapi.json")).unwrap())
    }

    #[test]
    fn endereco_sem_porta_e_recusado() {
        assert!(executor("http://127.0.0.1:8641/").is_ok());
        for ruim in [
            "http://localhost",
            "127.0.0.1:8641",
            "https://127.0.0.1:8641",
            "http://127.0.0.1:x",
        ] {
            assert!(executor(ruim).is_err(), "{ruim}");
        }
    }

    /// Um servidor que responde sempre o mesmo erro 404, com o codigo e os numeros dados, um por pedido.
    fn servidor(codigo: &'static str, numeros: &'static [&'static str]) -> String {
        let ouvinte = TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}", ouvinte.local_addr().unwrap());
        std::thread::spawn(move || {
            for numero in numeros {
                let (mut c, _) = ouvinte.accept().unwrap();
                let mut lido = Vec::new();
                while !lido.ends_with(b"\r\n\r\n") {
                    let mut b = [0];
                    c.read_exact(&mut b).unwrap();
                    lido.push(b[0]);
                }
                let erro =
                    json!({"codigo": codigo, "mensagem": "Nada.", "campo": null, "id": numero});
                let corpo = json!({ "erro": erro }).to_string();
                let mut r = format!(
                    "HTTP/1.1 404 Not Found\r\nconnection: close\r\ncontent-length: {}\r\n",
                    corpo.len()
                );
                for (nome, valor) in CABECALHOS.into_iter().chain([
                    ("content-type", "application/json"),
                    ("content-security-policy", "frame-ancestors 'none'"),
                    ("x-request-id", numero),
                ]) {
                    r += &format!("{nome}: {valor}\r\n");
                }
                write!(c, "{r}\r\n{corpo}").unwrap();
            }
        });
        base
    }

    fn cenario(passos: usize) -> Cenario {
        let passo = json!({"faz": "pede", "pede": "GET /nada", "status": 404});
        serde_json::from_value(json!({"nome": "nada", "passos": vec![passo; passos]})).unwrap()
    }

    #[test]
    fn codigo_de_erro_fora_da_lista_e_recusado() {
        let mut e = executor(&servidor("nao_encontrado", &["a1"])).unwrap();
        e.rodar(&cenario(1)).unwrap();
        let mut e = executor(&servidor("inventado", &["a1"])).unwrap();
        assert!(e.rodar(&cenario(1)).is_err());
    }

    #[test]
    fn numero_de_pedido_repetido_e_recusado_tambem_entre_cenarios() {
        let repetido = |r: Result<(), FalhaContrato>| {
            r.is_err_and(|e| e.to_string().contains("ja' foi de outro pedido"))
        };
        let mut e = executor(&servidor("nao_encontrado", &["a1", "a2", "a1"])).unwrap();
        e.rodar(&cenario(2)).unwrap();
        assert!(repetido(e.rodar(&cenario(1))));
        let mut e = executor(&servidor("nao_encontrado", &["a1", "a1"])).unwrap();
        assert!(repetido(e.rodar(&cenario(2))));
    }

    #[test]
    fn cenario_sem_passo_e_recusado() {
        let pasta = tempfile::tempdir().unwrap();
        let arquivo = pasta.path().join("a.json");
        std::fs::write(&arquivo, r#"{"nome": "nada", "passos": []}"#).unwrap();
        assert!(carregar(pasta.path()).is_err());
    }
}
