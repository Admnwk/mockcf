// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! A descricao dos cadastros. A tela monta a lista e a ficha a partir daqui: campo novo aparece sem escrever tela.

use serde::Serialize;

use crate::parametro::Opcao;
use crate::{categoria, contato};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
#[serde(rename_all = "snake_case")]
pub enum TipoCampo {
    Texto,
    Telefone,
    /// Ao completar 8 digitos, a tela busca o endereco e preenche os campos de mesmo nome.
    Cep,
    Uf,
    Liga,
    Cor,
    /// O id de um registro de outro cadastro (`relacao`).
    Relacao,
    /// Calculado pelo servidor: aparece na lista e nao se edita.
    Numero,
}

#[derive(Debug, Clone, Serialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct Campo {
    pub nome: &'static str,
    pub rotulo: &'static str,
    pub grupo: &'static str,
    pub tipo: TipoCampo,
    pub na_lista: bool,
    pub na_ficha: bool,
    pub obrigatorio: bool,
    pub maximo: Option<usize>,
    pub ajuda: Option<&'static str>,
    pub relacao: Option<&'static str>,
    /// Os valores que o campo aceita, com o nome que a pessoa le, na ordem de mostrar. Vazio: o campo nao e' de escolha.
    pub opcoes: Vec<Opcao>,
}

#[derive(Debug, Clone, Serialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct Cadastro {
    pub nome: &'static str,
    pub rotulo: &'static str,
    /// O rotulo da criacao, ja' no genero certo.
    pub novo: &'static str,
    /// O que dizer quando ainda nao ha' nenhum.
    pub vazio: &'static str,
    /// O que a busca procura, para a tela dizer.
    pub busca: &'static str,
    /// O campo de liga e desliga que o filtro "so' ativos" usa.
    pub campo_ativo: &'static str,
    /// Ha' um relatorio em PDF deste cadastro, em `/relatorios/{nome}`, com o filtro da lista.
    pub relatorio: bool,
    /// Os campos que filtram a lista, alem da busca.
    pub filtros: Vec<&'static str>,
    pub campos: Vec<Campo>,
}

/// O campo que acompanha o id de uma relacao: `categoria_id` vem com `categoria_nome` e `categoria_cor`.
pub fn par_da_relacao(campo: &str, sufixo: &str) -> String {
    format!("{}_{sufixo}", campo.strip_suffix("_id").unwrap_or(campo))
}

const fn campo(
    nome: &'static str,
    rotulo: &'static str,
    grupo: &'static str,
    tipo: TipoCampo,
) -> Campo {
    Campo {
        nome,
        rotulo,
        grupo,
        tipo,
        na_lista: false,
        na_ficha: true,
        obrigatorio: false,
        maximo: None,
        ajuda: None,
        relacao: None,
        opcoes: Vec::new(),
    }
}

fn cores() -> Vec<Opcao> {
    categoria::CORES
        .iter()
        .map(|(_, valor, rotulo)| Opcao::nova(valor, rotulo))
        .collect()
}

pub fn cadastros() -> Vec<Cadastro> {
    let texto = Some(contato::TEXTO_MAXIMO);
    vec![
        Cadastro {
            nome: "contatos",
            rotulo: "Contatos",
            novo: "Novo contato",
            vazio: "Nenhum contato ainda.",
            busca: "nome, cidade, telefone ou CEP",
            campo_ativo: "ativo",
            relatorio: true,
            filtros: vec!["categoria_id"],
            campos: vec![
                Campo {
                    na_lista: true,
                    obrigatorio: true,
                    maximo: Some(contato::NOME_MAXIMO),
                    ..campo("nome", "Nome", "Identificação", TipoCampo::Texto)
                },
                Campo {
                    na_lista: true,
                    ajuda: Some("DDD e número."),
                    ..campo("telefone", "Telefone", "Identificação", TipoCampo::Telefone)
                },
                Campo {
                    na_lista: true,
                    relacao: Some("categorias"),
                    ajuda: Some("Digite para procurar ou criar uma nova."),
                    ..campo(
                        "categoria_id",
                        "Categoria",
                        "Identificação",
                        TipoCampo::Relacao,
                    )
                },
                campo("ativo", "Ativo", "Identificação", TipoCampo::Liga),
                Campo {
                    ajuda: Some("Preenche o endereço. Experimente 13015-000."),
                    ..campo("cep", "CEP", "Endereço", TipoCampo::Cep)
                },
                Campo {
                    maximo: texto,
                    ..campo("logradouro", "Logradouro", "Endereço", TipoCampo::Texto)
                },
                Campo {
                    maximo: texto,
                    ..campo("bairro", "Bairro", "Endereço", TipoCampo::Texto)
                },
                Campo {
                    na_lista: true,
                    maximo: texto,
                    ..campo("cidade", "Cidade", "Endereço", TipoCampo::Texto)
                },
                Campo {
                    na_lista: true,
                    maximo: Some(2),
                    ..campo("uf", "UF", "Endereço", TipoCampo::Uf)
                },
            ],
        },
        Cadastro {
            nome: "categorias",
            rotulo: "Categorias",
            novo: "Nova categoria",
            vazio: "Nenhuma categoria ainda.",
            busca: "nome",
            campo_ativo: "ativa",
            relatorio: false,
            filtros: vec![],
            campos: vec![
                Campo {
                    na_lista: true,
                    obrigatorio: true,
                    maximo: Some(categoria::NOME_MAXIMO),
                    ..campo("nome", "Nome", "Identificação", TipoCampo::Texto)
                },
                Campo {
                    na_lista: true,
                    opcoes: cores(),
                    ..campo("cor", "Cor da etiqueta", "Identificação", TipoCampo::Cor)
                },
                campo("ativa", "Ativa", "Identificação", TipoCampo::Liga),
                Campo {
                    na_lista: true,
                    na_ficha: false,
                    ..campo("uso", "Contatos", "Identificação", TipoCampo::Numero)
                },
            ],
        },
    ]
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn par_da_relacao_troca_o_fim_do_nome() {
        assert_eq!(par_da_relacao("categoria_id", "nome"), "categoria_nome");
    }

    #[test]
    fn o_valor_de_cada_cor_e_o_que_a_api_le() {
        for (cor, valor, _) in categoria::CORES {
            assert_eq!(serde_json::to_value(cor).unwrap(), valor);
        }
    }
}
