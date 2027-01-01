// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

use serde::{Deserialize, Serialize};
use sqlx::{FromRow, QueryBuilder, Sqlite, SqliteConnection};

use crate::categoria::Cor;
use crate::pagina::{self, Lista, Vizinhos};
use crate::{Banco, Erro, Resultado, chave, texto};

const CADASTRO: chave::Cadastro = chave::Cadastro::Contatos;
pub const NOME_MAXIMO: usize = 120;
pub const TEXTO_MAXIMO: usize = 120;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, FromRow)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct Contato {
    pub id: i64,
    pub nome: String,
    /// So' digitos: DDD e numero.
    pub telefone: String,
    /// So' digitos.
    pub cep: String,
    pub logradouro: String,
    pub bairro: String,
    pub cidade: String,
    pub uf: String,
    pub categoria_id: Option<i64>,
    pub categoria_nome: Option<String>,
    pub categoria_cor: Option<Cor>,
    pub ativo: bool,
    pub rev: i64,
}

/// O que se manda para criar ou alterar. Todo campo do cadastro e' obrigatorio (`categoria_id` aceita `null`): campo
/// esquecido e' recusado, em vez de apagar calado o que estava gravado.
#[derive(Debug, Clone, Deserialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema), schema(as = ContatoEntrada))]
#[serde(deny_unknown_fields)]
pub struct Entrada {
    /// O tamanho, aqui e nos outros textos, conta o texto limpo, sem o espaco das pontas.
    #[cfg_attr(feature = "openapi", schema(min_length = 2, max_length = 120))]
    pub nome: String,
    /// Vazio, ou DDD e numero, com ou sem pontuacao.
    pub telefone: String,
    /// Vazio, ou 8 digitos, com ou sem pontuacao.
    pub cep: String,
    #[cfg_attr(feature = "openapi", schema(max_length = 120))]
    pub logradouro: String,
    #[cfg_attr(feature = "openapi", schema(max_length = 120))]
    pub bairro: String,
    #[cfg_attr(feature = "openapi", schema(max_length = 120))]
    pub cidade: String,
    /// Vazia, ou a sigla de um estado.
    #[cfg_attr(feature = "openapi", schema(max_length = 2))]
    pub uf: String,
    // com `deserialize_with` o serde deixa de tratar o campo ausente como `None`
    #[serde(deserialize_with = "Option::deserialize")]
    #[cfg_attr(feature = "openapi", schema(required))]
    pub categoria_id: Option<i64>,
    pub ativo: bool,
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
    pub categoria_id: Option<i64>,
    pub so_ativos: bool,
}

/// Os campos ja' conferidos, no formato em que vao para o banco.
struct Pronto {
    nome: String,
    nome_busca: String,
    telefone: String,
    cep: String,
    logradouro: String,
    bairro: String,
    cidade: String,
    cidade_busca: String,
    uf: String,
}

fn conferir(e: &Entrada) -> Resultado<Pronto> {
    let nome = texto::nome(&e.nome, NOME_MAXIMO)?;
    let cidade = texto::livre("cidade", &e.cidade, TEXTO_MAXIMO)?;
    Ok(Pronto {
        nome_busca: texto::chave_busca(&nome),
        nome,
        telefone: texto::telefone(&e.telefone)?,
        cep: texto::cep(&e.cep)?,
        logradouro: texto::livre("logradouro", &e.logradouro, TEXTO_MAXIMO)?,
        bairro: texto::livre("bairro", &e.bairro, TEXTO_MAXIMO)?,
        cidade_busca: texto::chave_busca(&cidade),
        cidade,
        uf: texto::uf(&e.uf)?,
    })
}

/// O que esta' gravado e' o que este pedido gravaria? So' assim repetir o pedido pode responder que deu certo.
fn mesmo(p: &Pronto, e: &Entrada, c: &Contato) -> bool {
    p.nome == c.nome
        && p.telefone == c.telefone
        && p.cep == c.cep
        && p.logradouro == c.logradouro
        && p.bairro == c.bairro
        && p.cidade == c.cidade
        && p.uf == c.uf
        && e.categoria_id == c.categoria_id
        && e.ativo == c.ativo
}

