// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Parametros do sistema. O catalogo (o que existe, o padrao, a explicacao) mora no codigo; o banco guarda so' o valor.

use serde::{Deserialize, Serialize};
use sqlx::SqliteConnection;

use crate::{Banco, Erro, Resultado, texto};

const EMPRESA: &str = "empresa_nome";
const POR_PAGINA: &str = "por_pagina";
const MASCARA: &str = "mascara_telefone";
const TEMA: &str = "tema_padrao";
const SIM: &str = "sim";
const NAO: &str = "nao";
const EMPRESA_MAXIMO: usize = 60;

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
        opcoes: &[],
        padrao: "Mock CF",
    },
    Verbete {
        chave: POR_PAGINA,
        guia: "Cadastro",
        titulo: "Registros por página",
        explicacao: "Quantas linhas a lista mostra de uma vez.",
        tipo: Tipo::Opcao,
        opcoes: &[("10", "10"), ("20", "20"), ("50", "50")],
        padrao: "20",
    },
    Verbete {
        chave: MASCARA,
        guia: "Cadastro",
        titulo: "Máscara de telefone",
        explicacao: "Mostra (11) 90000-0001 em vez de 11900000001. É só apresentação: o banco guarda os dígitos.",
        tipo: Tipo::Liga,
        opcoes: &[],
        padrao: SIM,
    },
    Verbete {
        chave: TEMA,
        guia: "Aparência",
        titulo: "Tema padrão",
        explicacao: "O tema de quem abre pela primeira vez. Quem já trocou pelo botão do menu fica com a própria escolha.",
        tipo: Tipo::Opcao,
        opcoes: &[("escuro", "Escuro"), ("claro", "Claro")],
        padrao: "escuro",
    },
];

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct Opcao {
    pub valor: String,
    pub rotulo: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct Parametro {
    pub chave: String,
    pub guia: String,
    pub titulo: String,
    pub explicacao: String,
    pub tipo: Tipo,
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
            Tipo::Texto => valor.chars().count() <= EMPRESA_MAXIMO,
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
}

/// Cria no banco o que o catalogo tem de novo, com o valor padrao.
pub(crate) async fn garantir(con: &mut SqliteConnection) -> Resultado<()> {
    for v in CATALOGO {
        sqlx::query("INSERT INTO parametros (chave, valor) VALUES (?, ?) ON CONFLICT DO NOTHING")
            .bind(v.chave)
            .bind(v.padrao)
            .execute(&mut *con)
            .await?;
    }
    Ok(())
}

async fn ler(con: &mut SqliteConnection, v: &Verbete) -> Resultado<Parametro> {
    let (valor, rev): (String, i64) =
        sqlx::query_as("SELECT valor, rev FROM parametros WHERE chave = ?")
            .bind(v.chave)
            .fetch_one(con)
            .await?;
    Ok(Parametro {
        chave: v.chave.to_owned(),
        guia: v.guia.to_owned(),
        titulo: v.titulo.to_owned(),
        explicacao: v.explicacao.to_owned(),
        tipo: v.tipo,
        opcoes: v
            .opcoes
            .iter()
            .map(|(valor, rotulo)| Opcao {
                valor: (*valor).to_owned(),
                rotulo: (*rotulo).to_owned(),
            })
            .collect(),
        padrao: v.padrao.to_owned(),
        valor,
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

/// Quantas linhas a lista mostra quando o pedido nao diz.
pub async fn por_pagina(banco: &Banco) -> Resultado<i64> {
    let valor: String = sqlx::query_scalar("SELECT valor FROM parametros WHERE chave = ?")
        .bind(POR_PAGINA)
        .fetch_one(banco.pool())
        .await?;
    valor.parse().map_err(|_| {
        Erro::invalido(
            POR_PAGINA,
            "valor_invalido",
            "O parâmetro \"Registros por página\" está com um valor inválido.",
        )
    })
}

/// Grava tudo ou nada: um valor recusado ou uma versao antiga desfaz os outros.
pub async fn gravar(banco: &Banco, mudancas: &[Mudanca]) -> Resultado<Vec<Parametro>> {
    let mut tx = banco.gravar().await?;
    for m in mudancas {
        let v = CATALOGO
            .iter()
            .find(|v| v.chave == m.chave)
            .ok_or_else(|| {
                Erro::invalido(
                    "chave",
                    "parametro_desconhecido",
                    "Este parâmetro não existe.",
                )
            })?;
        let valor = v.conferir(&m.valor)?;
        let gravou = sqlx::query(
            "UPDATE parametros SET valor = ?, rev = rev + 1 WHERE chave = ? AND rev = ?",
        )
        .bind(valor)
        .bind(v.chave)
        .bind(m.rev)
        .execute(&mut *tx)
        .await?
        .rows_affected();
        if gravou == 0 {
            return Err(Erro::RevAntiga);
        }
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
}
