// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! A ponte entre a janela e o nucleo. A tela pede e aguarda sem travar: o banco roda no tokio, e a janela tem o proprio
//! laco. Os registros viajam no mesmo formato JSON da API, para a tela se montar pelo dicionario, sem conhecer cada cadastro.

use std::fmt::Display;
use std::path::Path;

use mockcf_core::categoria::{self, Categoria, Cor};
use mockcf_core::cep::{self, Cep};
use mockcf_core::dicionario::{self, Cadastro};
use mockcf_core::pagina::{Lista, Vizinhos};
use mockcf_core::{Banco, Erro, Resultado, contato, parametro};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value};
use tokio::runtime::Handle;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Qual {
    Contatos,
    Categorias,
}

impl Qual {
    pub const TODOS: [Self; 2] = [Self::Contatos, Self::Categorias];

    /// O nome do cadastro no dicionario.
    pub fn nome(self) -> &'static str {
        match self {
            Self::Contatos => "contatos",
            Self::Categorias => "categorias",
        }
    }

    pub fn descricao(self) -> Option<Cadastro> {
        dicionario::cadastros()
            .into_iter()
            .find(|c| c.nome == self.nome())
    }
}

/// O que deu errado, pronto para a tela. O detalhe interno ja' foi para o registro.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Falha {
    pub codigo: &'static str,
    pub campo: Option<&'static str>,
    pub mensagem: String,
}

impl Falha {
    /// O programa foi chamado com uma opcao que nao existe.
    pub fn uso() -> Self {
        Self {
            codigo: "uso",
            campo: None,
            mensagem: "Opção desconhecida. O uso é: mockcf-gpui --dados PASTA".to_owned(),
        }
    }

    /// A chave do pedido ja' criou um registro que nao e' o desta tela: criar outro e' decisao da pessoa, com chave nova.
    pub fn chave_gasta(&self) -> bool {
        matches!(self.codigo, "chave_usada" | "chave_excluida")
    }

    /// Algo que nao devia acontecer. A causa vai para o registro; a pessoa le uma frase neutra.
    pub fn interna(causa: impl Display) -> Self {
        tracing::error!("falha interna: {causa}");
        Self {
            codigo: "erro_interno",
            campo: None,
            mensagem: "Algo deu errado aqui dentro. Tente de novo.".to_owned(),
        }
    }
}

impl From<Erro> for Falha {
    fn from(e: Erro) -> Self {
        if e.do_banco() {
            tracing::error!("{}", com_causa(&e));
        }
        Self {
            codigo: e.codigo(),
            campo: e.campo(),
            mensagem: e.to_string(),
        }
    }
}

/// O erro com o que esta' por tras dele: vai para o registro, nunca para a tela.
fn com_causa(e: &dyn std::error::Error) -> String {
    let mut texto = e.to_string();
    let mut causa = e.source();
    while let Some(c) = causa {
        texto = format!("{texto}: {c}");
        causa = c.source();
    }
    texto
}

/// Um registro como a API o mostra: o nome do campo e o valor. Sem `id`, `rev` ou `nome` ele nem se forma: um zero no lugar
/// alteraria ou excluiria a coisa errada.
#[derive(Debug, Clone, PartialEq)]
pub struct Registro {
    id: i64,
    rev: i64,
    nome: String,
    campos: Map<String, Value>,
}

impl Registro {
    pub(crate) fn de(v: impl Serialize) -> Result<Self, Falha> {
        let Value::Object(campos) = serde_json::to_value(v).map_err(Falha::interna)? else {
            return Err(Falha::interna("o registro nao e' um objeto"));
        };
        let numero = |campo: &str| {
            campos
                .get(campo)
                .and_then(Value::as_i64)
                .ok_or_else(|| Falha::interna(format!("registro sem {campo}")))
        };
        let nome = campos
            .get("nome")
            .and_then(Value::as_str)
            .ok_or_else(|| Falha::interna("registro sem nome"))?;
        Ok(Self {
            id: numero("id")?,
            rev: numero("rev")?,
            nome: nome.to_owned(),
            campos,
        })
    }

    pub fn valor(&self, campo: &str) -> &Value {
        self.campos.get(campo).unwrap_or(&Value::Null)
    }

    pub fn id(&self) -> i64 {
        self.id
    }

    pub fn rev(&self) -> i64 {
        self.rev
    }

    pub fn nome(&self) -> &str {
        &self.nome
    }
}

/// O que a pessoa esta' vendo na lista.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Filtro {
    pub q: String,
    pub so_ativos: bool,
    pub categoria: Option<Opcao>,
}

impl Filtro {
    pub fn vazio(&self) -> bool {
        self.q.trim().is_empty() && !self.so_ativos && self.categoria.is_none()
    }

    fn contatos(&self) -> contato::Filtro {
        contato::Filtro {
            q: self.q.clone(),
            categoria_id: self.categoria.as_ref().map(|c| c.id),
            so_ativos: self.so_ativos,
        }
    }

