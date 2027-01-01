// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Os contatos inventados que enchem os dois bancos: a mesma semente da' os mesmos registros.

use std::path::Path;

use mockcf_core::texto;
use sqlx::sqlite::SqliteConnectOptions;
use sqlx::{ConnectOptions, Connection};

use crate::Falha;

const NOMES: [&str; 12] = [
    "Úrsula",
    "João",
    "Conceição",
    "Íris",
    "Otávio",
    "Mônica",
    "André",
    "Lúcia",
    "Zoé",
    "Ângela",
    "Bento",
    "Dalva",
];
const SOBRENOMES: [&str; 10] = [
    "Jequitibá",
    "Ipê",
    "Açucena",
    "Quartzo",
    "Ametista",
    "Cajá",
    "Pinhão",
    "Granito",
    "Mogno",
    "Araucária",
];
const CIDADES: [(&str, &str); 6] = [
    ("São Paulo", "SP"),
    ("Maceió", "AL"),
    ("Goiânia", "GO"),
    ("Belém", "PA"),
    ("Curitiba", "PR"),
    ("Niterói", "RJ"),
];

/// Sorteio que da' sempre o mesmo, em qualquer maquina (SplitMix64).
#[derive(Debug, Clone)]
pub struct Sorteio(u64);

impl Sorteio {
    #[must_use]
    pub fn novo(semente: u64) -> Self {
        Self(semente)
    }

    pub fn proximo(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    pub fn ate(&mut self, n: usize) -> usize {
        // CALADO-OK: nada muda para ninguem; menor que `n`, que ja' e' usize, sempre cabe
        usize::try_from(self.proximo() % (n.max(1) as u64)).unwrap_or(0)
    }

    fn um<T: Copy>(&mut self, lista: &[T], padrao: T) -> T {
        let i = self.ate(lista.len());
        lista.get(i).copied().unwrap_or(padrao)
    }
}

/// Troca os contatos do banco por `quantos`, os mesmos em qualquer implementacao, e desliga a copia diaria, que gravaria no
/// meio da medida. O programa precisa ter criado o arquivo e estar fechado.
pub async fn encher(arquivo: &Path, quantos: u32) -> Result<(), Falha> {
    let mut con = SqliteConnectOptions::new()
        .filename(arquivo)
        .create_if_missing(false)
        .connect()
        .await?;
    let categorias: Vec<i64> = sqlx::query_scalar("SELECT id FROM categorias ORDER BY id")
        .fetch_all(&mut con)
        .await?;
    let mut s = Sorteio::novo(1);
    // GRAVA-OK: banco temporario que o medidor acabou de criar, com o servidor fechado
    let mut tx = con.begin().await?;
    sqlx::query("DELETE FROM contatos")
        .execute(&mut *tx)
        .await?;
    for id in 1..=quantos {
        let nome = format!(
            "{} {} {id:06}",
            s.um(&NOMES, "Ana"),
            s.um(&SOBRENOMES, "Pau")
        );
        let (cidade, uf) = s.um(&CIDADES, ("Campinas", "SP"));
        sqlx::query(
            "INSERT INTO contatos (id, nome, nome_busca, telefone, cep, logradouro, bairro, cidade, cidade_busca, uf, \
             categoria_id, ativo) VALUES (?, ?, ?, ?, '13015000', 'Rua Inventada', 'Centro', ?, ?, ?, ?, ?)",
        )
        .bind(id)
        .bind(&nome)
        .bind(texto::chave_busca(&nome))
        .bind(format!("119{:08}", s.ate(100_000_000)))
        .bind(cidade)
        .bind(texto::chave_busca(cidade))
        .bind(uf)
        .bind(s.um(&categorias, 1))
        .bind(s.ate(10) > 0)
        .execute(&mut *tx)
        .await?;
    }
    let desligou = sqlx::query("UPDATE parametros SET valor = 'nao' WHERE chave = 'copia_diaria'")
        .execute(&mut *tx)
        .await?
        .rows_affected();
    if desligou != 1 {
        return Err(Falha::Banco(
            "nao achei o parametro copia_diaria".to_owned(),
        ));
    }
    tx.commit().await?;
    // tudo no arquivo principal: a copia da pasta leva um arquivo so'
    sqlx::query("PRAGMA wal_checkpoint(TRUNCATE)")
        .execute(&mut con)
        .await?;
    con.close().await?;
    Ok(())
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn a_mesma_semente_da_os_mesmos() {
        let dez = |semente| {
            let mut s = Sorteio::novo(semente);
            (0..10).map(|_| s.proximo()).collect::<Vec<_>>()
        };
        assert_eq!(dez(1), dez(1));
        assert_ne!(dez(1), dez(2));
    }
}
