// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Provas pela janela de verdade: clicam e digitam nos elementos, e conferem a tela e o banco. Cada cenario do contrato que
//! uma pessoa consegue fazer tem um teste aqui (a tabela `COBERTURA`): a janela nao fala HTTP, entao o executor do contrato
//! nao a alcanca.

use std::path::Path;
use std::sync::OnceLock;
use std::time::{Duration, Instant};

use gpui_kit::component::WindowExt as _;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{
    AnyWindowHandle, App, AppContext as _, Entity, Point, TestAppContext, Window, WindowBounds,
    WindowOptions, px, size,
};
use mockcf_core::parametro::{self, Mudanca};
use mockcf_core::{Banco, categoria, contato};
use tempfile::TempDir;
use tokio::runtime::Runtime;

use super::ficha::Ficha;
use super::lista::Lista;
use super::raiz::Tela;
use super::tema::tema;
use super::{Raiz, abrir_janela, iniciar};
use crate::servicos::{Falha, Qual, Registro, Salvo, Servicos};

/// Cenario do contrato e o teste que o prova nesta janela, ou por que ele nao se aplica.
const COBERTURA: [(&str, &str); 12] = [
    ("01_paginas.json", "a_lista_anda_pagina_por_pagina"),
    (
        "02_busca.json",
        "a_busca_nao_liga_para_acento_nem_pontuacao",
    ),
    (
        "03_vizinhos.json",
        "a_ficha_anda_dentro_do_filtro_e_volta_para_a_linha",
    ),
    ("04_contato.json", "criar_alterar_e_excluir_um_contato"),
    ("05_validacao.json", "dado_invalido_e_recusado_no_campo"),
    ("06_categoria.json", "categoria_nao_repete_nem_some_em_uso"),
    ("07_pedido_repetido.json", "salvar_duas_vezes_grava_um_so"),
    ("08_parametros.json", "os_parametros_mudam_a_janela"),
    ("09_cep.json", "o_cep_preenche_o_endereco"),
    (
        "10_quem_chama.json",
        "nao se aplica: sem HTTP, nenhum outro site alcanca a janela",
    ),
    ("11_descricao.json", "a_ficha_tem_todo_campo_do_dicionario"),
    (
        "12_relatorio.json",
        "nao se aplica: o relatorio e' dos servidores, a janela ainda nao tem",
    ),
];

#[test]
fn todo_cenario_do_contrato_tem_resposta_aqui() {
    let raiz = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut cenarios: Vec<_> = std::fs::read_dir(raiz.join("../contrato/casos"))
        .unwrap()
        .map(|i| i.unwrap().file_name().into_string().unwrap())
        .collect();
    cenarios.sort();
    assert_eq!(cenarios, COBERTURA.map(|(c, _)| c));
    let aqui = include_str!("testes.rs");
    for (cenario, teste) in COBERTURA {
        assert!(
            teste.starts_with("nao se aplica: ")
                || aqui.contains(&format!("\n#[gpui_kit::test]\nfn {teste}(")),
            "{cenario}: nao ha' teste {teste}"
        );
    }
}

fn tokio() -> &'static Runtime {
    static T: OnceLock<Runtime> = OnceLock::new();
    T.get_or_init(|| {
        tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .unwrap()
    })
}

struct Prova<'a> {
    cx: &'a mut TestAppContext,
    janela: AnyWindowHandle,
    raiz: Entity<Raiz>,
    /// Outra porta para o mesmo banco, como um segundo programa aberto.
    banco: Banco,
    pasta: TempDir,
}

impl<'a> Prova<'a> {
    fn nova(cx: &'a mut TestAppContext) -> Self {
        Self::em(cx, tempfile::tempdir().unwrap())
    }

    fn em(cx: &'a mut TestAppContext, pasta: TempDir) -> Self {
        Self::com_altura(cx, pasta, 1100.)
    }

