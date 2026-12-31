// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! A lista de um cadastro, montada pelo dicionario: busca, filtros, grade e paginas.

use std::collections::BTreeSet;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Duration;

use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{Input, InputEvent, InputState, MoveDown};
use gpui_kit::component::menu::{DropdownMenu as _, PopupMenuItem};
use gpui_kit::component::switch::Switch;
use gpui_kit::component::{Disableable as _, Sizable as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    Anchor, AnyElement, AppContext as _, ClickEvent, Context, Div, Entity, EventEmitter,
    FocusHandle, Focusable as _, FontWeight, InteractiveElement as _, IntoElement, KeyDownEvent,
    MouseButton, ParentElement as _, Render, Role, ScrollHandle, SharedString,
    StatefulInteractiveElement as _, Styled as _, Subscription, Task, TestSupportExt as _, Window,
    div, px,
};
use mockcf_core::dicionario::{Cadastro, Campo, TipoCampo};
use mockcf_core::pagina;

use super::pecas::{
    avisar_certo, avisar_erro, aviso, cartao, confirmar, cor_da_etiqueta, em_texto, etiqueta,
    icone, na_tela, seminegrito, texto,
};
use super::raiz::{Destino, Recado};
use super::relacao::{Escolheu, Relacao};
use super::sessao::Pendente;
use super::tema::tema;
use super::{
    Abaixo, Abrir, Acima, Atualizar, Buscar, Excluir, Novo, PaginaAnterior, PaginaSeguinte,
    Primeira, Ultima,
};
use crate::regras;
use crate::servicos::{Ajustes, Falha, Filtro, Pagina, Qual, Registro, Servicos};

/// Quanto a busca espera a pessoa parar de digitar.
const ESPERA_BUSCA: Duration = Duration::from_millis(200);
/// Quanto dura a procura pela letra digitada na grade.
const ESPERA_LETRA: Duration = Duration::from_millis(700);

pub(super) struct Lista {
    servicos: Servicos,
    qual: Qual,
    cadastro: Cadastro,
    ajustes: Ajustes,
    filtro: Filtro,
    /// O filtro da lista que esta' na tela.
    filtro_lido: Option<Filtro>,
    pagina: i64,
    /// O registro que deve ficar escolhido quando a leitura chegar.
    pedido: Option<i64>,
    pub(super) lista: Option<pagina::Lista<Registro>>,
    falha: Option<Falha>,
    pub(super) sel: usize,
    busca: Entity<InputState>,
    pub(super) categoria: Option<Entity<Relacao>>,
    foco: FocusHandle,
    rolagem: ScrollHandle,
    leitura: Option<Task<()>>,
    /// A pessoa mandou descer para as linhas antes de a lista do texto novo chegar.
    descer_ao_chegar: bool,
    /// Os registros com a exclusao a caminho: quem demora nao se exclui duas vezes.
    saindo: BTreeSet<i64>,
    /// Conta as desta lista e das anteriores: a janela as espera para poder fechar.
    pendente: Arc<Pendente>,
    espera: Option<Task<()>>,
    digitado: String,
    relogio: Option<Task<()>>,
    _assinaturas: Vec<Subscription>,
}

impl EventEmitter<Recado> for Lista {}

/// O peso da coluna: quanto da largura ela leva.
fn peso(c: &Campo) -> f32 {
    match (c.nome, c.tipo) {
        ("nome", _) => 3.,
        (_, TipoCampo::Uf | TipoCampo::Numero) => 0.8,
        _ => 1.7,
    }
}

fn celula(c: &Campo) -> Div {
    div()
        .flex()
        .items_center()
        .gap_2()
        .flex_grow(peso(c))
        .flex_shrink_1()
        .flex_basis(px(0.))
        .min_w_0()
        .px(px(12.))
        .when(c.tipo == TipoCampo::Numero, |d| d.justify_end())
}

fn celula_de_acoes() -> Div {
    div().flex().flex_none().w(px(48.)).justify_center()
}

