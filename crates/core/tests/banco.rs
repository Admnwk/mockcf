// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! O arquivo do banco: preso por outro programa, de outra versao, estragado, e as copias dele.

#![allow(clippy::expect_used, clippy::panic, clippy::unwrap_used)]

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use mockcf_core::contato::{self, Filtro};
use mockcf_core::{Banco, parametro, resumo};
use sqlx::sqlite::SqliteConnectOptions;
use sqlx::{ConnectOptions, Connection, SqliteConnection};
use tempfile::TempDir;

struct Caso {
    pasta: TempDir,
}

impl Caso {
    /// Um banco ja' usado uma vez, e fechado.
    async fn novo() -> Self {
        let caso = Self {
            pasta: tempfile::tempdir().unwrap(),
        };
        caso.abrir().await.fechar().await;
        caso
    }

    fn arquivo(&self) -> PathBuf {
        self.pasta.path().join("t.db")
    }

    async fn abrir(&self) -> Banco {
        Banco::abrir(&self.arquivo()).await.unwrap()
    }

    async fn por_fora(&self) -> SqliteConnection {
        SqliteConnectOptions::new()
            .filename(self.arquivo())
            .connect()
            .await
            .unwrap()
    }

    async fn mexer(&self, sql: &'static str) {
        let mut con = self.por_fora().await;
        sqlx::raw_sql(sql).execute(&mut con).await.unwrap();
        con.close().await.unwrap();
    }

    /// Os arquivos da pasta das copias que sao copias.
    fn copias(&self) -> Vec<String> {
        let Ok(pasta) = fs::read_dir(self.pasta.path().join("copias")) else {
            return Vec::new();
        };
        let mut nomes: Vec<_> = pasta
            .map(|i| i.unwrap().file_name().into_string().unwrap())
            .filter(|n| !n.ends_with(".trava"))
            .collect();
        nomes.sort();
        nomes
    }

    fn por_copias(&self, nomes: &[&str]) {
        let pasta = self.pasta.path().join("copias");
        fs::create_dir_all(&pasta).unwrap();
        for n in nomes {
            fs::write(pasta.join(n), "velha").unwrap();
        }
    }
}

fn um(nome: &str) -> contato::Entrada {
    contato::Entrada {
        nome: nome.to_owned(),
        telefone: String::new(),
        cep: String::new(),
        logradouro: String::new(),
        bairro: String::new(),
        cidade: String::new(),
        uf: String::new(),
        categoria_id: None,
        ativo: true,
        chave: None,
        rev: None,
    }
}

async fn total(banco: &Banco, q: &str) -> i64 {
    let f = Filtro {
        q: q.to_owned(),
        ..Filtro::default()
    };
    contato::listar(banco, &f, 10, 1).await.unwrap().total
}

