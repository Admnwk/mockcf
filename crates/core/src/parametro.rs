// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Parametros do sistema. O catalogo (o que existe, o padrao, a explicacao) mora no codigo; o banco guarda so' o valor.

use serde::{Deserialize, Serialize};
use sqlx::SqliteConnection;

use crate::{Banco, Erro, Resultado, pagina, texto};

const EMPRESA: &str = "empresa_nome";
const POR_PAGINA: &str = "por_pagina";
const MASCARA: &str = "mascara_telefone";
const TEMA: &str = "tema_padrao";
const COPIA: &str = "copia_diaria";
const COPIAS: &str = "copias_guardadas";
const SIM: &str = "sim";
const NAO: &str = "nao";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
#[serde(rename_all = "snake_case")]
pub enum Tipo {
    Texto,
    /// Um dos valores de `opcoes`.
    Opcao,
    /// `sim` ou `nao`.
    Liga,
}

struct Verbete {
    chave: &'static str,
    guia: &'static str,
    titulo: &'static str,
    explicacao: &'static str,
    tipo: Tipo,
    /// O tamanho maximo do texto livre.
    maximo: Option<usize>,
    opcoes: &'static [(&'static str, &'static str)],
    padrao: &'static str,
}

const CATALOGO: &[Verbete] = &[
    Verbete {
        chave: EMPRESA,
        guia: "Empresa",
        titulo: "Nome da empresa",
        explicacao: "Aparece no menu e no título da janela. Em branco, volta para o nome de fábrica.",
        tipo: Tipo::Texto,
        maximo: Some(60),
        opcoes: &[],
        padrao: "Mock CF",
    },
    Verbete {
        chave: POR_PAGINA,
        guia: "Cadastro",
        titulo: "Registros por página",
        explicacao: "Quantas linhas a lista mostra de uma vez.",
        tipo: Tipo::Opcao,
        maximo: None,
        opcoes: &[("10", "10"), ("20", "20"), ("50", "50")],
        padrao: "20",
    },
    Verbete {
        chave: MASCARA,
        guia: "Cadastro",
        titulo: "Máscara de telefone",
        explicacao: "Mostra (11) 90000-0001 em vez de 11900000001. É só apresentação: o banco guarda os dígitos.",
        tipo: Tipo::Liga,
        maximo: None,
        opcoes: &[],
        padrao: SIM,
    },
    Verbete {
        chave: TEMA,
        guia: "Aparência",
        titulo: "Tema padrão",
        explicacao: "O tema de quem abre pela primeira vez. Quem já trocou pelo botão do menu fica com a própria escolha.",
        tipo: Tipo::Opcao,
        maximo: None,
        opcoes: &[("escuro", "Escuro"), ("claro", "Claro")],
        padrao: "escuro",
    },
    Verbete {
        chave: COPIA,
        guia: "Cópia do banco",
        titulo: "Cópia diária",
        explicacao: "Uma vez por dia de uso, guarda uma cópia do banco na pasta \"copias\", ao lado dele.",
        tipo: Tipo::Liga,
        maximo: None,
        opcoes: &[],
        padrao: SIM,
    },
    Verbete {
        chave: COPIAS,
        guia: "Cópia do banco",
        titulo: "Cópias guardadas",
        explicacao: "De quantos dias ficam as cópias. Quando entra uma nova, a mais velha que passa da conta é apagada.",
        tipo: Tipo::Opcao,
        maximo: None,
        opcoes: &[("3", "3"), ("7", "7"), ("15", "15"), ("30", "30")],
        padrao: "7",
    },
];

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct Opcao {
    pub valor: String,
    pub rotulo: String,
}