impl Lista {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn new(
        servicos: Servicos,
        qual: Qual,
        cadastro: Cadastro,
        ajustes: Ajustes,
        filtro: Filtro,
        pagina: i64,
        pedido: Option<i64>,
        pendente: Arc<Pendente>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let dica = format!("Buscar por {}", cadastro.busca);
        let busca = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(dica)
                .default_value(filtro.q.clone())
        });
        let mut assinaturas = vec![cx.subscribe_in(&busca, window, Self::ouvir_busca)];
        let categoria = cadastro
            .campos
            .iter()
            .find(|c| cadastro.filtros.contains(&c.nome))
            .map(|c| {
                let (servicos, escolhida) = (servicos.clone(), filtro.categoria.clone());
                cx.new(|cx| Relacao::new(servicos, c.rotulo, false, escolhida, window, cx))
            });
        if let Some(c) = &categoria {
            assinaturas.push(
                cx.subscribe_in(c, window, |this, c, _: &Escolheu, window, cx| {
                    this.filtro.categoria = c.read(cx).escolhida().cloned();
                    this.refiltrar(window, cx);
                }),
            );
        }
        let foco = cx.focus_handle();
        foco.focus(window, cx);
        let mut nova = Self {
            servicos,
            qual,
            cadastro,
            ajustes,
            filtro,
            filtro_lido: None,
            pagina,
            pedido,
            lista: None,
            falha: None,
            sel: 0,
            busca,
            categoria,
            foco,
            rolagem: ScrollHandle::new(),
            leitura: None,
            descer_ao_chegar: false,
            saindo: BTreeSet::new(),
            pendente,
            espera: None,
            digitado: String::new(),
            relogio: None,
            _assinaturas: assinaturas,
        };
        nova.ler(window, cx);
        nova
    }

    /// Guardar a tarefa nova larga a anterior: vale so' a leitura mais nova.
    fn ler(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let pedido = self
            .servicos
            .listar(self.qual, self.filtro.clone(), self.pagina);
        self.leitura = Some(cx.spawn_in(window, async move |this, cx| {
            let r = pedido.await;
            na_tela(this.update_in(cx, |this, window, cx| {
                let desce = std::mem::take(&mut this.descer_ao_chegar) && r.is_ok();
                this.chegou(r, cx);
                // so' leva o foco de quem ainda esta' na busca
                if desce && this.busca.read(cx).focus_handle(cx).is_focused(window) {
                    this.foco.focus(window, cx);
                }
            }));
        }));
        cx.notify();
    }

    pub(super) fn chegou(&mut self, r: Result<Pagina, Falha>, cx: &mut Context<Self>) {
        self.leitura = None;
        match r {
            Ok(Pagina { lista, ajustes }) => {
                self.falha = None;
                self.filtro_lido = Some(self.filtro.clone());
                self.pagina = lista.pagina;
                let pedida = self
                    .pedido
                    .take()
                    .and_then(|id| lista.itens.iter().position(|r| r.id() == id));
                self.sel = pedida.unwrap_or_else(|| regras::andar(self.sel, 0, lista.itens.len()));
                self.saindo
                    .retain(|id| lista.itens.iter().any(|r| r.id() == *id));
                self.lista = Some(lista);
                self.rolagem.scroll_to_item(self.sel);
                self.ajustes = ajustes.clone();
                cx.emit(Recado::Ajustes(ajustes));
            }
            Err(f) => {
                self.falha = Some(f);
                // a que esta' na tela continua a valer: a proxima e a anterior se contam dela
                if self.filtro_lido.as_ref() != Some(&self.filtro) {
                    // linhas de outro filtro nao podem passar pelas deste
                    self.lista = None;
                } else if let Some(l) = &self.lista {
                    self.pagina = l.pagina;
                }
            }
        }
        cx.notify();
    }

    /// O filtro com o que esta' na caixa agora. A busca digitada pode ainda esperar a vez dela.
    fn filtro_de_agora(&self, cx: &Context<Self>) -> Filtro {
        Filtro {
            q: self.busca.read(cx).value().trim().to_owned(),
            ..self.filtro.clone()
        }
    }

    fn refiltrar(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // trocar um filtro cancela a espera: o texto vai junto, para nao se perder com ela
        self.espera = None;
        self.filtro = self.filtro_de_agora(cx);
        self.sel = 0;
        self.pagina = 1;
        self.ler(window, cx);
    }

    pub(super) fn aplicar_busca(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.filtro_de_agora(cx) != self.filtro {
            self.refiltrar(window, cx);
        }
    }

    fn ouvir_busca(
        &mut self,
        _: &Entity<InputState>,
        evento: &InputEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match evento {
            InputEvent::Change => {
                self.descer_ao_chegar = false;
                self.espera = Some(cx.spawn_in(window, async move |this, cx| {
                    cx.background_executor().timer(ESPERA_BUSCA).await;
                    na_tela(this.update_in(cx, |this, window, cx| this.aplicar_busca(window, cx)));
                }));
            }
            InputEvent::PressEnter { .. } => self.descer(0, window, cx),
            _ => {}
        }
    }

    /// Da busca para as linhas. Com texto que a lista ainda nao mostra, espera por ela: a linha de agora e' de outra busca.
    fn descer(&mut self, linha: usize, window: &mut Window, cx: &mut Context<Self>) {
        self.espera = None;
        self.aplicar_busca(window, cx);
        if self.leitura.is_some() && self.filtro_lido.as_ref() != Some(&self.filtro) {
            self.descer_ao_chegar = true;
        } else {
            self.escolher(linha, window, cx);
        }
    }

    fn limpar(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.filtro = Filtro::default();
        self.busca.update(cx, |b, cx| b.set_value("", window, cx));
        if let Some(c) = &self.categoria {
            c.update(cx, |c, cx| c.definir(None, window, cx));
        }
        self.refiltrar(window, cx);
        self.foco.focus(window, cx);
    }

    fn total_na_tela(&self) -> usize {
        self.lista.as_ref().map_or(0, |l| l.itens.len())
    }

    fn escolhido(&self) -> Option<&Registro> {
        self.lista.as_ref()?.itens.get(self.sel)
    }

    fn escolher(&mut self, i: usize, window: &mut Window, cx: &mut Context<Self>) {
        self.sel = regras::andar(i, 0, self.total_na_tela());
        self.rolagem.scroll_to_item(self.sel);
        self.foco.focus(window, cx);
        cx.notify();
    }

    fn mover(&mut self, passo: isize, window: &mut Window, cx: &mut Context<Self>) {
        let i = regras::andar(self.sel, passo, self.total_na_tela());
        self.escolher(i, window, cx);
    }

    pub(super) fn ir_para(&mut self, pagina: i64, window: &mut Window, cx: &mut Context<Self>) {
        if self.filtro_lido.as_ref() != Some(&self.filtro) {
            // a lista na tela, se ha', e' a do filtro anterior: antes de andar, le a do novo
            self.refiltrar(window, cx);
            return;
        }
        let Some(l) = &self.lista else { return };
        // com a leitura a caminho, conta da pagina pedida, e nao da que esta' na tela
        if pagina >= 1 && pagina <= l.paginas && pagina != self.pagina {
            self.pagina = pagina;
            self.ler(window, cx);
        }
    }

    fn abrir(&mut self, id: i64, cx: &mut Context<Self>) {
        cx.emit(Recado::Ir(Destino::Ficha {
            qual: self.qual,
            id: Some(id),
            filtro: self.filtro_de_agora(cx),
        }));
    }

    fn novo(&mut self, cx: &mut Context<Self>) {
        cx.emit(Recado::Ir(Destino::Ficha {
            qual: self.qual,
            id: None,
            filtro: self.filtro_de_agora(cx),
        }));
    }

    fn excluir(&mut self, r: Registro, window: &mut Window, cx: &mut Context<Self>) {
        if self.saindo.contains(&r.id()) {
            return;
        }
        let lista = cx.weak_entity();
        confirmar(
            "Excluir",
            format!("Excluir \"{}\"? Não dá para desfazer.", r.nome()),
            "Excluir",
            window,
            cx,
            move |window, cx| {
                let r = r.clone();
                na_tela(lista.update(cx, |this, cx| this.excluir_ja(&r, window, cx)));
            },
        );
    }

    fn excluir_ja(&mut self, r: &Registro, window: &mut Window, cx: &mut Context<Self>) {
        let id = r.id();
        self.saindo.insert(id);
        cx.notify();
        let pedido = self.servicos.excluir(self.qual, r);
        let pendente = self.pendente.clone();
        pendente.excluindo.fetch_add(1, Ordering::Relaxed);
        // solta: a exclusao termina e avisa mesmo se a pessoa for para outra tela
        cx.spawn_in(window, async move |this, cx| {
            let r = pedido.await;
            pendente.excluindo.fetch_sub(1, Ordering::Relaxed);
            let ficou = r.is_err();
            na_tela(cx.update(|window, cx| match r {
                Ok(recado) => avisar_certo(recado, window, cx),
                Err(f) => avisar_erro(f.mensagem, window, cx),
            }));
            na_tela(this.update_in(cx, |this, window, cx| {
                if ficou {
                    this.saindo.remove(&id);
                }
                this.ler(window, cx);
            }));
        })
        .detach();
    }

    /// Letra solta na grade acha a linha que comeca com ela.
    fn ao_teclar(&mut self, e: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let m = &e.keystroke.modifiers;
        let Some(letra) = e.keystroke.key_char.as_deref() else {
            return;
        };
        if m.control
            || m.alt
            || m.platform
            || letra.chars().all(char::is_control)
            // no meio do nome o espaco e' letra; sozinho, nao procura nada
            || (letra.trim().is_empty() && self.digitado.is_empty())
        {
            return;
        }
        self.digitado.push_str(letra);
        self.relogio = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(ESPERA_LETRA).await;
            na_tela(this.update(cx, |this, _| this.digitado.clear()));
        }));
        let achada = self.lista.as_ref().and_then(|l| {
            regras::linha_que_comeca(l.itens.iter().map(Registro::nome), &self.digitado)
        });
        if let Some(i) = achada {
            self.escolher(i, window, cx);
        }
    }

    fn ferramentas(&self, cx: &mut Context<Self>) -> impl IntoElement {
        h_flex()
            .flex_none()
            .gap(px(10.))
            .p(px(12.))
            .child(
                div()
                    .flex_1()
                    .max_w(px(460.))
                    .min_w(px(180.))
                    // a seta desce do campo para a primeira linha
                    .capture_action(cx.listener(|this, _: &MoveDown, window, cx| {
                        this.descer(this.sel, window, cx);
                        cx.stop_propagation();
                    }))
                    .child(
                        Input::new(&self.busca)
                            .id("busca")
                            .aria_label(format!("Buscar por {}", self.cadastro.busca))
                            .prefix(icone(IconName::Search).small())
                            .cleanable(true),
                    ),
            )
            .when_some(self.categoria.clone(), |d, c| {
                d.child(div().w(px(200.)).child(c))
            })
            .child(
                Switch::new("so-ativos")
                    .label("Só ativos")
                    .checked(self.filtro.so_ativos)
                    .on_change(cx.listener(|this, sim: &bool, window, cx| {
                        this.filtro.so_ativos = *sim;
                        this.refiltrar(window, cx);
                    })),
            )
            .child(div().flex_1())
            .child(
                Button::new("novo")
                    .primary()
                    .icon(icone(IconName::Plus))
                    .label(self.cadastro.novo)
                    .tooltip("Insert")
                    .on_click(cx.listener(|this, _, _, cx| this.novo(cx))),
            )
    }

    fn linha(&self, i: usize, r: &Registro, cx: &mut Context<Self>) -> AnyElement {
        let t = tema(cx);
        let id = r.id();
        let escolhida = i == self.sel;
        let desativado = r.valor(self.cadastro.campo_ativo).as_bool() == Some(false);
        let celulas: Vec<_> = self
            .cadastro
            .campos
            .iter()
            .filter(|c| c.na_lista)
            .map(|c| {
                let valor = em_texto(c, r, &self.ajustes);
                let base = celula(c);
                if c.nome == "nome" {
                    base.child(
                        texto(valor, t.acento_texto)
                            .font_weight(FontWeight::SEMIBOLD)
                            .truncate(),
                    )
                    .when(desativado, |d| {
                        d.child(texto("desativado", t.texto_fraco).flex_none().text_xs())
                    })
                } else if let Some(cor) = cor_da_etiqueta(c, r) {
                    base.child(etiqueta(valor, cor, cx))
                } else {
                    base.child(texto(valor, t.texto).truncate())
                }
            })
            .collect();
        let lista = cx.weak_entity();
        let registro = r.clone();
        let acoes = Button::new(("acoes", i))
            .ghost()
            .small()
            .icon(icone(IconName::EllipsisVertical))
            .accessibility_label(format!("Ações de {}", r.nome()))
            .tab_stop(false)
            .dropdown_menu_with_anchor(Anchor::TopRight, move |menu, _, _| {
                let (abre, exclui) = (lista.clone(), lista.clone());
                let registro = registro.clone();
                menu.item(PopupMenuItem::new("Abrir").on_click(move |_, _, cx| {
                    na_tela(abre.update(cx, |this, cx| this.abrir(id, cx)));
                }))
                .item(
                    PopupMenuItem::new("Excluir")
                        .danger()
                        .on_click(move |_, window, cx| {
                            let r = registro.clone();
                            na_tela(exclui.update(cx, |this, cx| this.excluir(r, window, cx)));
                        }),
                )
            });
        div()
            .id(("linha", i))
            .role(Role::Row)
            .aria_label(SharedString::from(r.nome().to_owned()))
            .aria_selected(escolhida)
            .aria_row_index(i)
            .test_support()
            .flex()
            .flex_none()
            .items_center()
            .h(px(42.))
            .border_b_1()
            .border_color(t.borda)
            .when(escolhida, |d| d.bg(t.superficie_2))
            .when(self.saindo.contains(&id), |d| d.opacity(0.5))
            .hover(move |s| s.bg(t.superficie_2))
            .child(
                div()
                    .w(px(2.))
                    .h_full()
                    .flex_none()
                    .when(escolhida, |d| d.bg(t.marca)),
            )
            .children(celulas)
            .child(
                celula_de_acoes()
                    // o clique nas acoes e' delas: nao escolhe nem abre a linha
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .child(acoes),
            )
            .on_click(cx.listener(move |this, e: &ClickEvent, window, cx| {
                if e.click_count() >= 2 {
                    this.abrir(id, cx);
                } else {
                    this.escolher(i, window, cx);
                }
            }))
            .into_any_element()
    }

    fn grade(&self, l: &pagina::Lista<Registro>, cx: &mut Context<Self>) -> impl IntoElement {
        let t = tema(cx);
        let titulos: Vec<_> = self
            .cadastro
            .campos
            .iter()
            .filter(|c| c.na_lista)
            .map(|c| {
                celula(c).child(
                    texto(c.rotulo, t.texto_fraco)
                        .id(SharedString::from(format!("coluna-{}", c.nome)))
                        .truncate(),
                )
            })
            .collect();
        let linhas: Vec<_> = l
            .itens
            .iter()
            .enumerate()
            .map(|(i, r)| self.linha(i, r, cx))
            .collect();
        v_flex()
            .flex_1()
            .min_h_0()
            .child(
                seminegrito(div())
                    .flex()
                    .flex_none()
                    .items_center()
                    .h(px(34.))
                    .pl(px(2.))
                    .border_b_1()
                    .border_color(t.borda)
                    .text_xs()
                    .text_color(t.texto_fraco)
                    .children(titulos)
                    .child(celula_de_acoes()),
            )
            .child(
                v_flex()
                    .id("linhas")
                    .role(Role::Table)
                    .aria_label(self.cadastro.rotulo)
                    .aria_row_count(l.itens.len())
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .track_scroll(&self.rolagem)
                    .children(linhas),
            )
    }

    fn vazia(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let filtrada = !self.filtro.vazio();
        v_flex()
            .flex_1()
            .items_center()
            .justify_center()
            .gap_3()
            .p_8()
            .child(texto(
                if filtrada {
                    "Nada neste filtro."
                } else {
                    self.cadastro.vazio
                },
                tema(cx).texto,
            ))
            .when(filtrada, |d| {
                d.child(
                    Button::new("limpar")
                        .outline()
                        .label("Limpar o filtro")
                        .on_click(cx.listener(|this, _, window, cx| this.limpar(window, cx))),
                )
            })
    }

    fn rodape(&self, l: &pagina::Lista<Registro>, cx: &mut Context<Self>) -> impl IntoElement {
        let t = tema(cx);
        let (de, ate) = regras::faixa(l.pagina, l.por_pagina, l.itens.len());
        let (atual, ultima) = (self.pagina, l.paginas);
        let seta =
            |id: &'static str, nome: IconName, rotulo: &'static str, para: i64, vale: bool| {
                Button::new(id)
                    .ghost()
                    .small()
                    .icon(icone(nome))
                    .accessibility_label(rotulo)
                    .tooltip(rotulo)
                    .disabled(!vale)
                    .on_click(
                        cx.listener(move |this, _, window, cx| this.ir_para(para, window, cx)),
                    )
            };
        h_flex()
            .flex_none()
            .justify_between()
            .px(px(12.))
            .py_2()
            .border_t_1()
            .border_color(t.borda)
            .child(
                div()
                    .id("faixa")
                    .aria_label(format!("{de}–{ate} de {}", l.total))
                    .role(Role::Status)
                    .test_support()
                    .child(texto(format!("{de}–{ate} de {}", l.total), t.texto)),
            )
            .child(
                h_flex()
                    .gap_1()
                    .child(seta(
                        "pag-primeira",
                        IconName::ChevronFirst,
                        "Primeira página",
                        1,
                        atual > 1,
                    ))
                    .child(seta(
                        "pag-anterior",
                        IconName::ChevronLeft,
                        "Página anterior (Page Up)",
                        atual - 1,
                        atual > 1,
                    ))
                    .child(texto(format!("{} / {ultima}", l.pagina), t.texto).px_2())
                    .child(seta(
                        "pag-proxima",
                        IconName::ChevronRight,
                        "Próxima página (Page Down)",
                        atual + 1,
                        atual < ultima,
                    ))
                    .child(seta(
                        "pag-ultima",
                        IconName::ChevronLast,
                        "Última página",
                        ultima,
                        atual < ultima,
                    )),
            )
    }
}

