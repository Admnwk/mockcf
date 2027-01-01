// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! O relatorio de contatos: o que se le' nele, na ordem em que se le'. Como a pagina se desenha e' de quem chama.

use sqlx::QueryBuilder;

use crate::contato::{self, Filtro};
use crate::{Banco, Resultado, categoria, mascara, parametro, texto};

pub const TITULO: &str = "Relatório de contatos";
pub const COLUNAS: [&str; 4] = ["Nome", "Telefone", "Cidade", "UF"];
/// No lugar dos grupos, quando nenhum contato passa no filtro.
pub const VAZIO: &str = "Nenhum contato neste filtro.";

/// As celulas, na ordem de `COLUNAS`.
pub type Linha = [String; 4];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Grupo {
    /// O nome da categoria e quantos contatos ha' nela, como `Cliente (12)`.
    pub titulo: String,
    pub linhas: Vec<Linha>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Relatorio {
    /// As linhas embaixo do titulo: empresa e hora, o filtro (se ha' um) e o total.
    pub cabecalho: Vec<String>,
    /// Por nome da categoria; quem nao tem nenhuma vem no fim.
    pub grupos: Vec<Grupo>,
}

pub fn pagina_de(pagina: usize, paginas: usize) -> String {
    format!("Página {pagina} de {paginas}")
}

/// Todos os contatos do filtro, sem limite: relatorio cortado calado parece inteiro.
pub async fn contatos(banco: &Banco, f: &Filtro) -> Resultado<Relatorio> {
    // tudo na mesma transacao: o total, as linhas e o nome da categoria sao do mesmo instante
    let mut tx = banco.pool().begin().await?;
    let empresa = parametro::empresa(&mut tx).await?;
    let com_mascara = parametro::mascara_telefone(&mut tx).await?;
    let agora: String = sqlx::query_scalar("SELECT strftime('%d/%m/%Y %H:%M', 'now', 'localtime')")
        .fetch_one(&mut *tx)
        .await?;
    let da_categoria = match f.categoria_id {
        Some(id) => Some(
            categoria::nome_de(&mut tx, id)
                .await?
                .unwrap_or_else(|| format!("nº {id}")),
        ),
        None => None,
    };
    let mut sql = QueryBuilder::new(
        "SELECT c.nome, c.telefone, c.cidade, c.uf, c.ativo, c.categoria_id, g.nome
         FROM contatos c LEFT JOIN categorias g ON g.id = c.categoria_id",
    );
    contato::onde(&mut sql, f);
    sql.push(" ORDER BY g.id IS NULL, g.nome_busca, c.nome_busca, c.id");
    type Lido = (
        String,
        String,
        String,
        String,
        bool,
        Option<i64>,
        Option<String>,
    );
    let lidos: Vec<Lido> = sql.build_query_as().fetch_all(&mut *tx).await?;
    drop(tx);

    let mut cabecalho = vec![format!("{empresa} · {agora}")];
    cabecalho.extend(filtro_escrito(f, da_categoria.as_deref()));
    cabecalho.push(format!("Total: {}", quantos(lidos.len())));
    let mut grupos: Vec<(Option<i64>, String, Vec<Linha>)> = Vec::new();
    for (nome, telefone, cidade, uf, ativo, categoria_id, categoria) in lidos {
        if grupos.last().is_none_or(|g| g.0 != categoria_id) {
            let titulo = categoria.unwrap_or_else(|| "Sem categoria".to_owned());
            grupos.push((categoria_id, titulo, Vec::new()));
        }
        let nome = if ativo {
            nome
        } else {
            format!("{nome} (desativado)")
        };
        let telefone = if com_mascara {
            mascara::formatar_telefone(&telefone)
        } else {
            telefone
        };
        if let Some(g) = grupos.last_mut() {
            g.2.push([nome, telefone, cidade, uf]);
        }
    }
    Ok(Relatorio {
        cabecalho,
        grupos: grupos
            .into_iter()
            .map(|(_, nome, linhas)| Grupo {
                titulo: format!("{nome} ({})", linhas.len()),
                linhas,
            })
            .collect(),
    })
}

fn quantos(n: usize) -> String {
    if n == 1 {
        "1 contato".to_owned()
    } else {
        format!("{n} contatos")
    }
}

/// Quem recebe o papel sabe que nao e' o cadastro inteiro.
fn filtro_escrito(f: &Filtro, categoria: Option<&str>) -> Option<String> {
    let q = texto::limpar(&f.q);
    let mut partes = Vec::new();
    // a mesma pergunta do filtro: um acento solto nao procura nada
    if !texto::chave_busca(&f.q).is_empty() {
        partes.push(format!("busca \"{q}\""));
    }
    if let Some(nome) = categoria {
        partes.push(format!("categoria {nome}"));
    }
    if f.so_ativos {
        partes.push("só ativos".to_owned());
    }
    (!partes.is_empty()).then(|| format!("Filtro: {}", partes.join(", ")))
}
