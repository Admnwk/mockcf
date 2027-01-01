// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! O que o aplicativo chama. O registro viaja no mesmo formato JSON da API, para a tela se montar pelo dicionario, sem
//! conhecer cada cadastro.

use std::path::{Path, PathBuf};

use flutter_rust_bridge::frb;
use mockcf_core::{Banco, Erro, categoria, contato, copia, dicionario, mascara, pagina, texto};
use serde::Serialize;
use serde::de::DeserializeOwned;

/// Recusa ou falha. A `mensagem` pode ir para a tela; o `detalhe`, so' para o registro do aparelho.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Falha {
    pub codigo: String,
    pub campo: Option<String>,
    pub mensagem: String,
    pub detalhe: Option<String>,
}

impl Falha {
    /// Algo que nao devia acontecer. A pessoa le uma frase neutra.
    fn interna(causa: impl ToString) -> Self {
        Self {
            codigo: "erro_interno".to_owned(),
            campo: None,
            mensagem: "Algo deu errado aqui dentro. Tente de novo.".to_owned(),
            detalhe: Some(causa.to_string()),
        }
    }
}

/// No aparelho ninguem alcanca a pasta do banco: o recado do nucleo, que manda trocar o arquivo, nao serve aqui.
fn recado(e: &Erro) -> String {
    match e {
        Erro::Estragado(_) => "O arquivo do banco está estragado. Feche o aplicativo e abra de novo: ele procura uma cópia para voltar.".to_owned(),
        Erro::Sumiu => "O arquivo do banco sumiu.".to_owned(),
        _ => e.to_string(),
    }
}

impl From<Erro> for Falha {
    fn from(e: Erro) -> Self {
        Self {
            codigo: e.codigo().to_owned(),
            campo: e.campo().map(str::to_owned),
            mensagem: recado(&e),
            detalhe: e.do_banco().then(|| com_causa(&e)),
        }
    }
}

/// O erro com o que esta' por tras dele.
fn com_causa(e: &dyn std::error::Error) -> String {
    let mut texto = e.to_string();
    let mut causa = e.source();
    while let Some(c) = causa {
        texto = format!("{texto}: {c}");
        causa = c.source();
    }
    texto
}

/// Roda sozinha quando a ponte abre: a falha que nao tem tela, como a da copia do dia, vai para o registro do aparelho.
#[frb(init)]
pub fn ligar_registro() {
    flutter_rust_bridge::setup_log_to_console(log::LevelFilter::Warn);
}

// ---------------------------------------------------------------- a descricao dos cadastros

pub enum TipoCampo {
    Texto,
    Telefone,
    Cep,
    Uf,
    Liga,
    Cor,
    Relacao,
    Numero,
}

impl From<dicionario::TipoCampo> for TipoCampo {
    fn from(t: dicionario::TipoCampo) -> Self {
        use dicionario::TipoCampo as De;
        match t {
            De::Texto => Self::Texto,
            De::Telefone => Self::Telefone,
            De::Cep => Self::Cep,
            De::Uf => Self::Uf,
            De::Liga => Self::Liga,
            De::Cor => Self::Cor,
            De::Relacao => Self::Relacao,
            De::Numero => Self::Numero,
        }
    }
}

pub struct Campo {
    pub nome: String,
    pub rotulo: String,
    pub grupo: String,
    pub tipo: TipoCampo,
    pub na_lista: bool,
    pub na_ficha: bool,
    pub obrigatorio: bool,
    pub maximo: Option<u32>,
    pub ajuda: Option<String>,
    pub relacao: Option<String>,
    pub opcoes: Vec<Opcao>,
}

pub struct Cadastro {
    pub nome: String,
    pub rotulo: String,
    pub novo: String,
    pub vazio: String,
    pub busca: String,
    pub campo_ativo: String,
    pub filtros: Vec<String>,
    pub campos: Vec<Campo>,
}

