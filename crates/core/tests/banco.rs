// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! O arquivo do banco: preso por outro programa, de outra versao, estragado, e as copias dele.

#![allow(clippy::expect_used, clippy::panic, clippy::unwrap_used)]

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};

use mockcf_core::contato::{self, Filtro};
use mockcf_core::{Banco, copia, parametro, resumo};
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

/// Uma velha que nao se apaga (aqui, uma pasta com o nome dela) nao impede as outras de sair, nem hoje nem amanha.
#[tokio::test]
async fn copia_velha_presa_nao_segura_as_outras() {
    let caso = Caso::novo().await;
    let velhas: Vec<String> = (2..=9).map(|d| format!("t-2020-01-0{d}.db")).collect();
    caso.por_copias(&velhas.iter().map(String::as_str).collect::<Vec<_>>());
    let presa = caso.pasta.path().join("copias/t-2020-01-01.db");
    fs::create_dir(&presa).unwrap();
    let hoje = copiar_hoje(&caso).await;
    let mut certo = vec!["t-2020-01-01.db".to_owned()];
    certo.extend(velhas[2..].iter().cloned());
    certo.push(hoje);
    assert_eq!(caso.copias(), certo);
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

impl Caso {
    fn copia(&self, nome: &str) -> PathBuf {
        self.pasta.path().join("copias").join(nome)
    }

    /// Os arquivos ao lado do banco. A trava fica: e' so' a vez de abrir.
    fn ao_lado(&self) -> Vec<String> {
        let mut nomes: Vec<_> = fs::read_dir(self.pasta.path())
            .unwrap()
            .map(|i| i.unwrap().file_name().into_string().unwrap())
            .filter(|n| !n.ends_with(".trava") && n != "copias")
            .collect();
        nomes.sort();
        nomes
    }

    /// Um banco com copias de dias diferentes, cada uma com um contato a mais que a anterior, e depois estragado.
    async fn com_copias(dias: &[&str]) -> Self {
        let caso = Self::novo().await;
        caso.mexer("UPDATE parametros SET valor = 'nao' WHERE chave = 'copia_diaria'")
            .await;
        fs::create_dir_all(caso.pasta.path().join("copias")).unwrap();
        let mut hora = SystemTime::now() - Duration::from_secs(3600 * 24 * 30);
        for dia in dias {
            let banco = caso.abrir().await;
            contato::criar(&banco, &um(&format!("Zz {dia}")))
                .await
                .unwrap();
            banco.fechar().await;
            let copia = caso.copia(&format!("t-{dia}.db"));
            fs::copy(caso.arquivo(), &copia).unwrap();
            datar(&copia, hora);
            hora += Duration::from_secs(3600 * 24);
        }
        caso.estragar();
        caso
    }

    fn estragar(&self) {
        fs::write(self.arquivo(), ESTRAGADO.repeat(500)).unwrap();
    }

    async fn oferecida(&self) -> Option<String> {
        copia::para_voltar(&self.arquivo())
            .await
            .unwrap()
            .map(|c| c.nome)
    }
}

const ESTRAGADO: &str = "isto nao e' um banco";

fn datar(arquivo: &Path, quando: SystemTime) {
    fs::File::options()
        .write(true)
        .open(arquivo)
        .unwrap()
        .set_modified(quando)
        .unwrap();
}

/// O banco estragado volta como estava na copia, e o que estava la' fica guardado, com o `-wal` dele.
#[tokio::test]
async fn banco_estragado_volta_a_copia_mais_nova() {
    let caso = Caso::com_copias(&["2026-01-01", "2026-01-02"]).await;
    fs::write(caso.pasta.path().join("t.db-wal"), "resto").unwrap();
    fs::write(caso.pasta.path().join("t.db-shm"), "resto").unwrap();
    let c = copia::para_voltar(&caso.arquivo()).await.unwrap().unwrap();
    assert_eq!(c.nome, "t-2026-01-02.db");
    // `AAAA-MM-DD HH:MM`
    assert_eq!((c.quando.len(), &c.quando[10..11]), (16, " "));
    assert!(copia::voltar(&caso.arquivo(), &c.nome).await.unwrap());
    assert_eq!(caso.ao_lado(), ["t.db"]);
    assert_eq!(
        caso.copias(),
        [
            "t-2026-01-01.db",
            "t-2026-01-02.db",
            "t-estragado-1.db",
            "t-estragado-1.db-wal"
        ]
    );
    let guardado = fs::read_to_string(caso.copia("t-estragado-1.db")).unwrap();
    assert!(guardado.starts_with(ESTRAGADO));
    assert_eq!(
        fs::read_to_string(caso.copia("t-estragado-1.db-wal")).unwrap(),
        "resto"
    );
    let banco = caso.abrir().await;
    assert_eq!(total(&banco, "zz").await, 2);
    contato::criar(&banco, &um("Zz Depois")).await.unwrap();
    banco.fechar().await;

    // de novo, com o banco bom: o toque repetido nao o troca
    assert!(!copia::voltar(&caso.arquivo(), &c.nome).await.unwrap());
    let banco = caso.abrir().await;
    assert_eq!(total(&banco, "zz").await, 3);
    banco.fechar().await;
    // e o segundo estragado nao toma o lugar do primeiro
    caso.estragar();
    copia::voltar(&caso.arquivo(), &c.nome).await.unwrap();
    assert!(caso.copias().contains(&"t-estragado-2.db".to_owned()));
}

/// A copia estragada, cortada, de versao mais nova ou que nao e' nossa nunca e' oferecida, nem entra se for pedida.
#[tokio::test]
async fn copia_que_nao_serve_da_a_vez_a_anterior() {
    let dias = [
        "2026-01-01",
        "2026-01-02",
        "2026-01-03",
        "2026-01-04",
        "2026-01-05",
    ];
    let caso = Caso::com_copias(&dias).await;
    fs::write(caso.copia("t-2026-01-05.db"), ESTRAGADO.repeat(500)).unwrap();
    // cortada no meio: o comeco ainda se le
    let quatro = caso.copia("t-2026-01-04.db");
    let inteira = fs::read(&quatro).unwrap();
    fs::write(&quatro, &inteira[..inteira.len() / 2]).unwrap();
    let tres = caso.copia("t-2026-01-03.db");
    let mut con = SqliteConnectOptions::new()
        .filename(&tres)
        .connect()
        .await
        .unwrap();
    sqlx::raw_sql(
        "INSERT INTO _sqlx_migrations (version, description, success, checksum, execution_time)
         VALUES (99, 'futuro', 1, x'00', 0)",
    )
    .execute(&mut con)
    .await
    .unwrap();
    con.close().await.unwrap();
    let dois = caso.copia("t-2026-01-02.db");
    fs::remove_file(&dois).unwrap();
    let mut con = SqliteConnectOptions::new()
        .filename(&dois)
        .create_if_missing(true)
        .connect()
        .await
        .unwrap();
    sqlx::raw_sql("CREATE TABLE outra (x)")
        .execute(&mut con)
        .await
        .unwrap();
    con.close().await.unwrap();

    assert_eq!(caso.oferecida().await.as_deref(), Some("t-2026-01-01.db"));
    for ruim in &dias[1..] {
        copia::voltar(&caso.arquivo(), &format!("t-{ruim}.db"))
            .await
            .unwrap_err();
        // recusada, nada saiu do lugar
        assert_eq!(caso.ao_lado(), ["t.db"], "{ruim}");
        assert_eq!(caso.copias().len(), dias.len(), "{ruim}");
    }
    fs::remove_file(caso.copia("t-2026-01-01.db")).unwrap();
    // sobra uma de versao mais nova, que pode estar boa: "nenhuma serve" levaria a pessoa a apagar tudo
    let e = copia::para_voltar(&caso.arquivo()).await.unwrap_err();
    assert_eq!(e.codigo(), "banco_mais_novo");
    fs::remove_file(tres).unwrap();
    assert_eq!(caso.oferecida().await, None);
}

/// Sem o banco, so' o `-wal` dele se guarda: a volta seguinte nao o cobre, nem o junta a outro banco.
#[tokio::test]
async fn o_wal_guardado_sozinho_nao_se_perde() {
    let caso = Caso::com_copias(&["2026-01-01"]).await;
    let wal = caso.pasta.path().join("t.db-wal");
    fs::remove_file(caso.arquivo()).unwrap();
    fs::write(&wal, "primeiro").unwrap();
    copia::voltar(&caso.arquivo(), "t-2026-01-01.db")
        .await
        .unwrap();
    caso.estragar();
    fs::write(&wal, "segundo").unwrap();
    copia::voltar(&caso.arquivo(), "t-2026-01-01.db")
        .await
        .unwrap();
    let ler = |n: &str| fs::read_to_string(caso.copia(n)).unwrap();
    assert_eq!(ler("t-estragado-1.db-wal"), "primeiro");
    assert_eq!(ler("t-estragado-2.db-wal"), "segundo");
    assert!(!caso.copia("t-estragado-1.db").exists());
}

#[tokio::test]
async fn sem_copia_nao_ha_o_que_oferecer() {
    let caso = Caso::novo().await;
    caso.estragar();
    assert_eq!(caso.oferecida().await, None);
    // so' o nome de uma copia vale
    fs::write(caso.pasta.path().join("fora.db"), "x").unwrap();
    for nome in ["t-2026-01-01.db", "../fora.db", ""] {
        let e = copia::voltar(&caso.arquivo(), nome).await.unwrap_err();
        assert_eq!(e.codigo(), "nao_encontrado", "{nome}");
    }
}

/// A de antes de mudar a estrutura tambem conta; a que diz ter saido depois de agora so' vale na falta de outra.
#[tokio::test]
async fn a_mais_nova_e_a_que_saiu_por_ultimo() {
    let caso = Caso::com_copias(&["2026-01-01", "2026-01-02"]).await;
    let antes = caso.copia("t-antes-da-versao-2.db");
    fs::copy(caso.copia("t-2026-01-01.db"), &antes).unwrap();
    datar(&antes, SystemTime::now() - Duration::from_secs(60));
    assert_eq!(
        caso.oferecida().await.as_deref(),
        Some("t-antes-da-versao-2.db")
    );
    datar(
        &antes,
        SystemTime::now() + Duration::from_secs(3600 * 24 * 400),
    );
    assert_eq!(caso.oferecida().await.as_deref(), Some("t-2026-01-02.db"));
}

/// A luz acabou em cada ponto da troca: ao abrir de novo ha' um banco, ou a volta ainda se oferece.
#[tokio::test]
async fn queda_no_meio_da_volta_nao_deixa_sem_banco() {
    let copia = "t-2026-01-01.db";
    // antes de trocar: o estragado continua no lugar, e o que sobrou da volta sai
    for sobra in ["t.volta-parte", "t.volta"] {
        let caso = Caso::com_copias(&["2026-01-01"]).await;
        fs::copy(caso.copia(copia), caso.pasta.path().join(sobra)).unwrap();
        let e = Banco::abrir(&caso.arquivo()).await.unwrap_err();
        assert_eq!(e.codigo(), "banco_estragado");
        assert_eq!(caso.ao_lado(), ["t.db"], "{sobra}");
        assert_eq!(caso.oferecida().await.as_deref(), Some(copia));
    }
    // o estragado ja' saiu, e a copia ainda nao entrou: quem abre termina
    for com_wal in [true, false] {
        let caso = Caso::com_copias(&["2026-01-01"]).await;
        fs::copy(caso.copia(copia), caso.pasta.path().join("t.volta")).unwrap();
        fs::rename(caso.arquivo(), caso.copia("t-estragado-1.db")).unwrap();
        if com_wal {
            fs::write(caso.pasta.path().join("t.db-wal"), "resto").unwrap();
        }
        let banco = caso.abrir().await;
        assert_eq!(total(&banco, "zz").await, 1);
        banco.fechar().await;
        assert_eq!(caso.ao_lado(), ["t.db"]);
        assert_eq!(
            caso.copias().contains(&"t-estragado-2.db-wal".to_owned()),
            com_wal
        );
    }
}

/// O estrago no meio do arquivo nao impede de abrir: so' quem confere o acha.
#[tokio::test]
async fn estrago_no_meio_do_banco_se_acha_ao_abrir_conferido() {
    let caso = Caso::novo().await;
    let banco = Banco::abrir_conferido(&caso.arquivo()).await.unwrap();
    banco.fechar().await;
    // fechado logo, a copia de hoje pode ter saido ou nao
    for n in caso.copias() {
        fs::remove_file(caso.copia(&n)).unwrap();
    }
    let velhas: Vec<String> = (1..=7).map(|d| format!("t-2020-01-0{d}.db")).collect();
    caso.por_copias(&velhas.iter().map(String::as_str).collect::<Vec<_>>());
    let mut con = caso.por_fora().await;
    let pagina: i64 =
        sqlx::query_scalar("SELECT rootpage FROM sqlite_master WHERE name = 'contatos_categoria'")
            .fetch_one(&mut con)
            .await
            .unwrap();
    let tamanho: i64 = sqlx::query_scalar("PRAGMA page_size")
        .fetch_one(&mut con)
        .await
        .unwrap();
    con.close().await.unwrap();
    let mut bytes = fs::read(caso.arquivo()).unwrap();
    let inicio = usize::try_from((pagina - 1) * tamanho).unwrap();
    bytes[inicio..inicio + 200].fill(0xAA);
    fs::write(caso.arquivo(), bytes).unwrap();
    let e = Banco::abrir_conferido(&caso.arquivo()).await.unwrap_err();
    assert_eq!(e.codigo(), "banco_estragado");
    tokio::time::sleep(Duration::from_millis(500)).await;
    assert_eq!(caso.copias(), velhas);
}

/// O valor que a tabela nao aceita passa para a copia: sem conferir antes, ela tomaria a vez da mais velha das boas.
#[tokio::test]
async fn banco_estragado_que_se_deixa_copiar_nao_tira_a_vez_de_uma_boa() {
    let caso = Caso::novo().await;
    caso.mexer("PRAGMA ignore_check_constraints = ON; UPDATE contatos SET ativo = 7 WHERE id = 1")
        .await;
    let velhas: Vec<String> = (1..=7).map(|d| format!("t-2020-01-0{d}.db")).collect();
    caso.por_copias(&velhas.iter().map(String::as_str).collect::<Vec<_>>());
    let e = Banco::abrir_conferido(&caso.arquivo()).await.unwrap_err();
    assert_eq!(e.codigo(), "banco_estragado");
    tokio::time::sleep(Duration::from_millis(500)).await;
    assert_eq!(caso.copias(), velhas);
    // sem conferir, ele abre e a copia sai: e' o que se evita
    copiar_hoje(&caso).await;
    assert!(!caso.copias().contains(&velhas[0]));
}

/// Fechar com a copia do dia ainda saindo: o banco fica num arquivo so', e quem o levar para outro lugar leva tudo.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn fechar_durante_a_copia_junta_o_wal() {
    for _ in 0..5 {
        let caso = Caso::novo().await;
        let banco = caso.abrir().await;
        contato::criar(&banco, &um("Zz Fim")).await.unwrap();
        banco.fechar().await;
        assert_eq!(caso.ao_lado(), ["t.db"]);
    }
}
