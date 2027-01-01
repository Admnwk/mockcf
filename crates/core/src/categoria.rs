// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

use serde::{Deserialize, Serialize};
use sqlx::{FromRow, QueryBuilder, Sqlite, SqliteConnection};

use crate::pagina::{self, Lista, Vizinhos};
use crate::{Banco, Erro, Resultado, chave, texto};

const CADASTRO: chave::Cadastro = chave::Cadastro::Categorias;
pub const NOME_MAXIMO: usize = 60;

/// A cor da etiqueta. E' um papel, nao um valor: quem decide o tom e' o tema da tela.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
#[serde(rename_all = "lowercase")]
#[sqlx(rename_all = "lowercase")]
pub enum Cor {
    Acento,
    Marca,
    Ok,
    Alerta,
    Ruim,
}

/// As cores na ordem em que se oferecem, com o valor da API e o nome que a pessoa le. A primeira e' a de quem nao escolheu.
pub const CORES: [(Cor, &str, &str); 5] = [
    (Cor::Acento, "acento", "Azul"),
    (Cor::Marca, "marca", "Laranja"),
    (Cor::Ok, "ok", "Verde"),
    (Cor::Alerta, "alerta", "Amarelo"),
    (Cor::Ruim, "ruim", "Vermelho"),
];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, FromRow)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct Categoria {
    pub id: i64,
    pub nome: String,
    pub cor: Cor,
    pub ativa: bool,
    /// Quantos contatos usam a categoria.
    pub uso: i64,
    pub rev: i64,
}

/// O que se manda para criar ou alterar. Todo campo do cadastro e' obrigatorio: campo esquecido e' recusado, em vez de
/// apagar calado o que estava gravado.
#[derive(Debug, Clone, Deserialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema), schema(as = CategoriaEntrada))]
#[serde(deny_unknown_fields)]
pub struct Entrada {
    /// O tamanho conta o texto limpo, sem o espaco das pontas.
    #[cfg_attr(feature = "openapi", schema(min_length = 2, max_length = 60))]
    pub nome: String,
    pub cor: Cor,
    pub ativa: bool,
    /// So' ao criar: identificador sorteado por quem chama; repetir o mesmo pedido devolve o registro ja'
    /// criado; com outros dados, o pedido e' recusado.
    #[cfg_attr(feature = "openapi", schema(min_length = 8, max_length = 64))]
    pub chave: Option<String>,
    /// So' ao alterar, e obrigatoria: a versao que a pessoa estava vendo.
    pub rev: Option<i64>,
}

#[derive(Debug, Clone, Default)]
pub struct Filtro {
    pub q: String,
    pub so_ativos: bool,
}

const COLUNAS: &str = "SELECT g.id, g.nome, g.cor, g.ativa, g.rev,
    (SELECT COUNT(*) FROM contatos c WHERE c.categoria_id = g.id) AS uso FROM categorias g";

fn onde(sql: &mut QueryBuilder<Sqlite>, f: &Filtro) {
    sql.push(" WHERE 1 = 1");
    if f.so_ativos {
        sql.push(" AND g.ativa = 1");
    }
    let q = texto::chave_busca(&f.q);
    if !q.is_empty() {
        // `instr` em vez de `LIKE`: `%` e `_` digitados sao letras comuns
        sql.push(" AND instr(g.nome_busca, ")
            .push_bind(q)
            .push(") > 0");
    }
}

pub async fn listar(
    banco: &Banco,
    f: &Filtro,
    por_pagina: i64,
    pedida: i64,
) -> Resultado<Lista<Categoria>> {
    let por_pagina = pagina::por_pagina(por_pagina)?;
    let pedida = pagina::numero(pedida)?;
    // as duas leituras na mesma transacao: o total e as linhas sao do mesmo instante
    let mut tx = banco.pool().begin().await?;
    let mut conta = QueryBuilder::new("SELECT COUNT(*) FROM categorias g");
    onde(&mut conta, f);
    let total: i64 = conta.build_query_scalar().fetch_one(&mut *tx).await?;
    let r = pagina::recortar(total, por_pagina, pedida);
    let mut sql = QueryBuilder::new(COLUNAS);
    onde(&mut sql, f);
    sql.push(" ORDER BY g.nome_busca, g.id LIMIT ")
        .push_bind(por_pagina)
        .push(" OFFSET ")
        .push_bind(r.pular);
    let itens = sql.build_query_as().fetch_all(&mut *tx).await?;
    Ok(Lista {
        itens,
        total,
        pagina: r.pagina,
        por_pagina,
        paginas: r.paginas,
    })
}

pub async fn vizinhos(banco: &Banco, id: i64, f: &Filtro) -> Resultado<Vizinhos> {
    let mut tx = banco.pool().begin().await?;
    ler(&mut tx, id).await?;
    let mut sql = QueryBuilder::new(
        "WITH f AS (SELECT g.id AS id, ROW_NUMBER() OVER w AS n, LAG(g.id) OVER w AS antes,
                           LEAD(g.id) OVER w AS depois FROM categorias g",
    );
    onde(&mut sql, f);
    sql.push(" WINDOW w AS (ORDER BY g.nome_busca, g.id))");
    pagina::vizinhos(&mut tx, sql, id).await
}