/// Espera a copia do dia, que se faz por tras. As de 2020 sao as que o teste pos.
async fn copia_do_dia(banco: &Banco) -> String {
    let inicio = Instant::now();
    loop {
        let dia = resumo::ler(banco).await.unwrap().ultima_copia;
        if let Some(dia) = dia.filter(|d| !d.starts_with("2020")) {
            return dia;
        }
        assert!(inicio.elapsed() < Duration::from_secs(20), "sem copia");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

/// Outro programa segura a gravacao, e muita gente espera a vez: ler continua na hora.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn quem_espera_para_gravar_nao_para_a_leitura() {
    let caso = Caso::novo().await;
    let banco = caso.abrir().await;
    let mut preso = caso.por_fora().await;
    let mut tx = preso.begin_with("BEGIN IMMEDIATE").await.unwrap();
    sqlx::query("DELETE FROM contatos WHERE id = 1")
        .execute(&mut *tx)
        .await
        .unwrap();
    let espera: Vec<_> = (0..12)
        .map(|i| {
            let banco = banco.clone();
            tokio::spawn(async move { contato::criar(&banco, &um(&format!("Zz Fila {i}"))).await })
        })
        .collect();
    tokio::time::sleep(Duration::from_millis(300)).await;
    let inicio = Instant::now();
    for _ in 0..10 {
        assert_eq!(total(&banco, "").await, 45);
    }
    assert!(inicio.elapsed() < Duration::from_secs(2));
    for e in espera {
        assert_eq!(e.await.unwrap().unwrap_err().codigo(), "ocupado");
    }
    tx.rollback().await.unwrap();
    contato::criar(&banco, &um("Zz Depois")).await.unwrap();
    assert_eq!(total(&banco, "zz").await, 1);
    banco.fechar().await;
}

#[tokio::test]
async fn banco_mais_novo_diz_que_o_programa_e_velho() {
    let caso = Caso::novo().await;
    caso.mexer(
        "INSERT INTO _sqlx_migrations (version, description, success, checksum, execution_time)
         VALUES (99, 'futuro', 1, x'00', 0)",
    )
    .await;
    let e = Banco::abrir(&caso.arquivo()).await.unwrap_err();
    assert_eq!(e.codigo(), "banco_mais_novo");
    assert!(caso.copias().is_empty());
}

#[tokio::test]
async fn opcao_de_uma_versao_mais_nova_nao_para_a_lista() {
    let caso = Caso::novo().await;
    caso.mexer(
        "UPDATE parametros SET valor = '100' WHERE chave = 'por_pagina';
         UPDATE parametros SET valor = 'azul' WHERE chave = 'tema_padrao'",
    )
    .await;
    let banco = caso.abrir().await;
    assert_eq!(parametro::por_pagina(&banco).await.unwrap(), 20);
    let todos = parametro::listar(&banco).await.unwrap();
    let valor = |chave: &str| {
        let p = todos.iter().find(|p| p.chave == chave).unwrap();
        (p.valor.clone(), p.rev)
    };
    assert_eq!(valor("por_pagina"), ("20".to_owned(), 1));
    assert_eq!(valor("tema_padrao"), ("escuro".to_owned(), 1));
    // escolher o de fabrica grava de verdade: por baixo ainda estava o valor desconhecido
    let mudanca = parametro::Mudanca {
        chave: "por_pagina".to_owned(),
        valor: "20".to_owned(),
        rev: 1,
    };
    let depois = parametro::gravar(&banco, &[mudanca]).await.unwrap();
    assert_eq!(depois[1].rev, 2);
    banco.fechar().await;
}

#[tokio::test]
async fn arquivo_que_nao_e_banco_e_dito_estragado() {
    let caso = Caso::novo().await;
    fs::write(caso.arquivo(), "isto nao e' um banco".repeat(500)).unwrap();
    let e = Banco::abrir(&caso.arquivo()).await.unwrap_err();
    assert_eq!(e.codigo(), "banco_estragado");
}

/// Volta o banco para como a primeira versao o deixava.
const PRIMEIRA_VERSAO: &str = "DROP TABLE chaves_excluidas; DROP INDEX contatos_categoria;
    CREATE INDEX contatos_categoria ON contatos (categoria_id); DELETE FROM _sqlx_migrations WHERE version = 2;";

#[tokio::test]
async fn antes_de_mudar_a_estrutura_o_banco_e_copiado() {
    let caso = Caso::novo().await;
    caso.mexer(PRIMEIRA_VERSAO).await;
    caso.mexer(
        "INSERT INTO contatos (nome, nome_busca, telefone, cep, logradouro, bairro, cidade, cidade_busca, uf, ativo)
         VALUES ('Zz a', ' zz  a   b ', '', '', '', '', 'x', 'x  y', '', 1), ('Zz |', 'zz |  c', '', '', '', '', '', '', '', 1);
         INSERT INTO categorias (nome, nome_busca, cor, ativa)
         VALUES ('Zz g', 'zz g', 'ok', 1), ('Zz g2', 'zz  g', 'ok', 1), ('Zz h', 'zz  h', 'ok', 1)",
    )
    .await;
    let banco = caso.abrir().await;
    assert_eq!(total(&banco, "zz a b").await, 1);
    assert_eq!(total(&banco, "x y").await, 1);
    banco.fechar().await;
    let mut con = caso.por_fora().await;
    let categorias: Vec<String> =
        sqlx::query_scalar("SELECT nome_busca FROM categorias WHERE nome LIKE 'Zz%' ORDER BY id")
            .fetch_all(&mut con)
            .await
            .unwrap();
    // a segunda ficaria igual a' primeira: segue como estava
    assert_eq!(categorias, ["zz g", "zz  g", "zz h"]);
    con.close().await.unwrap();

    // a copia e' o banco de antes, inteiro, e volta a abrir
    let copia = caso.pasta.path().join("copias/t-antes-da-versao-2.db");
    let volta = tempfile::tempdir().unwrap();
    let arquivo = volta.path().join("t.db");
    fs::copy(&copia, &arquivo).unwrap();
    let mut con = SqliteConnectOptions::new()
        .filename(&arquivo)
        .connect()
        .await
        .unwrap();
    let versao: i64 = sqlx::query_scalar("SELECT MAX(version) FROM _sqlx_migrations")
        .fetch_one(&mut con)
        .await
        .unwrap();
    assert_eq!(versao, 1);
    con.close().await.unwrap();
    let banco = Banco::abrir(&arquivo).await.unwrap();
    assert_eq!(total(&banco, "").await, 47);
    banco.fechar().await;
}

#[tokio::test]
async fn sem_a_copia_a_estrutura_nao_muda() {
    let caso = Caso::novo().await;
    caso.mexer(PRIMEIRA_VERSAO).await;
    // um arquivo no lugar da pasta
    fs::write(caso.pasta.path().join("copias"), "").unwrap();
    Banco::abrir(&caso.arquivo()).await.unwrap_err();
    let mut con = caso.por_fora().await;
    let versao: i64 = sqlx::query_scalar("SELECT MAX(version) FROM _sqlx_migrations")
        .fetch_one(&mut con)
        .await
        .unwrap();
    assert_eq!(versao, 1);
    con.close().await.unwrap();
}

/// O banco que ja' tinha dado ganha a copia de hoje; ficam as 7 mais novas, e o que nao e' copia do dia nao se toca.
#[tokio::test]
async fn a_copia_do_dia_guarda_as_mais_novas() {
    let caso = Caso::novo().await;
    assert!(caso.copias().is_empty(), "banco que nasceu agora");
    let velhas: Vec<String> = (1..=9).map(|d| format!("t-2020-01-0{d}.db")).collect();
    let alheios = [
        "t-2020-01-01.db.txt",
        "t-2020-1-01.db",
        "t-antes-da-versao-2.db",
        "x-2020-01-01.db",
    ];
    caso.por_copias(&velhas.iter().map(String::as_str).collect::<Vec<_>>());
    caso.por_copias(&alheios);
    let banco = caso.abrir().await;
    contato::criar(&banco, &um("Zz Hoje")).await.unwrap();
    let hoje = copia_do_dia(&banco).await;
    banco.fechar().await;
    let mut certo: Vec<String> = alheios.map(str::to_owned).to_vec();
    certo.extend(velhas[3..].iter().cloned());
    certo.push(format!("t-{hoje}.db"));
    certo.sort();
    assert_eq!(caso.copias(), certo);

    // no mesmo dia, abrir de novo nao refaz
    let copia = caso.pasta.path().join(format!("copias/t-{hoje}.db"));
    let antes = fs::metadata(&copia).unwrap().modified().unwrap();
    let banco = caso.abrir().await;
    tokio::time::sleep(Duration::from_millis(300)).await;
    banco.fechar().await;
    assert_eq!(fs::metadata(&copia).unwrap().modified().unwrap(), antes);
    abre(&copia).await;
}

async fn abre(copia: &Path) {
    let volta = tempfile::tempdir().unwrap();
    let arquivo = volta.path().join("t.db");
    fs::copy(copia, &arquivo).unwrap();
    let banco = Banco::abrir(&arquivo).await.unwrap();
    assert!(total(&banco, "").await >= 45);
    banco.fechar().await;
}

#[tokio::test]
async fn desligada_a_copia_nao_sai_nem_apaga() {
    let caso = Caso::novo().await;
    caso.mexer("UPDATE parametros SET valor = 'nao' WHERE chave = 'copia_diaria'")
        .await;
    let velhas = ["t-2020-01-01.db", "t-2020-01-02.db"];
    caso.por_copias(&velhas);
    let banco = caso.abrir().await;
    tokio::time::sleep(Duration::from_millis(300)).await;
    banco.fechar().await;
    assert_eq!(caso.copias(), velhas);
}

/// Abre, espera a copia de hoje e fecha.
async fn copiar_hoje(caso: &Caso) -> String {
    let banco = caso.abrir().await;
    let hoje = copia_do_dia(&banco).await;
    banco.fechar().await;
    format!("t-{hoje}.db")
}

/// Voltar o banco velho e abrir de novo nao toma o lugar da copia que ja' estava guardada.
#[tokio::test]
async fn a_copia_de_antes_da_versao_nao_se_perde() {
    let caso = Caso::novo().await;
    caso.por_copias(&["t-antes-da-versao-2.db"]);
    caso.mexer(PRIMEIRA_VERSAO).await;
    caso.abrir().await.fechar().await;
    let pasta = caso.pasta.path().join("copias");
    assert_eq!(
        fs::read_to_string(pasta.join("t-antes-da-versao-2.db")).unwrap(),
        "velha"
    );
    abre(&pasta.join("t-antes-da-versao-2-copia-2.db")).await;
}

/// Sem o banco e com copias dele, nascer de novo esconderia a perda.
#[tokio::test]
async fn banco_que_sumiu_nao_nasce_de_novo_calado() {
    let caso = Caso::novo().await;
    let copia = copiar_hoje(&caso).await;
    for deixou in [None, Some("")] {
        fs::remove_file(caso.arquivo()).unwrap();
        if let Some(texto) = deixou {
            fs::write(caso.arquivo(), texto).unwrap();
        }
        let e = Banco::abrir(&caso.arquivo()).await.unwrap_err();
        assert_eq!(e.codigo(), "banco_sumiu");
        assert_eq!(caso.arquivo().exists(), deixou.is_some());
        assert_eq!(caso.copias(), [copia.as_str()]);
        // a copia no lugar resolve
        fs::copy(
            caso.pasta.path().join("copias").join(&copia),
            caso.arquivo(),
        )
        .unwrap();
        let banco = caso.abrir().await;
        assert_eq!(total(&banco, "").await, 45);
        banco.fechar().await;
    }
}

/// O relogio andou adiantado: a copia de hoje sai e fica, e as de data futura nao se tocam.
#[tokio::test]
async fn copia_com_data_futura_nao_toma_a_vez() {
    let caso = Caso::novo().await;
    let futuras: Vec<String> = (1..=7).map(|d| format!("t-2999-01-0{d}.db")).collect();
    caso.por_copias(&futuras.iter().map(String::as_str).collect::<Vec<_>>());
    let hoje = copiar_hoje(&caso).await;
    let mut certo = vec![hoje];
    certo.extend(futuras);
    assert_eq!(caso.copias(), certo);
}

/// Quantas guardar veio de uma versao mais nova: copia hoje, e nao apaga nenhuma.
#[tokio::test]
async fn quantas_guardar_desconhecido_nao_apaga() {
    let caso = Caso::novo().await;
    caso.mexer("UPDATE parametros SET valor = '60' WHERE chave = 'copias_guardadas'")
        .await;
    let velhas: Vec<String> = (10..=29).map(|d| format!("t-2020-01-{d}.db")).collect();
    caso.por_copias(&velhas.iter().map(String::as_str).collect::<Vec<_>>());
    let hoje = copiar_hoje(&caso).await;
    let mut certo = velhas;
    certo.push(hoje);
    assert_eq!(caso.copias(), certo);
}

/// O pedaco que uma copia interrompida deixou sai na proxima; o de outro banco fica.
#[tokio::test]
async fn pedaco_de_copia_velho_se_limpa() {
    let caso = Caso::novo().await;
    caso.por_copias(&[
        "t-2020-01-01.parte",
        "t-antes-da-versao-2.parte",
        "x-2020-01-01.parte",
    ]);
    let hoje = copiar_hoje(&caso).await;
    assert_eq!(caso.copias(), [hoje.as_str(), "x-2020-01-01.parte"]);
}

/// So' ha' a copia de antes da versao, porque a do dia esta' desligada: tambem e' copia de um banco que existiu.
#[tokio::test]
async fn banco_que_sumiu_se_diz_com_qualquer_copia() {
    let caso = Caso::novo().await;
    caso.por_copias(&["t-antes-da-versao-2.db"]);
    fs::remove_file(caso.arquivo()).unwrap();
    let e = Banco::abrir(&caso.arquivo()).await.unwrap_err();
    assert_eq!(e.codigo(), "banco_sumiu");
}

/// A mudanca de estrutura falha, e a pessoa tenta de novo: o banco segue como estava, e as copias nao se acumulam.
#[tokio::test]
async fn mudanca_que_falha_nao_acumula_copia() {
    let caso = Caso::novo().await;
    caso.mexer(PRIMEIRA_VERSAO).await;
    caso.mexer("CREATE TABLE chaves_excluidas (outra INTEGER)")
        .await;
    for _ in 0..3 {
        Banco::abrir(&caso.arquivo()).await.unwrap_err();
        assert!(caso.copias().is_empty());
    }
    caso.mexer("DROP TABLE chaves_excluidas").await;
    let banco = caso.abrir().await;
    assert_eq!(total(&banco, "").await, 45);
    banco.fechar().await;
}