#[frb(sync)]
pub fn cadastros() -> Vec<Cadastro> {
    let campo = |c: dicionario::Campo| Campo {
        nome: c.nome.to_owned(),
        rotulo: c.rotulo.to_owned(),
        grupo: c.grupo.to_owned(),
        tipo: c.tipo.into(),
        na_lista: c.na_lista,
        na_ficha: c.na_ficha,
        obrigatorio: c.obrigatorio,
        maximo: c.maximo.and_then(|n| n.try_into().ok()),
        ajuda: c.ajuda.map(str::to_owned),
        relacao: c.relacao.map(str::to_owned),
        opcoes: c.opcoes.into_iter().map(Opcao::from).collect(),
    };
    dicionario::cadastros()
        .into_iter()
        .map(|c| Cadastro {
            nome: c.nome.to_owned(),
            rotulo: c.rotulo.to_owned(),
            novo: c.novo.to_owned(),
            vazio: c.vazio.to_owned(),
            busca: c.busca.to_owned(),
            campo_ativo: c.campo_ativo.to_owned(),
            filtros: c.filtros.into_iter().map(str::to_owned).collect(),
            campos: c.campos.into_iter().map(campo).collect(),
        })
        .collect()
}

// ---------------------------------------------------------------- regras puras que a tela usa ao desenhar

#[frb(sync)]
pub fn versao() -> String {
    env!("CARGO_PKG_VERSION").to_owned()
}

#[frb(sync)]
pub fn limpar(texto: &str) -> String {
    texto::limpar(texto)
}

#[frb(sync)]
pub fn chave_busca(texto: &str) -> String {
    texto::chave_busca(texto)
}

#[frb(sync)]
pub fn formatar_telefone(digitos: &str) -> String {
    mascara::formatar_telefone(digitos)
}

#[frb(sync)]
pub fn formatar_cep(digitos: &str) -> String {
    mascara::formatar_cep(digitos)
}

#[frb(sync)]
pub fn telefone_inteiro(texto: &str) -> Option<String> {
    mascara::telefone_inteiro(texto)
}

#[frb(sync)]
pub fn cep_inteiro(texto: &str) -> Option<String> {
    mascara::cep_inteiro(texto)
}

#[frb(sync)]
pub fn par_da_relacao(campo: &str, sufixo: &str) -> String {
    dicionario::par_da_relacao(campo, sufixo)
}

#[frb(sync)]
pub fn pagina_da_posicao(posicao: i64, por_pagina: i64) -> i64 {
    pagina::da_posicao(posicao, por_pagina)
}

/// O primeiro e o ultimo numero de linha da pagina, contando do comeco da lista.
#[frb(sync)]
pub fn faixa(pagina: i64, por_pagina: i64, itens: u32) -> (i64, i64) {
    pagina::faixa(pagina, por_pagina, itens as usize)
}

// ---------------------------------------------------------------- o que viaja

/// O que a pessoa esta' vendo na lista.
#[derive(Debug, Clone, Default)]
pub struct Filtro {
    pub q: String,
    pub so_ativos: bool,
    pub categoria_id: Option<i64>,
}

impl From<Filtro> for contato::Filtro {
    fn from(f: Filtro) -> Self {
        Self {
            q: f.q,
            categoria_id: f.categoria_id,
            so_ativos: f.so_ativos,
        }
    }
}

impl From<Filtro> for categoria::Filtro {
    fn from(f: Filtro) -> Self {
        Self {
            q: f.q,
            so_ativos: f.so_ativos,
        }
    }
}

/// Uma pagina da lista. Cada item e' um registro em JSON.
pub struct Lista {
    pub itens: Vec<String>,
    pub total: i64,
    pub pagina: i64,
    pub por_pagina: i64,
    pub paginas: i64,
}

pub struct Vizinhos {
    pub primeiro: Option<i64>,
    pub anterior: Option<i64>,
    pub proximo: Option<i64>,
    pub ultimo: Option<i64>,
    pub posicao: Option<i64>,
    pub total: i64,
}