pub async fn abrir(banco: &Banco, id: i64) -> Resultado<Categoria> {
    let mut con = banco.pool().acquire().await?;
    ler(&mut con, id).await
}

async fn ler(con: &mut SqliteConnection, id: i64) -> Resultado<Categoria> {
    let mut sql = QueryBuilder::new(COLUNAS);
    sql.push(" WHERE g.id = ").push_bind(id);
    sql.build_query_as()
        .fetch_optional(con)
        .await?
        .ok_or(Erro::NaoEncontrado)
}

pub(crate) async fn nome_de(con: &mut SqliteConnection, id: i64) -> Resultado<Option<String>> {
    Ok(
        sqlx::query_scalar("SELECT nome FROM categorias WHERE id = ?")
            .bind(id)
            .fetch_optional(con)
            .await?,
    )
}

/// O que esta' gravado e' o que este pedido gravaria? So' assim repetir o pedido pode responder que deu certo.
fn mesma(nome: &str, e: &Entrada, c: &Categoria) -> bool {
    c.nome == nome && c.cor == e.cor && c.ativa == e.ativa
}

/// Confere e grava na mesma transacao. O `UNIQUE` da tabela e' a segunda trava.
async fn nome_livre(con: &mut SqliteConnection, nome_busca: &str, menos: i64) -> Resultado<()> {
    let repetida: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM categorias WHERE nome_busca = ? AND id <> ?)",
    )
    .bind(nome_busca)
    .bind(menos)
    .fetch_one(con)
    .await?;
    if repetida {
        Err(Erro::CategoriaRepetida)
    } else {
        Ok(())
    }
}

/// Devolve o registro e se ele nasceu agora (`false`: o pedido repetido achou o que ja' existia).
pub async fn criar(banco: &Banco, e: &Entrada) -> Resultado<(Categoria, bool)> {
    let nome = texto::nome(&e.nome, NOME_MAXIMO)?;
    let chave = texto::chave_pedido(e.chave.as_deref())?;
    let busca = texto::chave_busca(&nome);
    let mut tx = banco.gravar().await?;
    if let Some(c) = &chave {
        let ja: Option<i64> = sqlx::query_scalar("SELECT id FROM categorias WHERE chave = ?")
            .bind(c)
            .fetch_optional(&mut *tx)
            .await?;
        if let Some(id) = ja {
            let c = ler(&mut tx, id).await?;
            return if mesma(&nome, e, &c) {
                Ok((c, false))
            } else {
                Err(Erro::ChaveUsada)
            };
        }
        chave::conferir(&mut tx, CADASTRO, c).await?;
    }
    nome_livre(&mut tx, &busca, 0).await?;
    let id = sqlx::query(
        "INSERT INTO categorias (nome, nome_busca, cor, ativa, chave) VALUES (?, ?, ?, ?, ?)",
    )
    .bind(&nome)
    .bind(&busca)
    .bind(e.cor)
    .bind(e.ativa)
    .bind(&chave)
    .execute(&mut *tx)
    .await?
    .last_insert_rowid();
    let nova = ler(&mut tx, id).await?;
    tx.commit().await?;
    Ok((nova, true))
}

pub async fn alterar(banco: &Banco, id: i64, e: &Entrada) -> Resultado<Categoria> {
    let nome = texto::nome(&e.nome, NOME_MAXIMO)?;
    let rev = pagina::rev_obrigatoria(e.rev)?;
    let busca = texto::chave_busca(&nome);
    let mut tx = banco.gravar().await?;
    let atual = ler(&mut tx, id).await?;
    if mesma(&nome, e, &atual) && pagina::ja_gravado(atual.rev, rev) {
        return Ok(atual);
    }
    if atual.rev != rev {
        return Err(Erro::RevAntiga);
    }
    nome_livre(&mut tx, &busca, id).await?;
    sqlx::query(
        "UPDATE categorias SET nome = ?, nome_busca = ?, cor = ?, ativa = ?, rev = rev + 1 WHERE id = ?",
    )
    .bind(&nome)
    .bind(&busca)
    .bind(e.cor)
    .bind(e.ativa)
    .bind(id)
    .execute(&mut *tx)
    .await?;
    let nova = ler(&mut tx, id).await?;
    tx.commit().await?;
    Ok(nova)
}

pub async fn excluir(banco: &Banco, id: i64, rev: i64) -> Resultado<()> {
    let mut tx = banco.gravar().await?;
    let atual = ler(&mut tx, id).await?;
    if atual.rev != rev {
        return Err(Erro::RevAntiga);
    }
    if atual.uso > 0 {
        return Err(Erro::CategoriaEmUso { quantos: atual.uso });
    }
    chave::guardar(&mut tx, CADASTRO, id).await?;
    sqlx::query("DELETE FROM categorias WHERE id = ?")
        .bind(id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(())
}