impl Opcao {
    pub(crate) fn nova(valor: &str, rotulo: &str) -> Self {
        Self {
            valor: valor.to_owned(),
            rotulo: rotulo.to_owned(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct Parametro {
    pub chave: String,
    pub guia: String,
    pub titulo: String,
    pub explicacao: String,
    pub tipo: Tipo,
    /// O tamanho maximo, quando o valor e' texto livre.
    pub maximo: Option<usize>,
    pub opcoes: Vec<Opcao>,
    pub padrao: String,
    pub valor: String,
    pub rev: i64,
}

#[derive(Debug, Clone, Deserialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
#[serde(deny_unknown_fields)]
pub struct Mudanca {
    pub chave: String,
    pub valor: String,
    pub rev: i64,
}

impl Verbete {
    /// O valor no formato do banco, ou por que ele nao serve.
    fn conferir(&self, valor: &str) -> Resultado<String> {
        let valor = texto::limpar(valor);
        let serve = match self.tipo {
            Tipo::Texto if valor.is_empty() => return Ok(self.padrao.to_owned()),
            Tipo::Texto => self.maximo.is_none_or(|m| valor.chars().count() <= m),
            Tipo::Opcao => self.opcoes.iter().any(|(v, _)| *v == valor),
            Tipo::Liga => valor == SIM || valor == NAO,
        };
        if serve {
            Ok(valor)
        } else {
            Err(Erro::invalido(
                self.chave,
                "valor_invalido",
                format!("Valor inválido para \"{}\".", self.titulo),
            ))
        }
    }

    /// O valor gravado, se este programa o conhece; senao, o de fabrica. Uma versao mais nova pode ter gravado uma opcao que
    /// aqui nao existe, e isso nao pode parar a lista.
    fn conhecido(&self, gravado: &str) -> String {
        self.conferir(gravado)
            .unwrap_or_else(|_| self.padrao.to_owned())
    }

    /// O valor e a versao, como estao no banco.
    async fn gravado(&self, con: &mut SqliteConnection) -> Resultado<(String, i64)> {
        Ok(
            sqlx::query_as("SELECT valor, rev FROM parametros WHERE chave = ?")
                .bind(self.chave)
                .fetch_one(con)
                .await?,
        )
    }
}

fn verbete(chave: &str) -> Resultado<&'static Verbete> {
    CATALOGO.iter().find(|v| v.chave == chave).ok_or_else(|| {
        Erro::invalido(
            "chave",
            "parametro_desconhecido",
            "Este parâmetro não existe.",
        )
    })
}

/// Cria no banco o que o catalogo tem de novo, com o valor padrao.
pub(crate) async fn garantir(con: &mut SqliteConnection) -> Resultado<()> {
    for v in CATALOGO {
        sqlx::query("INSERT INTO parametros (chave, valor) VALUES (?, ?) ON CONFLICT DO NOTHING")
            .bind(v.chave)
            .bind(v.padrao)
            .execute(&mut *con)
            .await?;
        // avisa uma vez, ao abrir; dai' em diante quem le' usa o de fabrica
        let (valor, _) = v.gravado(con).await?;
        if v.conferir(&valor).is_err() {
            tracing::warn!(
                parametro = v.chave,
                padrao = v.padrao,
                "valor gravado que este programa nao conhece: vale o de fabrica"
            );
        }
    }
    Ok(())
}

async fn ler(con: &mut SqliteConnection, v: &Verbete) -> Resultado<Parametro> {
    let (valor, rev) = v.gravado(con).await?;
    Ok(Parametro {
        chave: v.chave.to_owned(),
        guia: v.guia.to_owned(),
        titulo: v.titulo.to_owned(),
        explicacao: v.explicacao.to_owned(),
        tipo: v.tipo,
        maximo: v.maximo,
        opcoes: v
            .opcoes
            .iter()
            .map(|(valor, rotulo)| Opcao::nova(valor, rotulo))
            .collect(),
        padrao: v.padrao.to_owned(),
        valor: v.conhecido(&valor),
        rev,
    })
}

async fn ler_todos(con: &mut SqliteConnection) -> Resultado<Vec<Parametro>> {
    let mut lista = Vec::with_capacity(CATALOGO.len());
    for v in CATALOGO {
        lista.push(ler(con, v).await?);
    }
    Ok(lista)
}

pub async fn listar(banco: &Banco) -> Resultado<Vec<Parametro>> {
    let mut tx = banco.pool().begin().await?;
    ler_todos(&mut tx).await
}

async fn valor_em(con: &mut SqliteConnection, chave: &str) -> Resultado<String> {
    let v = verbete(chave)?;
    let (gravado, _) = v.gravado(con).await?;
    Ok(v.conhecido(&gravado))
}

async fn valor(banco: &Banco, chave: &str) -> Resultado<String> {
    valor_em(&mut *banco.pool().acquire().await?, chave).await
}

pub(crate) async fn empresa(con: &mut SqliteConnection) -> Resultado<String> {
    valor_em(con, EMPRESA).await
}

pub(crate) async fn mascara_telefone(con: &mut SqliteConnection) -> Resultado<bool> {
    Ok(valor_em(con, MASCARA).await? == SIM)
}

/// O valor de um parametro cujas opcoes sao todas numeros.
async fn numero<N: std::str::FromStr>(banco: &Banco, chave: &'static str) -> Resultado<N> {
    valor(banco, chave).await?.parse().map_err(|_| {
        Erro::invalido(
            chave,
            "valor_invalido",
            "Este parâmetro precisa ser um número.",
        )
    })
}

/// Quantas linhas a lista mostra quando o pedido nao diz.
pub async fn por_pagina(banco: &Banco) -> Resultado<i64> {
    numero(banco, POR_PAGINA).await
}

pub(crate) async fn copia_diaria(banco: &Banco) -> Resultado<bool> {
    Ok(valor(banco, COPIA).await? == SIM)
}

/// `None`: o valor gravado nao e' deste programa. O de fabrica nao serve aqui, porque apagaria copia que a versao mais nova
/// mandou guardar.
pub(crate) async fn copias_guardadas(banco: &Banco) -> Resultado<Option<usize>> {
    let v = verbete(COPIAS)?;
    let (gravado, _) = v.gravado(&mut *banco.pool().acquire().await?).await?;
    Ok(v.conferir(&gravado).ok().and_then(|n| n.parse().ok()))
}

/// Grava tudo ou nada: um valor recusado ou uma versao antiga desfaz os outros.
pub async fn gravar(banco: &Banco, mudancas: &[Mudanca]) -> Resultado<Vec<Parametro>> {
    let mut tx = banco.gravar().await?;
    for m in mudancas {
        let v = verbete(&m.chave)?;
        let valor = v.conferir(&m.valor)?;
        let (gravado, rev) = v.gravado(&mut tx).await?;
        if valor == gravado && pagina::ja_gravado(rev, m.rev) {
            continue;
        }
        if rev != m.rev {
            return Err(Erro::RevAntiga);
        }
        sqlx::query("UPDATE parametros SET valor = ?, rev = rev + 1 WHERE chave = ?")
            .bind(valor)
            .bind(v.chave)
            .execute(&mut *tx)
            .await?;
    }
    let todos = ler_todos(&mut tx).await?;
    tx.commit().await?;
    Ok(todos)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn o_padrao_de_cada_parametro_passa_na_propria_conferencia() {
        for v in CATALOGO {
            assert_eq!(v.conferir(v.padrao).unwrap(), v.padrao, "{}", v.chave);
        }
    }

    #[test]
    fn as_opcoes_que_viram_numero_sao_numeros() {
        for chave in [POR_PAGINA, COPIAS] {
            for (valor, _) in verbete(chave).unwrap().opcoes {
                assert!(
                    valor.parse::<usize>().is_ok_and(|n| n > 0),
                    "{chave}: {valor}"
                );
            }
        }
    }

    #[test]
    fn as_linhas_por_pagina_sao_as_que_a_lista_aceita() {
        let opcoes: Vec<i64> = verbete(POR_PAGINA)
            .unwrap()
            .opcoes
            .iter()
            .map(|(valor, _)| valor.parse().unwrap())
            .collect();
        assert_eq!(opcoes, pagina::TAMANHOS);
        let recado = pagina::por_pagina(0).unwrap_err().to_string();
        for n in opcoes {
            assert!(recado.contains(&n.to_string()), "{recado}");
        }
    }

    #[test]
    fn so_o_texto_livre_tem_tamanho_maximo() {
        for v in CATALOGO {
            assert_eq!(v.maximo.is_some(), v.tipo == Tipo::Texto, "{}", v.chave);
        }
    }
}