const COLUNAS: &str = "SELECT c.id, c.nome, c.telefone, c.cep, c.logradouro, c.bairro, c.cidade, c.uf, c.categoria_id,
    g.nome AS categoria_nome, g.cor AS categoria_cor, c.ativo, c.rev
    FROM contatos c LEFT JOIN categorias g ON g.id = c.categoria_id";

pub(crate) fn onde(sql: &mut QueryBuilder<Sqlite>, f: &Filtro) {
    sql.push(" WHERE 1 = 1");
    if f.so_ativos {
        sql.push(" AND c.ativo = 1");
    }
    if let Some(id) = f.categoria_id {
        sql.push(" AND c.categoria_id = ").push_bind(id);
    }
    let q = texto::chave_busca(&f.q);
    if q.is_empty() {
        return;
    }
    let mut onde = vec![("c.nome_busca", q.clone()), ("c.cidade_busca", q)];
    // so' numero e pontuacao procura tambem em telefone e CEP, que o banco guarda sem pontuacao
    if let Some(digitos) = texto::busca_numerica(&f.q) {
        let digitos = texto::sem_pais(&digitos).to_owned();
        onde.push(("c.telefone", digitos.clone()));
        onde.push(("c.cep", digitos));
    }
    // `instr` em vez de `LIKE`: `%` e `_` digitados sao letras comuns
    let mut ou = " AND (";
    for (coluna, procura) in onde {
        sql.push(ou)
            .push("instr(")
            .push(coluna)
            .push(", ")
            .push_bind(procura)
            .push(") > 0");
        ou = " OR ";
    }
    sql.push(")");
}

pub async fn listar(
    banco: &Banco,
    f: &Filtro,
    por_pagina: i64,
    pedida: i64,
) -> Resultado<Lista<Contato>> {
    let por_pagina = pagina::por_pagina(por_pagina)?;
    let pedida = pagina::numero(pedida)?;
    // as duas leituras na mesma transacao: o total e as linhas sao do mesmo instante
    let mut tx = banco.pool().begin().await?;
    let mut conta = QueryBuilder::new("SELECT COUNT(*) FROM contatos c");
    onde(&mut conta, f);
    let total: i64 = conta.build_query_scalar().fetch_one(&mut *tx).await?;
    let r = pagina::recortar(total, por_pagina, pedida);
    let mut sql = QueryBuilder::new(COLUNAS);
    onde(&mut sql, f);
    sql.push(" ORDER BY c.nome_busca, c.id LIMIT ")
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
        "WITH f AS (SELECT c.id AS id, ROW_NUMBER() OVER w AS n, LAG(c.id) OVER w AS antes,
                           LEAD(c.id) OVER w AS depois FROM contatos c",
    );
    onde(&mut sql, f);
    sql.push(" WINDOW w AS (ORDER BY c.nome_busca, c.id))");
    pagina::vizinhos(&mut tx, sql, id).await
}

pub async fn abrir(banco: &Banco, id: i64) -> Resultado<Contato> {
    let mut con = banco.pool().acquire().await?;
    ler(&mut con, id).await
}

async fn ler(con: &mut SqliteConnection, id: i64) -> Resultado<Contato> {
    let mut sql = QueryBuilder::new(COLUNAS);
    sql.push(" WHERE c.id = ").push_bind(id);
    sql.build_query_as()
        .fetch_optional(con)
        .await?
        .ok_or(Erro::NaoEncontrado)
}

/// A categoria tem de existir e estar ativa. Manter a que o contato ja' tinha vale mesmo depois de ela ser desativada.
async fn categoria_valida(
    con: &mut SqliteConnection,
    nova: Option<i64>,
    atual: Option<i64>,
) -> Resultado<()> {
    let Some(id) = nova else { return Ok(()) };
    if nova == atual {
        return Ok(());
    }
    let ativa: Option<bool> = sqlx::query_scalar("SELECT ativa FROM categorias WHERE id = ?")
        .bind(id)
        .fetch_optional(con)
        .await?;
    match ativa {
        Some(true) => Ok(()),
        Some(false) => Err(Erro::invalido(
            "categoria_id",
            "categoria_inativa",
            "Esta categoria está desativada. Escolha outra.",
        )),
        None => Err(Erro::invalido(
            "categoria_id",
            "categoria_inexistente",
            "Esta categoria não existe mais. Escolha outra.",
        )),
    }
}