pub struct Cep {
    pub cep: String,
    pub logradouro: String,
    pub bairro: String,
    pub cidade: String,
    pub uf: String,
}

pub enum TipoParametro {
    Texto,
    Opcao,
    Liga,
}

pub struct Opcao {
    pub valor: String,
    pub rotulo: String,
}

impl From<mockcf_core::parametro::Opcao> for Opcao {
    fn from(o: mockcf_core::parametro::Opcao) -> Self {
        Self {
            valor: o.valor,
            rotulo: o.rotulo,
        }
    }
}

pub struct Parametro {
    pub chave: String,
    pub guia: String,
    pub titulo: String,
    pub explicacao: String,
    pub tipo: TipoParametro,
    pub maximo: Option<u32>,
    pub opcoes: Vec<Opcao>,
    pub padrao: String,
    pub valor: String,
    pub rev: i64,
}

impl From<mockcf_core::parametro::Parametro> for Parametro {
    fn from(p: mockcf_core::parametro::Parametro) -> Self {
        use mockcf_core::parametro::Tipo as De;
        Self {
            chave: p.chave,
            guia: p.guia,
            titulo: p.titulo,
            explicacao: p.explicacao,
            tipo: match p.tipo {
                De::Texto => TipoParametro::Texto,
                De::Opcao => TipoParametro::Opcao,
                De::Liga => TipoParametro::Liga,
            },
            maximo: p.maximo.and_then(|n| n.try_into().ok()),
            opcoes: p.opcoes.into_iter().map(Opcao::from).collect(),
            padrao: p.padrao,
            valor: p.valor,
            rev: p.rev,
        }
    }
}

pub struct Mudanca {
    pub chave: String,
    pub valor: String,
    pub rev: i64,
}

pub struct Resumo {
    pub contatos: i64,
    pub ativos: i64,
    pub categorias: i64,
    /// O dia da copia mais nova do banco, como `2026-12-31`.
    pub ultima_copia: Option<String>,
}

fn em_json(v: impl Serialize) -> Result<String, Falha> {
    serde_json::to_string(&v).map_err(Falha::interna)
}

fn de_json<T: DeserializeOwned>(corpo: &str) -> Result<T, Falha> {
    serde_json::from_str(corpo).map_err(Falha::interna)
}

fn em_lista<T: Serialize>(l: pagina::Lista<T>) -> Result<Lista, Falha> {
    Ok(Lista {
        itens: l.itens.iter().map(em_json).collect::<Result<_, _>>()?,
        total: l.total,
        pagina: l.pagina,
        por_pagina: l.por_pagina,
        paginas: l.paginas,
    })
}

enum Qual {
    Contatos,
    Categorias,
}

/// O cadastro pelo nome que ele tem no dicionario.
fn qual(cadastro: &str) -> Result<Qual, Falha> {
    match cadastro {
        "contatos" => Ok(Qual::Contatos),
        "categorias" => Ok(Qual::Categorias),
        outro => Err(Falha::interna(format!("cadastro desconhecido: {outro}"))),
    }
}

// ---------------------------------------------------------------- o banco aberto

/// Uma copia do banco que abre e esta' inteira.
pub struct Copia {
    pub nome: String,
    /// Quando ela saiu, na hora do aparelho: `2026-12-31 14:05`.
    pub quando: String,
}

fn arquivo(pasta: &str) -> PathBuf {
    Path::new(pasta).join("mockcf.db")
}

/// A copia mais nova que serve para voltar o banco que nao abre. Vazio: nenhuma serve.
pub async fn copia_para_voltar(pasta: String) -> Result<Option<Copia>, Falha> {
    let c = copia::para_voltar(&arquivo(&pasta)).await?;
    Ok(c.map(|c| Copia {
        nome: c.nome,
        quando: c.quando,
    }))
}