    fn com_altura(cx: &'a mut TestAppContext, pasta: TempDir, altura: f32) -> Self {
        cx.executor().allow_parking();
        let arquivo = pasta.path().join("mockcf.db");
        let banco = tokio().block_on(Banco::abrir(&arquivo)).unwrap();
        cx.update(iniciar);
        let abertura = tokio().spawn(async move { Servicos::abrir(&arquivo).await });
        let opcoes = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(gpui_kit::Bounds {
                origin: Point::default(),
                size: size(px(1180.), px(altura)),
            })),
            ..Default::default()
        };
        let dados = pasta.path().to_path_buf();
        let pedido = cx
            .update(|cx| abrir_janela(dados, true, async { abertura.await.unwrap() }, opcoes, cx));
        cx.run_until_parked();
        let (janela, raiz) = {
            let mut pedido = std::pin::pin!(pedido);
            let mut c = std::task::Context::from_waker(std::task::Waker::noop());
            match pedido.as_mut().poll(&mut c) {
                std::task::Poll::Ready(r) => r.unwrap(),
                std::task::Poll::Pending => panic!("a janela nao abriu"),
            }
        };
        // so' janela ativa avisa que um campo perdeu o foco
        cx.update_window(janela, |_, w, _| w.activate_window())
            .unwrap();
        let mut p = Self {
            cx,
            janela,
            raiz,
            banco,
            pasta,
        };
        p.ate("a lista chegar", |w, _| {
            w.try_find(("linha", 0usize)).is_some()
        });
        p
    }

    fn com<R>(&mut self, f: impl FnOnce(&mut Window, &mut App) -> R) -> R {
        let r = self
            .cx
            .update_window(self.janela, |_, window, cx| {
                window.render_frame(cx);
                f(window, cx)
            })
            .unwrap();
        self.cx.run_until_parked();
        r
    }

    /// Como `com`, mas sem dar tempo a nenhuma resposta.
    fn sem_esperar(&mut self, f: impl FnOnce(&mut Window, &mut App)) {
        self.cx
            .update_window(self.janela, |_, window, cx| {
                window.render_frame(cx);
                f(window, cx);
            })
            .unwrap();
    }

    fn lista(&mut self) -> Entity<Lista> {
        let raiz = self.raiz.clone();
        self.com(|_, cx| match &raiz.read(cx).tela {
            Tela::Lista(l) => l.clone(),
            _ => panic!("nao esta' na lista"),
        })
    }

    fn ficha(&mut self) -> Entity<Ficha> {
        let raiz = self.raiz.clone();
        self.com(|_, cx| match &raiz.read(cx).tela {
            Tela::Ficha(f) => f.clone(),
            _ => panic!("nao esta' na ficha"),
        })
    }

    /// Espera de verdade: o banco roda em outra thread, fora do relogio do teste.
    #[track_caller]
    fn ate(&mut self, o_que: &str, pronto: impl Fn(&mut Window, &mut App) -> bool) {
        let inicio = Instant::now();
        loop {
            self.cx.run_until_parked();
            if self.com(&pronto) {
                return;
            }
            assert!(
                inicio.elapsed() < Duration::from_secs(10),
                "esperando {o_que}"
            );
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    fn clicar(&mut self, id: &'static str) {
        self.com(|w, cx| w.click(id, cx));
    }

    fn tecla(&mut self, tecla: &str) {
        self.com(|w, cx| w.press(tecla, cx));
    }

    fn digitar(&mut self, id: &'static str, texto: &str) {
        self.com(|w, cx| {
            w.click(id, cx);
            w.press("ctrl-a", cx);
            if texto.is_empty() {
                w.press("delete", cx);
            } else {
                w.input(texto, cx);
            }
        });
    }

    fn valor(&mut self, id: &'static str) -> String {
        self.com(|w, _| w.find(id).value().map_or_else(String::new, str::to_owned))
    }

    fn existe(&mut self, id: &'static str) -> bool {
        self.com(|w, _| w.try_find(id).is_some())
    }

    #[track_caller]
    fn ate_texto(&mut self, texto: &str) {
        self.ate(texto, |w, _| {
            gpui_kit::base::test_support::texts(w)
                .iter()
                .any(|t| t.text().contains(texto))
        });
    }

    #[track_caller]
    fn ate_rotulo(&mut self, id: &'static str, texto: &str) {
        self.ate(&format!("{id} = {texto}"), |w, _| {
            w.try_find(id)
                .and_then(|e| e.label().map(str::to_owned))
                .as_deref()
                == Some(texto)
        });
    }

    /// Os nomes na tela, em ordem.
    fn nomes(&mut self) -> Vec<String> {
        let raiz = self.raiz.clone();
        self.com(|_, cx| match &raiz.read(cx).tela {
            Tela::Lista(l) => l
                .read(cx)
                .lista
                .iter()
                .flat_map(|l| &l.itens)
                .map(|r| r.nome().to_owned())
                .collect(),
            _ => panic!("nao esta' na lista"),
        })
    }

    fn escolhida(&mut self) -> String {
        self.com(|w, _| {
            (0..50usize)
                .filter_map(|i| w.try_find(("linha", i)))
                .find(|l| l.selected() == Some(true))
                .and_then(|l| l.label().map(str::to_owned))
                .expect("nenhuma linha escolhida")
        })
    }

    fn buscar(&mut self, q: &str) {
        self.digitar("busca", q);
        self.cx.executor().advance_clock(Duration::from_millis(250));
        self.cx.run_until_parked();
    }

    #[track_caller]
    fn ate_nomes(&mut self, esperado: &[&str]) {
        let inicio = Instant::now();
        while self.nomes() != esperado {
            assert!(
                inicio.elapsed() < Duration::from_secs(10),
                "esperava {esperado:?}, veio {:?}",
                self.nomes()
            );
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    #[track_caller]
    fn abrir_linha(&mut self, i: usize) {
        self.com(|w, cx| w.double_click(("linha", i), cx));
        self.ate("a ficha", |w, _| w.try_find("salvar").is_some());
    }

    #[track_caller]
    fn ate_salvo(&mut self) {
        self.ate("salvar", |w, cx| {
            w.notifications(cx).len() == 1 && w.find("excluir").disabled() != Some(true)
        });
        self.com(|w, cx| w.clear_notifications(cx));
        // o aviso ainda se despede por um instante
        self.cx.executor().advance_clock(Duration::from_secs(2));
        self.cx.run_until_parked();
    }

    fn procurar(&self, q: &str) -> Vec<contato::Contato> {
        let f = contato::Filtro {
            q: q.to_owned(),
            ..Default::default()
        };
        tokio()
            .block_on(contato::listar(&self.banco, &f, 50, 1))
            .unwrap()
            .itens
    }

    /// Passa o mouse pelo menu estreito, espera ele se abrir e clica.
    fn pelo_menu(&mut self, qual: Qual) {
        self.com(|w, cx| w.hover("menu", cx));
        self.clicar(qual.nome());
    }

    fn com_dialogo(&mut self) -> bool {
        self.com(|w, cx| w.has_active_dialog(cx))
    }

    /// O texto de tudo o que foi desenhado.
    fn textos(&mut self) -> String {
        self.com(|w, _| {
            gpui_kit::base::test_support::texts(w)
                .iter()
                .map(|t| t.text().to_owned())
                .collect::<Vec<_>>()
                .join("\n")
        })
    }
}

fn entrada(nome: &str) -> contato::Entrada {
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

#[gpui_kit::test]
fn a_lista_anda_pagina_por_pagina(cx: &mut TestAppContext) {
    let mut p = Prova::nova(cx);
    let primeira = p.nomes();
    assert_eq!(primeira.len(), 20);
    assert_eq!(&primeira[..2], ["Abel Jatobá", "Ágata Quartzo"]);
    assert_eq!(p.escolhida(), "Abel Jatobá");
    let total: i64 = p.procurar("").len() as i64;
    p.ate_rotulo("faixa", &format!("1–20 de {total}"));
    p.tecla("pagedown");
    p.ate_rotulo("faixa", &format!("21–40 de {total}"));
    assert_eq!(p.nomes()[0], "Ivo Mogno");
    p.clicar("pag-ultima");
    p.ate_rotulo("faixa", &format!("41–{total} de {total}"));
    // depois do fim nao ha' para onde ir
    assert_eq!(p.com(|w, _| w.find("pag-proxima").disabled()), Some(true));
    p.clicar("pag-primeira");
    p.ate_rotulo("faixa", &format!("1–20 de {total}"));
    assert_eq!(p.nomes(), primeira);
    p.tecla("end");
    assert_eq!(p.escolhida(), primeira[19]);
    p.tecla("up");
    assert_eq!(p.escolhida(), primeira[18]);
    p.tecla("home");
    assert_eq!(p.escolhida(), primeira[0]);
    // letra solta acha a linha, sem ligar para acento
    p.com(|w, cx| w.press("a", cx));
    p.com(|w, cx| w.press("g", cx));
    assert_eq!(p.escolhida(), "Ágata Quartzo");
}

#[gpui_kit::test]
fn a_busca_nao_liga_para_acento_nem_pontuacao(cx: &mut TestAppContext) {
    let mut p = Prova::nova(cx);
    let ursula = p.procurar("ursula")[0].nome.clone();
    p.buscar("URSULA");
    p.ate_nomes(&[&ursula]);
    let com_telefone = p.procurar("(11) 90000-0002");
    assert_eq!(com_telefone.len(), 1);
    p.buscar("(11) 90000-0002");
    p.ate_nomes(&[&com_telefone[0].nome]);
    p.buscar("%");
    p.ate("nada", |w, _| w.try_find("limpar").is_some());
    p.clicar("limpar");
    p.ate("a lista voltar", |w, _| {
        w.try_find(("linha", 19usize)).is_some()
    });
    assert_eq!(p.valor("busca"), "");
    // Enter nao espera o relogio da busca, e o foco vai para a primeira linha
    p.digitar("busca", "ipe");
    p.tecla("enter");
    p.ate_nomes(&["Bento Ipê"]);
    p.tecla("enter");
    p.ate("a ficha", |w, _| w.try_find("nome").is_some());
    assert_eq!(p.valor("nome"), "Bento Ipê");
}

#[gpui_kit::test]
fn trocar_o_filtro_nao_perde_a_busca_digitada(cx: &mut TestAppContext) {
    let mut p = Prova::nova(cx);
    // o relogio da busca nao anda aqui: so' a troca do filtro leva o texto
    p.digitar("busca", "zz ninguem");
    p.clicar("so-ativos");
    p.ate("nada", |w, _| w.try_find("limpar").is_some());
    p.clicar("limpar");
    p.ate("a lista voltar", |w, _| {
        w.try_find(("linha", 19usize)).is_some()
    });
    // e a ficha aberta logo depois de digitar anda dentro do que se digitou
    p.digitar("busca", "abel");
    p.clicar("novo");
    p.ate("a ficha", |w, _| w.try_find("nome").is_some());
    p.tecla("escape");
    p.ate_nomes(&["Abel Jatobá"]);
}

#[gpui_kit::test]
fn a_ficha_anda_dentro_do_filtro_e_volta_para_a_linha(cx: &mut TestAppContext) {
    let mut p = Prova::nova(cx);
    let todos: Vec<_> = p.procurar("").into_iter().map(|c| c.nome).collect();
    p.abrir_linha(0);
    p.ate_rotulo("posicao", &format!("1 / {}", todos.len()));
    assert_eq!(p.com(|w, _| w.find("viz-anterior").disabled()), Some(true));
    p.tecla("pagedown");
    p.ate_rotulo("posicao", &format!("2 / {}", todos.len()));
    assert_eq!(p.valor("nome"), todos[1]);
    // o ultimo e' o ultimo de todos, nao o da pagina
    p.clicar("viz-ultimo");
    p.ate_rotulo("posicao", &format!("{0} / {0}", todos.len()));
    assert_eq!(p.valor("nome"), todos[todos.len() - 1]);
    p.tecla("escape");
    p.ate("a lista", |w, _| w.try_find(("linha", 0usize)).is_some());
    assert_eq!(p.escolhida(), todos[todos.len() - 1]);
    // com filtro, so' os que casam
    p.buscar("ipe");
    p.ate_nomes(&["Bento Ipê"]);
    p.abrir_linha(0);
    p.ate_rotulo("posicao", "1 / 1");
    // mudou de nome e saiu do filtro
    p.digitar("nome", "Bento Outro");
    p.tecla("ctrl-s");
    p.ate_salvo();
    p.ate_rotulo("posicao", "fora do filtro");
}

#[gpui_kit::test]
fn criar_alterar_e_excluir_um_contato(cx: &mut TestAppContext) {
    let mut p = Prova::nova(cx);
    p.tecla("insert");
    p.ate("a ficha", |w, _| w.try_find("nome").is_some());
    p.digitar("nome", "  Zzelda   Nova ");
    p.digitar("telefone", "11900000099");
    p.digitar("uf", "sp");
    // ao sair do campo a mascara aparece
    assert_eq!(p.valor("telefone"), "(11) 90000-0099");
    p.clicar("salvar");
    p.ate_salvo();
    let c = p.procurar("zzelda nova").remove(0);
    assert_eq!(
        (c.nome.as_str(), c.telefone.as_str(), c.uf.as_str()),
        ("Zzelda Nova", "11900000099", "SP")
    );
    assert_eq!(p.valor("nome"), "Zzelda Nova");
    // salvar sem mexer nao grava a mascara nem sobe a versao
    p.tecla("ctrl-s");
    assert_eq!(p.procurar("zzelda")[0].rev, 1);
    p.digitar("cidade", "Santos");
    p.tecla("enter");
    p.ate_salvo();
    let c = p.procurar("zzelda").remove(0);
    assert_eq!((c.cidade.as_str(), c.rev), ("Santos", 2));

    // outro programa altera: esta ficha nao grava por cima
    let mut e = entrada("Zzelda De Fora");
    e.rev = Some(2);
    tokio()
        .block_on(contato::alterar(&p.banco, c.id, &e))
        .unwrap();
    p.digitar("cidade", "Olinda");
    p.tecla("ctrl-s");
    p.ate("o aviso", |w, _| w.try_find("ver-atual").is_some());
    assert_eq!(p.procurar("zzelda")[0].cidade, "");
    p.clicar("ver-atual");
    p.clicar("confirmar");
    p.ate("a versao atual", |w, _| {
        w.find("nome").value() == Some("Zzelda De Fora")
    });

    // Enter com o foco em "Cancelar" nao exclui
    p.clicar("excluir");
    p.tecla("enter");
    assert!(!p.com_dialogo());
    assert_eq!(p.procurar("zzelda").len(), 1);
    p.clicar("excluir");
    p.clicar("confirmar");
    p.ate("a lista", |w, _| w.try_find(("linha", 0usize)).is_some());
    assert!(p.procurar("zzelda").is_empty());
}

#[gpui_kit::test]
fn dado_invalido_e_recusado_no_campo(cx: &mut TestAppContext) {
    let mut p = Prova::nova(cx);
    p.clicar("novo");
    p.ate("a ficha", |w, _| w.try_find("nome").is_some());
    p.digitar("nome", "Z");
    p.clicar("salvar");
    // pelo texto: o cursor ja' estava no nome antes da recusa
    p.ate_texto("O nome precisa ter pelo menos 2 letras.");
    assert!(p.com(|w, _| w.find("nome").focused() == Some(true)));
    p.digitar("nome", "Zz Um");
    assert!(!p.textos().contains("pelo menos 2 letras"));
    for (campo, ruim, recado) in [
        ("telefone", "123", "Telefone tem DDD"),
        ("cep", "123", "CEP tem 8 dígitos"),
        ("uf", "XX", "UF é a sigla de um estado"),
    ] {
        p.digitar(campo, ruim);
        // o cursor esta' em outro campo: a recusa e' que leva a pessoa ao errado
        p.clicar("cidade");
        p.tecla("ctrl-s");
        p.ate("o foco no campo recusado", |w, _| {
            w.find(campo).focused() == Some(true)
        });
        p.ate_texto(recado);
        p.digitar(campo, "");
    }
    // o que passa do limite fica inteiro, com o aviso, e nao se grava cortado
    p.digitar("cidade", &"x".repeat(121));
    assert_eq!(p.valor("cidade").chars().count(), 121);
    assert!(p.textos().contains("até 120 letras, e aqui há 121"));
    p.tecla("ctrl-s");
    p.ate_texto("Este campo pode ter até 120 letras.");
    assert!(p.procurar("zz um").is_empty());
    // o espaco que veio na colagem sai ao deixar o campo
    p.digitar("cidade", "");
    p.digitar("uf", " SP ");
    assert!(!p.textos().contains("letras, e aqui"));
    p.clicar("bairro");
    assert_eq!(p.valor("uf"), "SP");
}

/// Dois comandos antes de a resposta chegar: cada um conta do anterior, e nao do que ainda esta' na tela.
#[gpui_kit::test]
fn dois_cliques_em_proxima_andam_duas_paginas(cx: &mut TestAppContext) {
    let mut p = Prova::nova(cx);
    p.sem_esperar(|w, cx| w.click("pag-proxima", cx));
    p.sem_esperar(|w, cx| w.click("pag-proxima", cx));
    p.ate_rotulo("faixa", "41–45 de 45");
    p.clicar("pag-primeira");
    p.ate_rotulo("faixa", "1–20 de 45");
    p.sem_esperar(|w, cx| w.press("pagedown", cx));
    p.sem_esperar(|w, cx| w.press("pageup", cx));
    p.ate("a leitura", |w, _| {
        w.find("pag-anterior").disabled() == Some(true)
    });
    p.ate_rotulo("faixa", "1–20 de 45");
}

#[gpui_kit::test]
fn enter_sem_esperar_nao_abre_a_linha_da_busca_anterior(cx: &mut TestAppContext) {
    let mut p = Prova::nova(cx);
    p.sem_esperar(|w, cx| {
        w.click("busca", cx);
        w.input("zeca", cx);
    });
    p.sem_esperar(|w, cx| w.press("enter", cx));
    p.sem_esperar(|w, cx| w.press("enter", cx));
    p.ate_nomes(&["Zeca Cambuci"]);
    p.tecla("enter");
    p.ate("a ficha", |w, _| w.try_find("nome").is_some());
    assert_eq!(p.valor("nome"), "Zeca Cambuci");
}

/// A busca que falha esvazia a lista: nem Enter, nem seta, abrem linha de outra busca.
#[gpui_kit::test]
fn busca_que_falha_nao_deixa_as_linhas_da_anterior(cx: &mut TestAppContext) {
    let mut p = Prova::nova(cx);
    let lista = p.lista();
    p.digitar("busca", "zeca");
    p.com(|w, cx| {
        lista.update(cx, |l, cx| {
            l.aplicar_busca(w, cx);
            l.chegou(Err(Falha::interna("provocada")), cx);
        });
    });
    assert!(p.nomes().is_empty());
    p.sem_esperar(|w, cx| {
        w.press("enter", cx);
        w.press("enter", cx);
    });
    p.com(|_, _| {});
    assert!(!p.existe("salvar"), "abriu uma ficha");
    p.clicar("tentar");
    p.ate_nomes(&["Zeca Cambuci"]);
}

#[gpui_kit::test]
fn o_espaco_no_meio_do_nome_tambem_procura(cx: &mut TestAppContext) {
    let mut p = Prova::nova(cx);
    for nome in ["Zz Ana Alfa", "Zz Ana Maria"] {
        tokio()
            .block_on(contato::criar(&p.banco, &entrada(nome)))
            .unwrap();
    }
    p.buscar("zz ana");
    p.ate_nomes(&["Zz Ana Alfa", "Zz Ana Maria"]);
    p.tecla("down");
    p.tecla("home");
    for letra in ["z", "z", "space", "a", "n", "a", "space", "m"] {
        p.tecla(letra);
    }
    assert_eq!(p.escolhida(), "Zz Ana Maria");
}

#[gpui_kit::test]
fn a_exclusao_que_demora_nao_se_repete(cx: &mut TestAppContext) {
    let mut p = Prova::nova(cx);
    p.tecla("delete");
    p.sem_esperar(|w, cx| w.click("confirmar", cx));
    p.sem_esperar(|w, cx| {
        w.press("delete", cx);
        assert!(!w.has_active_dialog(cx), "perguntou de novo");
    });
    p.ate_rotulo("faixa", "1–20 de 44");
    // o proximo se exclui normalmente
    p.tecla("delete");
    assert!(p.com_dialogo());
}

/// Outro programa mudou o que esta lista, ou esta ficha, ainda mostra como antes: excluir e' recusado, e a pessoa ve por que.
#[gpui_kit::test]
fn excluir_confere_a_versao(cx: &mut TestAppContext) {
    let mut p = Prova::nova(cx);
    let c = p.procurar("").remove(0);
    let mudar = |p: &Prova, nome: &str, rev: i64| {
        let mut e = entrada(nome);
        e.rev = Some(rev);
        tokio()
            .block_on(contato::alterar(&p.banco, c.id, &e))
            .unwrap();
    };
    mudar(&p, "Abel Mudou", c.rev);
    p.tecla("delete");
    p.clicar("confirmar");
    p.ate("o recado", |w, cx| w.notifications(cx).len() == 1);
    assert!(
        p.textos().contains("Outra pessoa alterou este registro."),
        "{}",
        p.textos()
    );
    // a lista ja' mostra como ficou, e a linha se exclui
    p.ate("reler", |w, _| {
        w.find(("linha", 0usize)).label() == Some("Abel Mudou")
    });
    p.abrir_linha(0);
    mudar(&p, "Abel Mudou Mais", c.rev + 1);
    p.clicar("excluir");
    p.clicar("confirmar");
    p.ate("a faixa", |w, _| w.try_find("ver-atual").is_some());
    assert_eq!(p.valor("nome"), "Abel Mudou");
    p.clicar("ver-atual");
    p.ate("a versao atual", |w, _| {
        w.find("nome").value() == Some("Abel Mudou Mais")
    });
    // depois da recusa, a ficha que salva diz que salva
    let ficha = p.ficha();
    p.digitar("cidade", "Olinda");
    p.sem_esperar(|w, cx| w.press("ctrl-s", cx));
    p.sem_esperar(|_, cx| assert_eq!(ficha.read(cx).fazendo(), Some("salvando")));
    p.ate("salvar", |_, cx| ficha.read(cx).fazendo().is_none());
    p.clicar("excluir");
    p.clicar("confirmar");
    p.ate("a lista", |w, _| w.try_find(("linha", 0usize)).is_some());
    assert!(p.procurar("abel mudou").is_empty());
}

/// Excluindo, a janela espera: se falhar, e' nela que a pessoa fica sabendo. E o recado diz o que se espera.
#[gpui_kit::test]
fn a_janela_espera_a_exclusao_para_fechar(cx: &mut TestAppContext) {
    let mut p = Prova::nova(cx);
    let raiz = p.raiz.clone();
    p.tecla("delete");
    p.sem_esperar(|w, cx| w.click("confirmar", cx));
    // mesmo ja' em outra tela
    p.sem_esperar(|w, cx| w.press("insert", cx));
    p.sem_esperar(|w, cx| {
        assert!(matches!(raiz.read(cx).tela, Tela::Ficha(_)));
        assert!(!raiz.update(cx, |r, cx| r.pode_fechar(w, cx)));
    });
    p.sem_esperar(|w, _| {
        let textos: Vec<_> = gpui_kit::base::test_support::texts(w)
            .iter()
            .map(|t| t.text().to_owned())
            .collect();
        assert!(
            textos.iter().any(|t| t.starts_with("Ainda excluindo.")),
            "{textos:?}"
        );
    });
    p.ate("poder fechar", |w, cx| {
        raiz.update(cx, |r, cx| r.pode_fechar(w, cx))
    });
    assert_eq!(p.procurar("").len(), 44);

    // pela ficha
    p.tecla("escape");
    p.ate("a lista", |w, _| w.try_find(("linha", 0usize)).is_some());
    p.abrir_linha(0);
    let ficha = p.ficha();
    p.clicar("excluir");
    p.sem_esperar(|w, cx| w.click("confirmar", cx));
    p.sem_esperar(|w, cx| {
        assert_eq!(ficha.read(cx).fazendo(), Some("excluindo"));
        assert!(!raiz.update(cx, |r, cx| r.pode_fechar(w, cx)));
    });
    p.ate("a lista", |w, _| w.try_find(("linha", 0usize)).is_some());
}

/// O X da janela, muitas vezes: uma pergunta so', e uma resposta a fecha.
#[gpui_kit::test]
fn fechar_varias_vezes_pergunta_uma_so(cx: &mut TestAppContext) {
    let mut p = Prova::nova(cx);
    p.abrir_linha(0);
    p.digitar("nome", "Mudei");
    let raiz = p.raiz.clone();
    for _ in 0..3 {
        assert!(!p.com(|w, cx| raiz.update(cx, |r, cx| r.pode_fechar(w, cx))));
    }
    p.clicar("cancelar");
    assert!(!p.com_dialogo());
    assert_eq!(p.valor("nome"), "Mudei");
    // cancelada, a proxima vez pergunta de novo
    assert!(!p.com(|w, cx| raiz.update(cx, |r, cx| r.pode_fechar(w, cx))));
    assert!(p.com_dialogo());
}

/// No Linux, quem desenha o X pode ser a propria janela, e esse clique nao passa pelo pedido de fechar do sistema.
#[cfg(target_os = "linux")]
#[gpui_kit::test]
fn o_x_que_a_janela_desenha_tambem_pergunta(cx: &mut TestAppContext) {
    use gpui_kit::{Decorations, Tiling};

    let mut p = Prova::nova(cx);
    p.cx.simulate_window_decorations_change(
        p.janela,
        Decorations::Client {
            tiling: Tiling::default(),
        },
    );
    p.abrir_linha(0);
    p.digitar("nome", "Mudei");
    p.clicar("close");
    assert_eq!(p.cx.windows().len(), 1, "fechou sem perguntar");
    assert!(p.com_dialogo());
    p.clicar("cancelar");
    assert_eq!(p.valor("nome"), "Mudei");
    p.clicar("close");
    p.clicar("confirmar");
    assert!(p.cx.windows().is_empty(), "a resposta nao fechou a janela");
}

/// O que o Windows consulta ao encerrar a sessao acompanha a ficha.
#[gpui_kit::test]
fn a_janela_sabe_se_ha_algo_por_salvar(cx: &mut TestAppContext) {
    use std::sync::atomic::Ordering;

    let mut p = Prova::nova(cx);
    let raiz = p.raiz.clone();
    let falta =
        |p: &mut Prova| p.com(|_, cx| raiz.read(cx).pendente.por_salvar.load(Ordering::Relaxed));
    assert!(!falta(&mut p));
    p.abrir_linha(0);
    assert!(!falta(&mut p));
    let cidade = p.valor("cidade");
    p.digitar("cidade", "Olinda");
    assert!(falta(&mut p));
    p.digitar("cidade", &cidade);
    assert!(!falta(&mut p), "voltou ao que era");
    p.digitar("cidade", "Olinda");
    p.tecla("ctrl-s");
    p.ate_salvo();
    assert!(!falta(&mut p));
    p.digitar("cidade", "Santos");
    p.tecla("escape");
    p.clicar("confirmar");
    p.ate("a lista", |w, _| w.try_find(("linha", 0usize)).is_some());
    assert!(!falta(&mut p));
}

#[gpui_kit::test]
fn ficha_que_outro_excluiu_se_salva_como_nova(cx: &mut TestAppContext) {
    let mut p = Prova::nova(cx);
    p.abrir_linha(0);
    let c = p.procurar("").remove(0);
    p.digitar("cidade", "Olinda");
    tokio()
        .block_on(contato::excluir(&p.banco, c.id, c.rev))
        .unwrap();
    p.tecla("ctrl-s");
    p.ate("o aviso", |w, _| w.try_find("salvar-novo").is_some());
    // sair pergunta antes de jogar fora
    p.clicar("sair");
    assert!(p.com_dialogo());
    p.clicar("cancelar");
    assert_eq!(p.valor("cidade"), "Olinda");
    p.clicar("salvar-novo");
    p.ate_salvo();
    let novo = p.procurar(&c.nome).remove(0);
    assert_eq!((novo.cidade.as_str(), novo.rev), ("Olinda", 1));
    assert_ne!(novo.id, c.id);
}

#[gpui_kit::test]
fn a_categoria_desativada_continua_no_filtro(cx: &mut TestAppContext) {
    let mut p = Prova::nova(cx);
    let f = categoria::Filtro {
        q: "parceiro".to_owned(),
        so_ativos: false,
    };
    let c = tokio()
        .block_on(categoria::listar(&p.banco, &f, 10, 1))
        .unwrap()
        .itens
        .remove(0);
    let e = categoria::Entrada {
        nome: c.nome.clone(),
        cor: c.cor,
        ativa: false,
        chave: None,
        rev: Some(c.rev),
    };
    tokio()
        .block_on(categoria::alterar(&p.banco, c.id, &e))
        .unwrap();
    let lista = p.lista();
    let achadas = |p: &mut Prova, relacao: &Entity<super::relacao::Relacao>| {
        let r = relacao.clone();
        p.com(|w, cx| r.update(cx, |r, cx| r.procurar_ja("parceiro", w, cx)));
        let r = relacao.clone();
        p.ate("a procura", move |_, cx| r.read(cx).procurado == "parceiro");
        p.com(|_, cx| relacao.read(cx).oferecidas())
    };
    let do_filtro = p.com(|_, cx| lista.read(cx).categoria.clone().unwrap());
    assert_eq!(achadas(&mut p, &do_filtro), [(c.nome, true)]);
    p.tecla("insert");
    p.ate("a ficha", |w, _| w.try_find("nome").is_some());
    let ficha = p.ficha();
    let da_ficha = p.com(|_, cx| ficha.read(cx).relacao());
    assert!(achadas(&mut p, &da_ficha).is_empty());
}

#[gpui_kit::test]
fn categoria_nao_repete_nem_some_em_uso(cx: &mut TestAppContext) {
    let mut p = Prova::nova(cx);
    p.pelo_menu(Qual::Categorias);
    p.ate_nomes_de_categorias();
    let em_uso = p.nomes()[0].clone();
    p.tecla("insert");
    p.ate("a ficha", |w, _| w.try_find("nome").is_some());
    p.digitar("nome", &em_uso.to_uppercase());
    p.tecla("ctrl-s");
    p.ate_texto("Já existe uma categoria com esse nome.");
    p.digitar("nome", "");
    p.tecla("escape");
    p.ate("a lista", |w, _| w.try_find(("linha", 0usize)).is_some());
    p.tecla("home");
    p.tecla("delete");
    assert!(p.com_dialogo());
    p.clicar("confirmar");
    p.ate("o aviso", |w, cx| w.notifications(cx).len() == 1);
    assert!(p.textos().contains("usam esta categoria"), "{}", p.textos());
    p.ate_nomes_de_categorias();
    assert_eq!(p.nomes()[0], em_uso);
}

#[gpui_kit::test]
fn salvar_duas_vezes_grava_um_so(cx: &mut TestAppContext) {
    let mut p = Prova::nova(cx);
    p.tecla("insert");
    p.ate("a ficha", |w, _| w.try_find("nome").is_some());
    p.digitar("nome", "Zz Clique Duplo");
    p.com(|w, cx| {
        w.press("ctrl-s", cx);
        w.press("ctrl-s", cx);
        w.press("ctrl-s", cx);
    });
    p.ate_salvo();
    assert_eq!(p.procurar("zz clique").len(), 1);
}

/// O pedido de criar chegou, a resposta se perdeu, e o registro foi excluido por outro programa: ele nao volta sozinho.
#[gpui_kit::test]
fn criar_de_novo_o_que_foi_excluido_pergunta(cx: &mut TestAppContext) {
    let mut p = Prova::nova(cx);
    p.tecla("insert");
    p.ate("a ficha", |w, _| w.try_find("nome").is_some());
    let ficha = p.ficha();
    let mut e = entrada("Zz Voltou");
    e.chave = Some(p.com(|_, cx| ficha.read(cx).chave.clone()));
    let c = tokio().block_on(contato::criar(&p.banco, &e)).unwrap().0;
    tokio()
        .block_on(contato::excluir(&p.banco, c.id, c.rev))
        .unwrap();
    p.digitar("nome", "Zz Voltou");
    p.tecla("ctrl-s");
    p.ate("a pergunta", |w, _| w.try_find("salvar-outro").is_some());
    assert!(p.textos().contains("já foi criado e depois excluído"));
    assert!(p.procurar("zz voltou").is_empty());
    p.clicar("salvar-outro");
    p.ate_salvo();
    assert_eq!(p.procurar("zz voltou").len(), 1);
}

/// Outro programa excluiu antes: a pessoa queria excluir, e esta' excluido.
#[gpui_kit::test]
fn excluir_o_que_ja_saiu_nao_e_erro(cx: &mut TestAppContext) {
    let mut p = Prova::nova(cx);
    let nome = p.nomes()[0].clone();
    p.abrir_linha(0);
    let c = p.procurar(&nome).remove(0);
    tokio()
        .block_on(contato::excluir(&p.banco, c.id, c.rev))
        .unwrap();
    p.clicar("excluir");
    p.clicar("confirmar");
    p.ate("a lista", |w, _| w.try_find(("linha", 0usize)).is_some());
    let recado = format!("Já estava excluído: {nome}.");
    assert!(p.textos().contains(&recado), "{}", p.textos());
}

#[gpui_kit::test]
fn os_parametros_mudam_a_janela(cx: &mut TestAppContext) {
    let mut p = Prova::nova(cx);
    assert!(p.textos().contains("(11) 9"));
    let mudancas: Vec<_> = [
        ("empresa_nome", "Zz Empresa"),
        ("por_pagina", "10"),
        ("mascara_telefone", "nao"),
        ("tema_padrao", "claro"),
    ]
    .map(|(chave, valor)| Mudanca {
        chave: chave.to_owned(),
        valor: valor.to_owned(),
        rev: 1,
    })
    .into();
    tokio()
        .block_on(parametro::gravar(&p.banco, &mudancas))
        .unwrap();
    // outro programa gravou; F5 le de novo
    p.tecla("f5");
    p.ate("dez linhas", |w, _| {
        w.try_find(("linha", 10usize)).is_none()
    });
    assert_eq!(p.nomes().len(), 10);
    let textos = p.textos();
    assert!(textos.contains("Zz Empresa"));
    assert!(!textos.contains("(11) 9"));
    assert!(!p.com(|_, cx| tema(cx).escuro));
    // quem ja' escolheu o tema fica com o proprio
    p.clicar("tema");
    assert!(p.com(|_, cx| tema(cx).escuro));
    // o parametro segue "claro", e chega de novo com o nome trocado
    let nome = Mudanca {
        chave: "empresa_nome".to_owned(),
        valor: "Zz Outra".to_owned(),
        rev: 2,
    };
    tokio()
        .block_on(parametro::gravar(&p.banco, &[nome]))
        .unwrap();
    p.tecla("f5");
    p.ate_texto("Zz Outra");
    assert!(p.com(|_, cx| tema(cx).escuro));
}

#[gpui_kit::test]
fn o_cep_preenche_o_endereco(cx: &mut TestAppContext) {
    let mut p = Prova::nova(cx);
    p.tecla("insert");
    p.ate("a ficha", |w, _| w.try_find("cep").is_some());
    p.digitar("cep", "13015-000");
    p.ate("o endereco", |w, _| {
        w.find("cidade").value() == Some("Campinas")
    });
    assert_eq!(p.valor("uf"), "SP");
    assert_ne!(p.valor("logradouro"), "");
    p.digitar("cep", "99999999");
    p.ate_texto("CEP não encontrado na tabela de exemplo.");
    // nao inventa nem apaga
    assert_eq!(p.valor("cidade"), "Campinas");
}

#[gpui_kit::test]
fn o_cep_nao_escreve_por_cima_do_digitado(cx: &mut TestAppContext) {
    let mut p = Prova::nova(cx);
    p.tecla("insert");
    p.ate("a ficha", |w, _| w.try_find("cep").is_some());
    p.digitar("logradouro", "Rua Osório, 123, apto 4");
    p.digitar("cep", "13015-000");
    p.ate("o endereco", |w, _| {
        w.find("cidade").value() == Some("Campinas")
    });
    assert_eq!(p.valor("logradouro"), "Rua Osório, 123, apto 4");
    assert!(p.textos().contains("Mantive o endereço"));
    // mexer so' na pontuacao nao procura de novo
    p.digitar("cidade", "Valinhos");
    p.digitar("cep", "13015000");
    p.com(|w, cx| w.click("nome", cx));
    assert_eq!(p.valor("cidade"), "Valinhos");
    // outro CEP troca o que o anterior pos, e so' isso
    p.digitar("cep", "80010000");
    p.ate("o outro endereco", |w, _| {
        w.find("uf").value() == Some("PR")
    });
    assert_eq!(p.valor("cidade"), "Valinhos");
    assert_eq!(p.valor("logradouro"), "Rua Osório, 123, apto 4");
    // quem quer o endereco do CEP pede
    p.clicar("usar-endereco");
    assert_eq!(p.valor("logradouro"), "Rua XV de Novembro");
    assert_eq!(p.valor("cidade"), "Curitiba");
    assert!(!p.existe("usar-endereco"));
}

#[gpui_kit::test]
fn mudar_o_cep_de_um_contato_nao_apaga_o_endereco_dele(cx: &mut TestAppContext) {
    let mut p = Prova::nova(cx);
    p.abrir_linha(0);
    let logradouro = p.valor("logradouro");
    assert_ne!(logradouro, "");
    let outro = if p.valor("cep") == "80010-000" {
        "13015000"
    } else {
        "80010000"
    };
    p.digitar("cep", outro);
    p.ate("a oferta", |w, _| w.try_find("usar-endereco").is_some());
    assert_eq!(p.valor("logradouro"), logradouro);
}

/// Gravou, mas a posicao nao veio: nao e' erro da ficha, e o recado aparece onde quer que ela esteja rolada.
#[gpui_kit::test]
fn salvar_sem_a_posicao_diz_que_salvou(cx: &mut TestAppContext) {
    let mut p = Prova::nova(cx);
    p.abrir_linha(0);
    let ficha = p.ficha();
    let c = p.procurar("").remove(0);
    p.com(|w, cx| {
        let salvo = Salvo {
            registro: Registro::de(&c).unwrap(),
            lugar: Err(Falha::interna("provocada")),
        };
        ficha.update(cx, |f, cx| f.gravou(salvo, w, cx));
    });
    assert!(p.textos().contains("Salvo, mas não li o lugar na lista"));
    assert!(!p.existe("aviso"));
    assert_eq!(p.valor("nome"), c.nome);
}

/// Numa janela baixa, com a ficha rolada: o que deu errado vem para dentro da vista.
#[gpui_kit::test]
fn a_recusa_aparece_com_a_ficha_rolada(cx: &mut TestAppContext) {
    let mut p = Prova::com_altura(cx, tempfile::tempdir().unwrap(), 420.);
    p.abrir_linha(0);
    let c = p.procurar("").remove(0);
    let rolar = |p: &mut Prova| {
        p.com(|w, cx| {
            let ate_o_fim = gpui_kit::ScrollDelta::Pixels(Point::new(px(0.), px(-4000.)));
            w.scroll("ficha", ate_o_fim, cx);
        });
        p.com(|w, _| assert!(!w.find("nome").visible(), "a ficha nao rolou"));
    };
    p.digitar("nome", "Z");
    rolar(&mut p);
    p.tecla("ctrl-s");
    p.ate("o campo recusado a' vista", |w, _| w.find("nome").visible());
    p.digitar("nome", "Zz Rolada");
    // outro programa altera: a faixa do conflito nasce no topo
    let mut e = entrada("Zz De Fora");
    e.rev = Some(c.rev);
    tokio()
        .block_on(contato::alterar(&p.banco, c.id, &e))
        .unwrap();
    rolar(&mut p);
    p.tecla("ctrl-s");
    p.ate("a faixa a' vista", |w, _| {
        w.try_find("ver-atual").is_some_and(|b| b.visible())
    });
}

#[gpui_kit::test]
fn a_ficha_tem_todo_campo_do_dicionario(cx: &mut TestAppContext) {
    let mut p = Prova::nova(cx);
    for qual in Qual::TODOS {
        let cadastro = qual.descricao().unwrap();
        p.pelo_menu(qual);
        p.ate("a lista", |w, _| w.try_find(("linha", 0usize)).is_some());
        for c in cadastro.campos.iter().filter(|c| c.na_lista) {
            let id = gpui_kit::SharedString::from(format!("coluna-{}", c.nome));
            assert!(
                p.com(|w, _| w.try_find(id).is_some()),
                "sem a coluna {}",
                c.nome
            );
        }
        p.abrir_linha(0);
        for c in cadastro.campos.iter().filter(|c| c.na_ficha) {
            assert!(p.existe(c.nome), "sem o campo {}", c.nome);
        }
        assert!(!p.textos().contains("categoria_"), "nome de coluna na tela");
        // o que so' existe na lista nao aparece para editar
        for c in cadastro.campos.iter().filter(|c| !c.na_ficha) {
            assert!(!p.existe(c.nome));
        }
    }
}

#[gpui_kit::test]
fn criado_agora_volta_para_a_pagina_dele(cx: &mut TestAppContext) {
    let mut p = Prova::nova(cx);
    p.tecla("insert");
    p.ate("a ficha", |w, _| w.try_find("nome").is_some());
    p.digitar("nome", "Ivo Zz");
    p.tecla("ctrl-s");
    p.ate_salvo();
    p.tecla("escape");
    p.ate("a lista", |w, _| w.try_find(("linha", 0usize)).is_some());
    p.ate_rotulo("faixa", "21–40 de 46");
    assert_eq!(p.escolhida(), "Ivo Zz");
}

#[gpui_kit::test]
fn salvar_espera_o_endereco_do_cep(cx: &mut TestAppContext) {
    let mut p = Prova::nova(cx);
    p.tecla("insert");
    p.ate("a ficha", |w, _| w.try_find("cep").is_some());
    p.digitar("nome", "Zz Do Cep");
    // as duas teclas seguidas, sem tempo de a resposta chegar
    p.sem_esperar(|w, cx| {
        w.click("cep", cx);
        w.input("13015000", cx);
    });
    p.sem_esperar(|w, cx| w.press("ctrl-s", cx));
    p.ate_salvo();
    assert_eq!(p.procurar("zz do cep")[0].cidade, "Campinas");
    assert_eq!(p.valor("cidade"), "Campinas");
}

#[gpui_kit::test]
fn sem_o_endereco_do_cep_nao_salva_calado(cx: &mut TestAppContext) {
    let mut p = Prova::nova(cx);
    p.abrir_linha(0);
    let antes = p.procurar("").remove(0);
    p.sem_esperar(|w, cx| {
        w.click("cep", cx);
        w.press("ctrl-a", cx);
        w.input("99999999", cx);
    });
    p.sem_esperar(|w, cx| w.press("ctrl-s", cx));
    // esperando o endereco, a ficha fica travada: nem excluir, nem sair
    p.sem_esperar(|w, _| assert_eq!(w.find("excluir").disabled(), Some(true)));
    p.ate("o aviso", |w, cx| w.notifications(cx).len() == 1);
    assert!(p.textos().contains("Ainda não salvei"), "{}", p.textos());
    assert_eq!(p.procurar("").remove(0), antes);
    p.com(|w, cx| w.clear_notifications(cx));
    p.cx.executor().advance_clock(Duration::from_secs(2));
    // avisada, a pessoa manda salvar assim mesmo
    p.tecla("ctrl-s");
    p.ate_salvo();
    assert_eq!(p.procurar("").remove(0).cep, "99999999");
}

#[gpui_kit::test]
fn ficha_a_espera_do_cep_nunca_fica_presa(cx: &mut TestAppContext) {
    let mut p = Prova::nova(cx);
    p.abrir_linha(0);
    let ficha = p.ficha();
    let mandar_salvar = |p: &mut Prova, cep: &str| {
        p.sem_esperar(|w, cx| {
            w.click("cep", cx);
            w.press("ctrl-a", cx);
            w.input(cep, cx);
        });
        p.sem_esperar(|w, cx| w.press("ctrl-s", cx));
        p.sem_esperar(|_, cx| assert!(ficha.read(cx).gravando()));
    };
    // travada, nao rele: o que foi digitado chega ao banco
    mandar_salvar(&mut p, "01310100");
    p.sem_esperar(|w, cx| ficha.update(cx, |f, cx| f.ler(w, cx)));
    // o endereco do CEP e' outro: quem decide e' a pessoa, e nada se grava antes
    p.ate("o aviso", |w, cx| w.notifications(cx).len() == 1);
    assert!(p.textos().contains("o endereço do CEP é outro"));
    assert!(p.existe("usar-endereco"));
    assert_eq!(p.procurar("")[0].rev, 1);
    p.com(|w, cx| w.clear_notifications(cx));
    p.cx.executor().advance_clock(Duration::from_secs(2));
    p.tecla("ctrl-s");
    p.ate_salvo();
    let c = p.procurar("").remove(0);
    assert_eq!((c.cep.as_str(), c.rev), ("01310100", 2));
    // a cidade ja' era do contato: o CEP novo nao a troca sozinho
    assert_eq!(c.cidade, "Campinas");
    // e se os campos forem trocados assim mesmo, ela se solta
    mandar_salvar(&mut p, "13015000");
    p.sem_esperar(|w, cx| {
        let gravado = Registro::de(&c).unwrap();
        ficha.update(cx, |f, cx| f.encher(Some(gravado), w, cx));
        assert!(!ficha.read(cx).gravando());
    });
    p.com(|w, _| assert_ne!(w.find("excluir").disabled(), Some(true)));
    // relendo, nao salva: a leitura que chega trocaria os campos no meio
    p.digitar("cidade", "Olinda");
    p.sem_esperar(|w, cx| {
        ficha.update(cx, |f, cx| f.ler(w, cx));
        w.press("ctrl-s", cx);
        assert!(!ficha.read(cx).gravando());
    });
    p.ate("a releitura", |_, cx| !ficha.read(cx).sujo(cx));
    assert_eq!(p.procurar("")[0].rev, 2);
    // o que se digita depois de pedir a releitura nao some calado
    p.sem_esperar(|w, cx| {
        ficha.update(cx, |f, cx| f.ler(w, cx));
        w.click("cidade", cx);
        w.press("ctrl-a", cx);
        w.input("Belém", cx);
    });
    p.ate("a resposta", |_, cx| !ficha.read(cx).lendo());
    assert_eq!(p.valor("cidade"), "Belém");
}

#[gpui_kit::test]
fn filtro_novo_que_falhou_comeca_da_primeira_pagina(cx: &mut TestAppContext) {
    let mut p = Prova::nova(cx);
    let casam = p.procurar("a").len();
    assert!(casam > 20, "poucos exemplos: {casam}");
    p.clicar("pag-ultima");
    p.ate_rotulo("faixa", "41–45 de 45");
    p.digitar("busca", "a");
    let lista = p.lista();
    let falhar = |p: &mut Prova| {
        p.com(|w, cx| {
            lista.update(cx, |l, cx| {
                l.aplicar_busca(w, cx);
                l.chegou(Err(Falha::interna("provocada")), cx);
            });
        });
    };
    falhar(&mut p);
    p.tecla("f5");
    p.ate_rotulo("faixa", &format!("1–20 de {casam}"));
    // andar de pagina antes de ler o filtro novo tambem comeca da primeira
    p.digitar("busca", "e");
    falhar(&mut p);
    p.com(|w, cx| lista.update(cx, |l, cx| l.ir_para(2, w, cx)));
    let casam = p.procurar("e").len();
    p.ate_rotulo("faixa", &format!("1–{} de {casam}", casam.min(20)));
}

#[gpui_kit::test]
fn pagina_que_nao_veio_nao_conta(cx: &mut TestAppContext) {
    let mut p = Prova::nova(cx);
    let lista = p.lista();
    p.com(|w, cx| {
        lista.update(cx, |l, cx| {
            l.ir_para(2, w, cx);
            l.chegou(Err(Falha::interna("provocada")), cx);
        });
    });
    assert_eq!(p.nomes().len(), 20);
    p.tecla("pagedown");
    p.ate_rotulo("faixa", "21–40 de 45");
}

#[gpui_kit::test]
fn resposta_velha_da_relacao_se_larga(cx: &mut TestAppContext) {
    let mut p = Prova::nova(cx);
    let lista = p.lista();
    p.com(|w, cx| {
        let relacao = lista.read(cx).categoria.clone().unwrap();
        relacao.update(cx, |r, cx| {
            r.chegou(0, "velha".to_owned(), Ok((Vec::new(), 0)), w, cx);
            assert_eq!(r.procurado, "");
        });
    });
}

#[gpui_kit::test]
fn valor_que_a_ficha_nao_entende_nao_vira_outro(cx: &mut TestAppContext) {
    let mut p = Prova::nova(cx);
    p.abrir_linha(0);
    let raiz = p.raiz.clone();
    let sem_ativo = Registro::de(serde_json::json!({"id": 1, "rev": 1, "nome": "Zz"})).unwrap();
    p.com(|w, cx| {
        let Tela::Ficha(f) = &raiz.read(cx).tela else {
            panic!("nao esta' na ficha")
        };
        f.clone()
            .update(cx, |f, cx| f.encher(Some(sem_ativo), w, cx));
    });
    assert!(p.existe("tentar"));
    assert!(!p.existe("salvar"));
}

#[gpui_kit::test]
fn sair_com_alteracao_pergunta(cx: &mut TestAppContext) {
    let mut p = Prova::nova(cx);
    p.abrir_linha(0);
    let nome = p.valor("nome");
    let raiz = p.raiz.clone();
    let pode = |p: &mut Prova| {
        let raiz = raiz.clone();
        p.com(|w, cx| raiz.update(cx, |r, cx| r.pode_fechar(w, cx)))
    };
    assert!(pode(&mut p));
    p.digitar("nome", "Mudei");
    p.tecla("escape");
    assert!(p.com_dialogo());
    // o foco nasce em "Cancelar": Enter fica na ficha
    p.tecla("enter");
    assert!(!p.com_dialogo());
    assert_eq!(p.valor("nome"), "Mudei");
    assert!(!pode(&mut p));
    p.clicar("cancelar");
    p.pelo_menu(Qual::Categorias);
    assert!(p.com_dialogo());
    p.clicar("confirmar");
    p.ate_nomes_de_categorias();
    assert_eq!(p.procurar("")[0].nome, nome);
}

#[gpui_kit::test]
fn a_relacao_se_acha_digitando_e_se_cria_ali(cx: &mut TestAppContext) {
    let mut p = Prova::nova(cx);
    p.tecla("insert");
    p.ate("a ficha", |w, _| w.try_find("nome").is_some());
    p.digitar("nome", "Zz Com Categoria");
    p.com(|w, cx| w.click("categoria_id", cx));
    p.com(|w, cx| w.input("Zz Nova", cx));
    p.ate("nada achado", |w, _| {
        w.find("criar-relacao").label() == Some("Criar \"Zz Nova\"")
    });
    p.clicar("criar-relacao");
    p.ate("o dialogo", |w, _| w.try_find("nova-nome").is_some());
    assert_eq!(p.valor("nova-nome"), "Zz Nova");
    p.clicar("nova-criar");
    p.ate("criar", |w, _| w.try_find("nova-nome").is_none());
    p.tecla("ctrl-s");
    p.ate_salvo();
    let c = p.procurar("zz com").remove(0);
    assert_eq!(c.categoria_nome.as_deref(), Some("Zz Nova"));
}

#[gpui_kit::test]
fn o_menu_abre_com_o_mouse_e_o_pino_fixa(cx: &mut TestAppContext) {
    let mut p = Prova::nova(cx);
    let aberto = |p: &mut Prova| p.com(|w, _| w.find("menu").expanded());
    assert_eq!(aberto(&mut p), Some(false));
    p.com(|w, cx| w.hover("menu", cx));
    assert_eq!(aberto(&mut p), Some(true));
    p.clicar("pino");
    p.com(|w, cx| w.hover("busca", cx));
    assert_eq!(aberto(&mut p), Some(true));
    p.clicar("pino");
    p.com(|w, cx| w.hover("busca", cx));
    assert_eq!(aberto(&mut p), Some(false));
    p.clicar("tema");
    let guardado = std::fs::read_to_string(p.pasta.path().join("janela.json")).unwrap();
    assert!(guardado.contains("\"tema_escuro\": false"), "{guardado}");
}

#[gpui_kit::test]
fn clicar_no_menu_nao_tira_o_teclado_da_tela(cx: &mut TestAppContext) {
    let mut p = Prova::nova(cx);
    p.abrir_linha(0);
    p.digitar("cidade", "Santos");
    for id in ["tema", "pino", "grupo-cadastro", "menu"] {
        p.clicar(id);
        assert!(
            p.com(|w, _| w.find("cidade").focused() == Some(true)),
            "{id}"
        );
    }
    p.tecla("ctrl-s");
    p.ate_salvo();
    assert_eq!(p.procurar("")[0].cidade, "Santos");
}

#[gpui_kit::test]
fn banco_que_nao_abre_mostra_o_recado(cx: &mut TestAppContext) {
    cx.executor().allow_parking();
    let pasta = tempfile::tempdir().unwrap();
    let arquivo = pasta.path().join("mockcf.db");
    std::fs::write(&arquivo, "isto nao e' um banco".repeat(500)).unwrap();
    cx.update(iniciar);
    let abertura = tokio().spawn(async move { Servicos::abrir(&arquivo).await });
    let dados = pasta.path().to_path_buf();
    let pedido = cx.update(|cx| {
        abrir_janela(
            dados,
            true,
            async { abertura.await.unwrap() },
            WindowOptions::default(),
            cx,
        )
    });
    cx.run_until_parked();
    pedido.detach();
    let janela = cx.update(|cx| cx.windows()[0]);
    let inicio = Instant::now();
    loop {
        cx.run_until_parked();
        let textos = cx
            .update_window(janela, |_, w, cx| {
                w.render_frame(cx);
                gpui_kit::base::test_support::texts(w)
                    .iter()
                    .map(|t| t.text().to_owned())
                    .collect::<String>()
            })
            .unwrap();
        if textos.contains("O arquivo do banco está estragado.") {
            assert!(!textos.contains("not a database"), "{textos}");
            return;
        }
        assert!(inicio.elapsed() < Duration::from_secs(10), "{textos}");
        std::thread::sleep(Duration::from_millis(5));
    }
}

impl Prova<'_> {
    #[track_caller]
    fn ate_nomes_de_categorias(&mut self) {
        let esperado: Vec<_> = tokio()
            .block_on(categoria::listar(
                &self.banco,
                &categoria::Filtro::default(),
                20,
                1,
            ))
            .unwrap()
            .itens
            .into_iter()
            .map(|c| c.nome)
            .collect();
        self.ate("as categorias", |w, _| {
            w.try_find(("linha", 0usize)).is_some()
        });
        let esperado: Vec<_> = esperado.iter().map(String::as_str).collect();
        self.ate_nomes(&esperado);
    }
}
