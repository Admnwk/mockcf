// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Dados de exemplo da primeira abertura. Tudo inventado: nome de gente com sobrenome de planta ou pedra, telefone que nao
//! existe. Os enderecos sao so' ilustrativos e podem nao bater com o CEP verdadeiro.

use sqlx::SqliteConnection;

use crate::categoria::Cor;
use crate::{Resultado, texto};

const CATEGORIAS: [(&str, Cor); 6] = [
    ("Cliente", Cor::Acento),
    ("Fornecedor", Cor::Alerta),
    ("Colaborador", Cor::Ok),
    ("Parceiro", Cor::Marca),
    ("Interessado", Cor::Ruim),
    ("Outros", Cor::Acento),
];

const CEPS: [(&str, &str, &str, &str, &str); 12] = [
    ("13015000", "Rua General Osório", "Centro", "Campinas", "SP"),
    (
        "01310100",
        "Avenida Paulista",
        "Bela Vista",
        "São Paulo",
        "SP",
    ),
    (
        "20040020",
        "Avenida Rio Branco",
        "Centro",
        "Rio de Janeiro",
        "RJ",
    ),
    (
        "30130100",
        "Avenida Afonso Pena",
        "Centro",
        "Belo Horizonte",
        "MG",
    ),
    ("80010000", "Rua XV de Novembro", "Centro", "Curitiba", "PR"),
    (
        "90010150",
        "Rua dos Andradas",
        "Centro Histórico",
        "Porto Alegre",
        "RS",
    ),
    (
        "40020000",
        "Avenida Sete de Setembro",
        "Centro",
        "Salvador",
        "BA",
    ),
    (
        "60165081",
        "Avenida Beira Mar",
        "Meireles",
        "Fortaleza",
        "CE",
    ),
    (
        "69005040",
        "Avenida Eduardo Ribeiro",
        "Centro",
        "Manaus",
        "AM",
    ),
    (
        "88010000",
        "Rua Felipe Schmidt",
        "Centro",
        "Florianópolis",
        "SC",
    ),
    (
        "29010120",
        "Avenida Jerônimo Monteiro",
        "Centro",
        "Vitória",
        "ES",
    ),
    (
        "74013010",
        "Avenida Goiás",
        "Setor Central",
        "Goiânia",
        "GO",
    ),
];

const DDDS: [&str; 12] = [
    "19", "11", "21", "31", "41", "51", "71", "85", "92", "48", "27", "62",
];

const CONTATOS: [&str; 45] = [
    "Abel Jatobá",
    "Ágata Quartzo",
    "Alice Peroba",
    "Artur Basalto",
    "Bento Ipê",
    "Bia Turmalina",
    "Caio Cedro",
    "Célia Ametista",
    "Dario Granito",
    "Dora Pitangueira",
    "Edu Mármore",
    "Elis Jabuticaba",
    "Érico Imbuia",
    "Fábio Ardósia",
    "Flora Umbuzeiro",
    "Gil Aroeira",
    "Glória Opala",
    "Heitor Calcário",
    "Hilda Cajueiro",
    "Íris Topázio",
    "Ivo Mogno",
    "Joana Safira",
    "Júlio Angico",
    "Kátia Turquesa",
    "Lauro Xisto",
    "Lia Goiabeira",
    "Luís Feldspato",
    "Mara Sucupira",
    "Mário Gnaisse",
    "Nina Aquamarina",
    "Noel Pequizeiro",
    "Olga Citrino",
    "Otto Jequitibá",
    "Paula Malaquita",
    "Pedro Buriti",
    "Quitéria Jade",
    "Raul Arenito",
    "Rita Carnaúba",
    "Sílvia Granada",
    "Tito Pau-Ferro",
    "Úrsula Araucária",
    "Vera Obsidiana",
    "Vítor Babaçu",
    "Yara Cristal",
    "Zeca Cambuci",
];

pub(crate) async fn semear(con: &mut SqliteConnection) -> Resultado<()> {
    let primeira =
        sqlx::query("INSERT INTO sementes (nome) VALUES ('exemplo') ON CONFLICT DO NOTHING")
            .execute(&mut *con)
            .await?
            .rows_affected()
            == 1;
    if !primeira {
        return Ok(());
    }
    let mut categorias = Vec::with_capacity(CATEGORIAS.len());
    for (nome, cor) in CATEGORIAS {
        let id = sqlx::query(
            "INSERT INTO categorias (nome, nome_busca, cor, ativa) VALUES (?, ?, ?, 1)",
        )
        .bind(nome)
        .bind(texto::chave_busca(nome))
        .bind(cor)
        .execute(&mut *con)
        .await?
        .last_insert_rowid();
        categorias.push(id);
    }
    for (cep, logradouro, bairro, cidade, uf) in CEPS {
        sqlx::query(
            "INSERT INTO ceps (cep, logradouro, bairro, cidade, uf) VALUES (?, ?, ?, ?, ?)",
        )
        .bind(cep)
        .bind(logradouro)
        .bind(bairro)
        .bind(cidade)
        .bind(uf)
        .execute(&mut *con)
        .await?;
    }
    let enderecos = CEPS.iter().zip(DDDS).cycle();
    let voltas = categorias.iter().cycle();
    for (i, ((nome, ((cep, logradouro, bairro, cidade, uf), ddd)), categoria)) in
        CONTATOS.iter().zip(enderecos).zip(voltas).enumerate()
    {
        sqlx::query(
            "INSERT INTO contatos (nome, nome_busca, telefone, cep, logradouro, bairro, cidade, cidade_busca, uf,
                                   categoria_id, ativo)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(*nome)
        .bind(texto::chave_busca(nome))
        .bind(format!("{ddd}9000000{:02}", i + 1))
        .bind(*cep)
        .bind(*logradouro)
        .bind(*bairro)
        .bind(*cidade)
        .bind(texto::chave_busca(cidade))
        .bind(*uf)
        .bind(categoria)
        // um em cada onze esta' inativo, para o filtro ter o que esconder
        .bind(i % 11 != 10)
        .execute(&mut *con)
        .await?;
    }
    Ok(())
}