impl Render for Lista {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = tema(cx);
        let tentar = self.falha.as_ref().map(|_| {
            Button::new("tentar")
                .label("Tentar de novo")
                .on_click(cx.listener(|this, _, window, cx| this.ler(window, cx)))
        });
        let corpo = match &self.lista {
            Some(l) if !l.itens.is_empty() => self.grade(l, cx).into_any_element(),
            Some(_) => self.vazia(cx).into_any_element(),
            None => div()
                .flex_1()
                .p_8()
                .text_color(t.texto_fraco)
                .when(self.falha.is_none(), |d| {
                    d.child(texto("Carregando…", t.texto_fraco))
                })
                .into_any_element(),
        };
        let rodape = self
            .lista
            .as_ref()
            .map(|l| self.rodape(l, cx).into_any_element());
        div()
            .key_context("Lista")
            .size_full()
            .p_4()
            .on_action(cx.listener(|this, _: &Novo, _, cx| this.novo(cx)))
            .on_action(cx.listener(|this, _: &Atualizar, window, cx| this.ler(window, cx)))
            .on_action(cx.listener(|this, _: &Buscar, window, cx| {
                this.busca.update(cx, |b, cx| b.focus(window, cx));
            }))
            .child(
                cartao(cx)
                    .flex()
                    .flex_col()
                    .size_full()
                    .overflow_hidden()
                    .child(self.ferramentas(cx))
                    .when_some(self.falha.as_ref(), |d, f| {
                        d.child(div().px_3().pb_3().child(aviso(f, tentar, cx)))
                    })
                    .child(
                        v_flex()
                            .id("grade")
                            .key_context("Grade")
                            .test_support()
                            .track_focus(&self.foco)
                            .flex_1()
                            .min_h_0()
                            .on_action(cx.listener(|this, _: &Abaixo, w, cx| this.mover(1, w, cx)))
                            .on_action(cx.listener(|this, _: &Acima, w, cx| this.mover(-1, w, cx)))
                            .on_action(
                                cx.listener(|this, _: &Primeira, w, cx| this.escolher(0, w, cx)),
                            )
                            .on_action(cx.listener(|this, _: &Ultima, w, cx| {
                                this.escolher(usize::MAX, w, cx)
                            }))
                            .on_action(cx.listener(|this, _: &PaginaSeguinte, w, cx| {
                                this.ir_para(this.pagina + 1, w, cx);
                            }))
                            .on_action(cx.listener(|this, _: &PaginaAnterior, w, cx| {
                                this.ir_para(this.pagina - 1, w, cx);
                            }))
                            .on_action(cx.listener(|this, _: &Abrir, _, cx| {
                                if let Some(id) = this.escolhido().map(Registro::id) {
                                    this.abrir(id, cx);
                                }
                            }))
                            .on_action(cx.listener(|this, _: &Excluir, w, cx| {
                                if let Some(r) = this.escolhido().cloned() {
                                    this.excluir(r, w, cx);
                                }
                            }))
                            .on_key_down(cx.listener(Self::ao_teclar))
                            .child(corpo),
                    )
                    .children(rodape),
            )
    }
}