/// Devolve o registro e se ele nasceu agora (`false`: o pedido repetido achou o que ja' existia).
pub async fn criar(banco: &Banco, e: &Entrada) -> Resultado<(Contato, bool)> {
    let p = conferir(e)?;
    let chave = texto::chave_pedido(e.chave.as_deref())?;
    let mut tx = banco.gravar().await?;
    if let Some(c) = &chave {
        let ja: Option<i64> = sqlx::query_scalar("SELECT id FROM contatos WHERE chave = ?")
            .bind(c)
            .fetch_optional(&mut *tx)
            .await?;
        if let Some(id) = ja {
            let c = ler(&mut tx, id).await?;
            return if mesmo(&p, e, &c) {
                Ok((c, false))
            } else {
                Err(Erro::ChaveUsada)
            };
        }
        chave::conferir(&mut tx, CADASTRO, c).await?;
    }
    categoria_valida(&mut tx, e.categoria_id, None).await?;
    let id = sqlx::query(
        "INSERT INTO contatos (nome, nome_busca, telefone, cep, logradouro, bairro, cidade, cidade_busca, uf,
                               categoria_id, ativo, chave)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&p.nome)
    .bind(&p.nome_busca)
    .bind(&p.telefone)
    .bind(&p.cep)
    .bind(&p.logradouro)
    .bind(&p.bairro)
    .bind(&p.cidade)
    .bind(&p.cidade_busca)
    .bind(&p.uf)
    .bind(e.categoria_id)
    .bind(e.ativo)
    .bind(&chave)
    .execute(&mut *tx)
    .await?
    .last_insert_rowid();
    let novo = ler(&mut tx, id).await?;
    tx.commit().await?;
    Ok((novo, true))
}

pub async fn alterar(banco: &Banco, id: i64, e: &Entrada) -> Resultado<Contato> {
    let p = conferir(e)?;
    let rev = pagina::rev_obrigatoria(e.rev)?;
    let mut tx = banco.gravar().await?;
    let atual = ler(&mut tx, id).await?;
    if mesmo(&p, e, &atual) && pagina::ja_gravado(atual.rev, rev) {
        return Ok(atual);
    }
    if atual.rev != rev {
        return Err(Erro::RevAntiga);
    }
    categoria_valida(&mut tx, e.categoria_id, atual.categoria_id).await?;
    sqlx::query(
        "UPDATE contatos SET nome = ?, nome_busca = ?, telefone = ?, cep = ?, logradouro = ?, bairro = ?, cidade = ?,
                             cidade_busca = ?, uf = ?, categoria_id = ?, ativo = ?, rev = rev + 1
         WHERE id = ?",
    )
    .bind(&p.nome)
    .bind(&p.nome_busca)
    .bind(&p.telefone)
    .bind(&p.cep)
    .bind(&p.logradouro)
    .bind(&p.bairro)
    .bind(&p.cidade)
    .bind(&p.cidade_busca)
    .bind(&p.uf)
    .bind(e.categoria_id)
    .bind(e.ativo)
    .bind(id)
    .execute(&mut *tx)
    .await?;
    let novo = ler(&mut tx, id).await?;
    tx.commit().await?;
    Ok(novo)
}

pub async fn excluir(banco: &Banco, id: i64, rev: i64) -> Resultado<()> {
    let mut tx = banco.gravar().await?;
    if ler(&mut tx, id).await?.rev != rev {
        return Err(Erro::RevAntiga);
    }
    chave::guardar(&mut tx, CADASTRO, id).await?;
    sqlx::query("DELETE FROM contatos WHERE id = ?")
        .bind(id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(())
}
