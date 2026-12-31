// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! A conta das paginas, igual para todo cadastro.

use serde::Serialize;
use sqlx::{FromRow, QueryBuilder, Sqlite, SqliteConnection};

use crate::{Erro, Resultado};

pub const TAMANHOS: [i64; 3] = [10, 20, 50];

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct Lista<T> {
    pub itens: Vec<T>,
    pub total: i64,
    pub pagina: i64,
    pub por_pagina: i64,
    pub paginas: i64,
}

/// Onde um registro esta' dentro do filtro e da ordem da lista. `posicao` vazia: o registro nao faz parte do filtro.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, FromRow)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct Vizinhos {
    pub primeiro: Option<i64>,
    pub anterior: Option<i64>,
    pub proximo: Option<i64>,
    pub ultimo: Option<i64>,
    pub posicao: Option<i64>,
    pub total: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Recorte {
    pub pagina: i64,
    pub paginas: i64,
    pub pular: i64,
}

pub fn por_pagina(n: i64) -> Resultado<i64> {
    if TAMANHOS.contains(&n) {
        Ok(n)
    } else {
        Err(Erro::invalido(
            "por_pagina",
            "por_pagina_invalido",
            "A lista mostra 10, 20 ou 50 registros por página.",
        ))
    }
}

pub fn numero(n: i64) -> Resultado<i64> {
    if n >= 1 {
        Ok(n)
    } else {
        Err(Erro::invalido(
            "pagina",
            "pagina_invalida",
            "A primeira página é a 1.",
        ))
    }
}

/// Pagina depois do fim vira a ultima (a lista encolheu enquanto a pessoa olhava); lista vazia tem uma pagina.
pub fn recortar(total: i64, por_pagina: i64, pedida: i64) -> Recorte {
    let paginas = ((total + por_pagina - 1) / por_pagina).max(1);
    let pagina = pedida.clamp(1, paginas);
    Recorte {
        pagina,
        paginas,
        pular: (pagina - 1) * por_pagina,
    }
}

/// O primeiro e o ultimo numero de linha da pagina, contando do comeco da lista.
pub fn faixa(pagina: i64, por_pagina: i64, itens: usize) -> (i64, i64) {
    if itens == 0 {
        return (0, 0);
    }
    let antes = (pagina - 1) * por_pagina;
    (antes + 1, antes + itens as i64)
}

/// A pagina da lista onde fica o registro de numero `posicao`.
pub fn da_posicao(posicao: i64, por_pagina: i64) -> i64 {
    (posicao - 1).max(0) / por_pagina.max(1) + 1
}

pub(crate) fn rev_obrigatoria(rev: Option<i64>) -> Resultado<i64> {
    rev.ok_or_else(|| {
        Erro::invalido(
            "rev",
            "rev_obrigatoria",
            "Diga qual versão do registro está sendo alterada.",
        )
    })
}

/// Com os dados pedidos ja' gravados, `vista` serve em dois casos: e' a versao de agora, e nada mudou (gravar subiria a versao
/// a' toa e tiraria a vez de quem esta' com a ficha aberta); ou e' a de logo antes, e este pedido ja' gravou, so' que a
/// resposta se perdeu.
pub(crate) fn ja_gravado(atual: i64, vista: i64) -> bool {
    atual == vista || atual - 1 == vista
}

/// Termina a consulta de vizinhos. `sql` ja' traz `WITH f AS (...)`, com `id`, `n` (a posicao), `antes` e `depois` de cada
/// linha do filtro. O banco numera as linhas; nada e' carregado para a memoria.
pub(crate) async fn vizinhos(
    con: &mut SqliteConnection,
    mut sql: QueryBuilder<Sqlite>,
    id: i64,
) -> Resultado<Vizinhos> {
    sql.push(
        " SELECT (SELECT id FROM f WHERE n = 1) AS primeiro, e.antes AS anterior, e.depois AS proximo,
                 (SELECT id FROM f ORDER BY n DESC LIMIT 1) AS ultimo, e.n AS posicao, (SELECT COUNT(*) FROM f) AS total
          FROM (SELECT 1) LEFT JOIN f AS e ON e.id = ",
    )
    .push_bind(id);
    Ok(sql.build_query_as().fetch_one(con).await?)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn contas_da_pagina() {
        assert_eq!(faixa(1, 20, 0), (0, 0));
        assert_eq!(faixa(3, 20, 5), (41, 45));
        assert_eq!(da_posicao(20, 20), 1);
        assert_eq!(da_posicao(21, 20), 2);
        assert_eq!(da_posicao(0, 20), 1);
    }
}
