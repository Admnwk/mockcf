// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Duas gravacoes ao mesmo tempo, num banco de arquivo com varias conexoes: so' uma pode ganhar.

#![allow(clippy::expect_used, clippy::panic, clippy::unwrap_used)]

use mockcf_core::categoria::{self, Cor};
use mockcf_core::contato::{self, Filtro};
use mockcf_core::{Banco, Erro};
use tempfile::TempDir;
use tokio::task::JoinSet;

const JUNTOS: usize = 8;

async fn novo() -> (Banco, TempDir) {
    let pasta = tempfile::tempdir().unwrap();
    let banco = Banco::abrir(&pasta.path().join("t.db")).await.unwrap();
    (banco, pasta)
}

fn categoria(nome: &str, rev: Option<i64>) -> categoria::Entrada {
    categoria::Entrada {
        nome: nome.to_owned(),
        cor: Cor::Ok,
        ativa: true,
        chave: None,
        rev,
    }
}

fn contato(nome: &str, categoria_id: Option<i64>) -> contato::Entrada {
    contato::Entrada {
        nome: nome.to_owned(),
        telefone: String::new(),
        cep: String::new(),
        logradouro: String::new(),
        bairro: String::new(),
        cidade: String::new(),
        uf: String::new(),
        categoria_id,
        ativo: true,
        chave: None,
        rev: None,
    }
}

/// Separa quem ganhou de quem perdeu; quem perdeu tem de ter perdido pelo motivo certo.
async fn placar<T: Send + 'static>(mut tarefas: JoinSet<Result<T, Erro>>, motivo: &str) -> Vec<T> {
    let mut ganhou = Vec::new();
    while let Some(r) = tarefas.join_next().await {
        match r.unwrap() {
            Ok(v) => ganhou.push(v),
            Err(e) => assert_eq!(e.codigo(), motivo, "{e:?}"),
        }
    }
    ganhou
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn da_mesma_versao_so_uma_alteracao_grava() {
    let (banco, _pasta) = novo().await;
    let (c, _) = categoria::criar(&banco, &categoria("Zz Base", None))
        .await
        .unwrap();
    let mut tarefas = JoinSet::new();
    for i in 0..JUNTOS {
        let banco = banco.clone();
        tarefas.spawn(async move {
            categoria::alterar(&banco, c.id, &categoria(&format!("Zz {i:02}"), Some(c.rev))).await
        });
    }
    let ganhou = placar(tarefas, "rev_antiga").await;
    assert_eq!(ganhou.len(), 1);
    assert_eq!(categoria::abrir(&banco, c.id).await.unwrap(), ganhou[0]);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn o_mesmo_nome_de_categoria_entra_uma_vez() {
    let (banco, _pasta) = novo().await;
    let mut tarefas = JoinSet::new();
    for _ in 0..JUNTOS {
        let banco = banco.clone();
        tarefas.spawn(async move { categoria::criar(&banco, &categoria("Zz Igual", None)).await });
    }
    assert_eq!(placar(tarefas, "categoria_repetida").await.len(), 1);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_mesma_chave_cria_um_contato_so() {
    let (banco, _pasta) = novo().await;
    let mut tarefas = JoinSet::new();
    for _ in 0..JUNTOS {
        let banco = banco.clone();
        tarefas.spawn(async move {
            let mut e = contato("Zz Repetido", None);
            e.chave = Some("chave-0001".to_owned());
            contato::criar(&banco, &e).await
        });
    }
    let todos = placar(tarefas, "nenhum erro esperado").await;
    assert_eq!(todos.len(), JUNTOS);
    assert_eq!(todos.iter().filter(|(_, novo)| *novo).count(), 1);
    assert!(todos.iter().all(|(c, _)| c.id == todos[0].0.id));
}

/// Usar a categoria e excluir a categoria ao mesmo tempo: nunca sobra contato apontando para o que nao existe.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_categoria_nao_some_debaixo_do_contato() {
    let (banco, _pasta) = novo().await;
    for i in 0..JUNTOS {
        let (g, _) = categoria::criar(&banco, &categoria(&format!("Zz Some {i}"), None))
            .await
            .unwrap();
        let (b1, b2) = (banco.clone(), banco.clone());
        let usa =
            tokio::spawn(async move { contato::criar(&b1, &contato("Zz Usa", Some(g.id))).await });
        let some = tokio::spawn(async move { categoria::excluir(&b2, g.id, g.rev).await });
        match (usa.await.unwrap(), some.await.unwrap()) {
            (Ok(_), Err(e)) => assert_eq!(e.codigo(), "categoria_em_uso"),
            (Err(e), Ok(())) => assert_eq!(e.codigo(), "categoria_inexistente"),
            outro => panic!("os dois ganharam ou os dois perderam: {outro:?}"),
        }
    }
}

#[tokio::test]
async fn reabrir_nao_traz_de_volta_o_exemplo_apagado() {
    let (banco, pasta) = novo().await;
    let f = Filtro {
        q: "Abel".to_owned(),
        ..Filtro::default()
    };
    let abel = contato::listar(&banco, &f, 10, 1)
        .await
        .unwrap()
        .itens
        .remove(0);
    contato::excluir(&banco, abel.id, abel.rev).await.unwrap();
    banco.fechar().await;
    let banco = Banco::abrir(&pasta.path().join("t.db")).await.unwrap();
    assert_eq!(contato::listar(&banco, &f, 10, 1).await.unwrap().total, 0);
}

/// O programa aberto duas vezes seguidas na primeira vez: um cria as tabelas, os outros esperam e acham tudo pronto.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn abrir_junto_um_banco_novo_nao_derruba_ninguem() {
    for _ in 0..10 {
        let pasta = tempfile::tempdir().unwrap();
        let arquivo = pasta.path().join("t.db");
        let mut juntos = JoinSet::new();
        for _ in 0..4 {
            let arquivo = arquivo.clone();
            juntos.spawn(async move { Banco::abrir(&arquivo).await });
        }
        for aberto in juntos.join_all().await {
            let banco = aberto.unwrap();
            let filtro = Filtro::default();
            let lista = contato::listar(&banco, &filtro, 10, 1).await.unwrap();
            assert_eq!(lista.total, 45);
            banco.fechar().await;
        }
    }
}