/// Poe a copia no lugar do banco, que fica guardado. So' com o banco fechado. `false`: nao foi preciso.
pub async fn voltar_copia(pasta: String, nome: String) -> Result<bool, Falha> {
    Ok(copia::voltar(&arquivo(&pasta), &nome).await?)
}

/// O banco aberto. O pedido que comecou vai ate' o fim mesmo que a tela desista de esperar: gravacao nao fica pela metade.
#[frb(opaque)]
pub struct Nucleo {
    banco: Banco,
}

impl Nucleo {
    /// Abre, ou cria com os dados de exemplo, o banco na `pasta`. O estragado nao abre: so' ao abrir se volta uma copia, e o
    /// estrago que aparecesse mais tarde, no meio do uso, nao teria saida.
    pub async fn abrir(pasta: String) -> Result<Nucleo, Falha> {
        let banco = Banco::abrir_conferido(&arquivo(&pasta)).await?;
        Ok(Nucleo { banco })
    }

    pub async fn fechar(&self) {
        self.banco.fechar().await;
    }

    /// Sem `por_pagina`, vale o parametro do sistema.
    pub async fn listar(
        &self,
        cadastro: String,
        filtro: Filtro,
        por_pagina: Option<i64>,
        pagina: i64,
    ) -> Result<Lista, Falha> {
        let b = &self.banco;
        let por_pagina = match por_pagina {
            Some(n) => n,
            None => mockcf_core::parametro::por_pagina(b).await?,
        };
        match qual(&cadastro)? {
            Qual::Contatos => {
                em_lista(contato::listar(b, &filtro.into(), por_pagina, pagina).await?)
            }
            Qual::Categorias => {
                em_lista(categoria::listar(b, &filtro.into(), por_pagina, pagina).await?)
            }
        }
    }

    pub async fn registro(&self, cadastro: String, id: i64) -> Result<String, Falha> {
        match qual(&cadastro)? {
            Qual::Contatos => em_json(contato::abrir(&self.banco, id).await?),
            Qual::Categorias => em_json(categoria::abrir(&self.banco, id).await?),
        }
    }

    pub async fn vizinhos(
        &self,
        cadastro: String,
        id: i64,
        filtro: Filtro,
    ) -> Result<Vizinhos, Falha> {
        let v = match qual(&cadastro)? {
            Qual::Contatos => contato::vizinhos(&self.banco, id, &filtro.into()).await?,
            Qual::Categorias => categoria::vizinhos(&self.banco, id, &filtro.into()).await?,
        };
        Ok(Vizinhos {
            primeiro: v.primeiro,
            anterior: v.anterior,
            proximo: v.proximo,
            ultimo: v.ultimo,
            posicao: v.posicao,
            total: v.total,
        })
    }

    /// Cria (`id` vazio, `corpo` com a `chave` do pedido) ou altera (`corpo` com a `rev` que a pessoa estava vendo).
    pub async fn salvar(
        &self,
        cadastro: String,
        id: Option<i64>,
        corpo: String,
    ) -> Result<String, Falha> {
        let b = &self.banco;
        match qual(&cadastro)? {
            Qual::Contatos => {
                let e: contato::Entrada = de_json(&corpo)?;
                em_json(match id {
                    Some(id) => contato::alterar(b, id, &e).await?,
                    None => contato::criar(b, &e).await?.0,
                })
            }
            Qual::Categorias => {
                let e: categoria::Entrada = de_json(&corpo)?;
                em_json(match id {
                    Some(id) => categoria::alterar(b, id, &e).await?,
                    None => categoria::criar(b, &e).await?.0,
                })
            }
        }
    }

    pub async fn excluir(&self, cadastro: String, id: i64, rev: i64) -> Result<(), Falha> {
        match qual(&cadastro)? {
            Qual::Contatos => contato::excluir(&self.banco, id, rev).await?,
            Qual::Categorias => categoria::excluir(&self.banco, id, rev).await?,
        }
        Ok(())
    }