    fn categorias(&self) -> categoria::Filtro {
        categoria::Filtro {
            q: self.q.clone(),
            so_ativas: self.so_ativos,
        }
    }
}

/// Um registro de outro cadastro, para escolher num campo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Opcao {
    pub id: i64,
    pub nome: String,
    pub cor: Option<Cor>,
    /// Veio da procura como desativada.
    pub desativada: bool,
}

impl From<Categoria> for Opcao {
    fn from(c: Categoria) -> Self {
        Self {
            id: c.id,
            nome: c.nome,
            cor: Some(c.cor),
            desativada: !c.ativa,
        }
    }
}

/// Os parametros que mudam a tela.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ajustes {
    pub empresa: String,
    pub mascara_telefone: bool,
    pub tema_escuro: bool,
}

impl Default for Ajustes {
    fn default() -> Self {
        Self {
            empresa: String::new(),
            mascara_telefone: true,
            tema_escuro: true,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Pagina {
    pub lista: Lista<Registro>,
    pub ajustes: Ajustes,
}

/// Onde o registro esta' na lista filtrada, e o tamanho da pagina dela.
#[derive(Debug, Clone)]
pub struct Lugar {
    pub vizinhos: Vizinhos,
    pub por_pagina: i64,
}

/// O que se gravou. O lugar pode falhar sem desfazer a gravacao.
#[derive(Debug, Clone)]
pub struct Salvo {
    pub registro: Registro,
    pub lugar: Result<Lugar, Falha>,
}

#[derive(Debug, Clone)]
pub struct Aberto {
    pub registro: Registro,
    pub lugar: Lugar,
    pub ajustes: Ajustes,
}

#[derive(Debug, Clone)]
pub struct Servicos {
    banco: Banco,
    tokio: Handle,
}

impl Servicos {
    pub async fn abrir(arquivo: &Path) -> Result<Self, Falha> {
        Ok(Self {
            banco: Banco::abrir(arquivo).await?,
            tokio: Handle::current(),
        })
    }

    pub async fn fechar(&self) {
        self.banco.fechar().await;
    }

    /// Roda no tokio e entrega o resultado a quem espera, em qualquer laco. O trabalho comeca ja' e vai ate' o fim, mesmo
    /// que a tela desista de esperar: gravacao nao fica pela metade.
    fn rodar<T, F>(&self, trabalho: F) -> impl Future<Output = Result<T, Falha>> + use<T, F>
    where
        T: Send + 'static,
        F: Future<Output = Result<T, Falha>> + Send + 'static,
    {
        let tarefa = self.tokio.spawn(trabalho);
        async move {
            match tarefa.await {
                Ok(r) => r,
                Err(e) => Err(Falha::interna(e)),
            }
        }
    }

    pub fn listar(
        &self,
        qual: Qual,
        filtro: Filtro,
        pagina: i64,
    ) -> impl Future<Output = Result<Pagina, Falha>> + use<> {
        let banco = self.banco.clone();
        self.rodar(async move {
            let por_pagina = parametro::por_pagina(&banco).await?;
            let lista = match qual {
                Qual::Contatos => em_registros(
                    contato::listar(&banco, &filtro.contatos(), por_pagina, pagina).await?,
                ),
                Qual::Categorias => em_registros(
                    categoria::listar(&banco, &filtro.categorias(), por_pagina, pagina).await?,
                ),
            }?;
            Ok(Pagina {
                lista,
                ajustes: ajustes(&banco).await?,
            })
        })
    }

    pub fn ajustes(&self) -> impl Future<Output = Result<Ajustes, Falha>> + use<> {
        let banco = self.banco.clone();
        self.rodar(async move { Ok(ajustes(&banco).await?) })
    }

    pub fn abrir_registro(
        &self,
        qual: Qual,
        id: i64,
        filtro: Filtro,
    ) -> impl Future<Output = Result<Aberto, Falha>> + use<> {
        let banco = self.banco.clone();
        self.rodar(async move {
            let registro = match qual {
                Qual::Contatos => Registro::de(contato::abrir(&banco, id).await?),
                Qual::Categorias => Registro::de(categoria::abrir(&banco, id).await?),
            }?;
            Ok(Aberto {
                registro,
                lugar: lugar(&banco, qual, id, &filtro).await?,
                ajustes: ajustes(&banco).await?,
            })
        })
    }

    /// Cria (`id` vazio, `corpo` com a `chave` do pedido) ou altera (`corpo` com a `rev` que a pessoa estava vendo). O nome
    /// novo pode mudar o registro de lugar: o lugar em `filtro` volta junto.
    pub fn salvar(
        &self,
        qual: Qual,
        id: Option<i64>,
        corpo: Map<String, Value>,
        filtro: Filtro,
    ) -> impl Future<Output = Result<Salvo, Falha>> + use<> {
        let banco = self.banco.clone();
        self.rodar(async move {
            let registro = match qual {
                Qual::Contatos => {
                    let e: contato::Entrada = entrada(corpo)?;
                    Registro::de(match id {
                        Some(id) => contato::alterar(&banco, id, &e).await?,
                        None => contato::criar(&banco, &e).await?.0,
                    })
                }
                Qual::Categorias => {
                    let e: categoria::Entrada = entrada(corpo)?;
                    Registro::de(match id {
                        Some(id) => categoria::alterar(&banco, id, &e).await?,
                        None => categoria::criar(&banco, &e).await?.0,
                    })
                }
            }?;
            let lugar = lugar(&banco, qual, registro.id(), &filtro)
                .await
                .map_err(Falha::from);
            Ok(Salvo { registro, lugar })
        })
    }

    /// Exclui e devolve o recado. Quem ja' nao existe esta' excluido: outro programa excluiu antes.
    pub fn excluir(
        &self,
        qual: Qual,
        r: &Registro,
    ) -> impl Future<Output = Result<String, Falha>> + use<> {
        let (banco, id, rev, nome) = (self.banco.clone(), r.id(), r.rev(), r.nome().to_owned());
        self.rodar(async move {
            let excluiu = match qual {
                Qual::Contatos => contato::excluir(&banco, id, rev).await,
                Qual::Categorias => categoria::excluir(&banco, id, rev).await,
            };
            match excluiu {
                Ok(()) => Ok(format!("Excluído: {nome}.")),
                Err(Erro::NaoEncontrado) => Ok(format!("Já estava excluído: {nome}.")),
                Err(e) => Err(e.into()),
            }
        })
    }

    pub fn cep(&self, cep: String) -> impl Future<Output = Result<Cep, Falha>> + use<> {
        let banco = self.banco.clone();
        self.rodar(async move { Ok(cep::buscar(&banco, &cep).await?) })
    }

    /// As categorias que casam com `q`, e quantas sao ao todo.
    pub fn categorias(
        &self,
        q: String,
        so_ativas: bool,
    ) -> impl Future<Output = Result<(Vec<Opcao>, i64), Falha>> + use<> {
        let banco = self.banco.clone();
        self.rodar(async move {
            let f = categoria::Filtro { q, so_ativas };
            let l = categoria::listar(&banco, &f, 50, 1).await?;
            Ok((l.itens.into_iter().map(Opcao::from).collect(), l.total))
        })
    }

    pub fn criar_categoria(
        &self,
        nome: String,
        cor: Cor,
        chave: String,
    ) -> impl Future<Output = Result<Opcao, Falha>> + use<> {
        let banco = self.banco.clone();
        self.rodar(async move {
            let e = categoria::Entrada {
                nome,
                cor,
                ativa: true,
                chave: Some(chave),
                rev: None,
            };
            Ok(categoria::criar(&banco, &e).await?.0.into())
        })
    }
}

fn entrada<T: DeserializeOwned>(corpo: Map<String, Value>) -> Result<T, Falha> {
    serde_json::from_value(Value::Object(corpo)).map_err(Falha::interna)
}

fn em_registros<T: Serialize>(l: Lista<T>) -> Result<Lista<Registro>, Falha> {
    Ok(Lista {
        itens: l
            .itens
            .into_iter()
            .map(Registro::de)
            .collect::<Result<_, _>>()?,
        total: l.total,
        pagina: l.pagina,
        por_pagina: l.por_pagina,
        paginas: l.paginas,
    })
}

async fn lugar(banco: &Banco, qual: Qual, id: i64, f: &Filtro) -> Resultado<Lugar> {
    Ok(Lugar {
        vizinhos: match qual {
            Qual::Contatos => contato::vizinhos(banco, id, &f.contatos()).await?,
            Qual::Categorias => categoria::vizinhos(banco, id, &f.categorias()).await?,
        },
        por_pagina: parametro::por_pagina(banco).await?,
    })
}

async fn ajustes(banco: &Banco) -> Resultado<Ajustes> {
    let mut a = Ajustes::default();
    for p in parametro::listar(banco).await? {
        match p.chave.as_str() {
            "empresa_nome" => a.empresa = p.valor,
            "mascara_telefone" => a.mascara_telefone = p.valor == "sim",
            "tema_padrao" => a.tema_escuro = p.valor == "escuro",
            _ => {}
        }
    }
    Ok(a)
}

#[cfg(test)]
mod testes {
    use serde_json::json;

    use super::Registro;

    #[test]
    fn registro_incompleto_nao_se_forma() {
        let inteiro = json!({"id": 7, "rev": 3, "nome": "Zz"});
        let r = Registro::de(&inteiro).unwrap();
        assert_eq!((r.id(), r.rev(), r.nome()), (7, 3, "Zz"));
        for campo in ["id", "rev", "nome"] {
            let mut falta = inteiro.clone();
            falta.as_object_mut().unwrap().remove(campo);
            assert!(Registro::de(falta).is_err(), "aceitou sem {campo}");
        }
    }
}