    pub async fn cep(&self, cep: String) -> Result<Cep, Falha> {
        let c = mockcf_core::cep::buscar(&self.banco, &cep).await?;
        Ok(Cep {
            cep: c.cep,
            logradouro: c.logradouro,
            bairro: c.bairro,
            cidade: c.cidade,
            uf: c.uf,
        })
    }

    pub async fn parametros(&self) -> Result<Vec<Parametro>, Falha> {
        let lista = mockcf_core::parametro::listar(&self.banco).await?;
        Ok(lista.into_iter().map(Parametro::from).collect())
    }

    /// Grava tudo ou nada, e devolve como ficaram.
    pub async fn gravar_parametros(&self, mudancas: Vec<Mudanca>) -> Result<Vec<Parametro>, Falha> {
        let mudancas: Vec<_> = mudancas
            .into_iter()
            .map(|m| mockcf_core::parametro::Mudanca {
                chave: m.chave,
                valor: m.valor,
                rev: m.rev,
            })
            .collect();
        let lista = mockcf_core::parametro::gravar(&self.banco, &mudancas).await?;
        Ok(lista.into_iter().map(Parametro::from).collect())
    }

    pub async fn resumo(&self) -> Result<Resumo, Falha> {
        let r = mockcf_core::resumo::ler(&self.banco).await?;
        Ok(Resumo {
            contatos: r.contatos,
            ativos: r.ativos,
            categorias: r.categorias,
            ultima_copia: r.ultima_copia,
        })
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    /// O que a pessoa le nunca traz o detalhe do banco; o detalhe vai a' parte, com a causa.
    #[tokio::test]
    async fn banco_que_nao_abre_explica_sem_vazar() {
        let pasta = tempfile::tempdir().unwrap();
        std::fs::write(
            pasta.path().join("mockcf.db"),
            "isto nao e' um banco".repeat(500),
        )
        .unwrap();
        let f = Nucleo::abrir(pasta.path().to_str().unwrap().to_owned())
            .await
            .err()
            .unwrap();
        assert_eq!(f.codigo, "banco_estragado");
        assert!(!f.mensagem.contains("not a database"), "{}", f.mensagem);
        // no aparelho nao ha' como trocar o arquivo: o recado nao pode mandar
        assert!(!f.mensagem.contains("-wal"), "{}", f.mensagem);
        assert!(f.detalhe.unwrap().contains("not a database"));
        let nenhuma = copia_para_voltar(pasta.path().to_str().unwrap().to_owned()).await;
        assert!(nenhuma.unwrap().is_none());
    }

    #[tokio::test]
    async fn recusa_diz_o_campo_e_nao_tem_detalhe() {
        let pasta = tempfile::tempdir().unwrap();
        let n = Nucleo::abrir(pasta.path().to_str().unwrap().to_owned())
            .await
            .unwrap();
        let corpo = r#"{"nome":"Z","cor":"ok","ativa":true}"#.to_owned();
        let f = n
            .salvar("categorias".to_owned(), None, corpo)
            .await
            .err()
            .unwrap();
        assert_eq!(
            (f.codigo.as_str(), f.campo.as_deref()),
            ("nome_curto", Some("nome"))
        );
        assert_eq!(f.detalhe, None);
        // campo esquecido nao vira valor vazio
        let corpo = r#"{"nome":"Zz","ativa":true}"#.to_owned();
        let f = n
            .salvar("categorias".to_owned(), None, corpo)
            .await
            .err()
            .unwrap();
        assert_eq!(f.codigo, "erro_interno");
        assert!(f.detalhe.unwrap().contains("cor"));
        n.fechar().await;
    }

    #[test]
    fn todo_cadastro_do_dicionario_tem_quem_responda() {
        for c in cadastros() {
            assert!(qual(&c.nome).is_ok(), "{}", c.nome);
        }
        assert!(qual("nada").is_err());
    }
}
