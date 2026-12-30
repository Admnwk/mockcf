// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! O menu lateral: estreito, abre ao passar o mouse e empurra a tela; o pino fixa.

use gpui_kit::assets::IconName;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{Icon, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnimationExt as _, AnyElement, App, Context, Div, ElementId, FontWeight,
    InteractiveElement as _, IntoElement, MouseButton, MouseDownEvent, ParentElement as _, Role,
    SharedString, SpringAnimation, SpringConfig, Stateful, StatefulInteractiveElement as _,
    Styled as _, TestSupportExt as _, Window, div, px,
};

use super::pecas::texto;
use super::raiz::{Destino, Raiz};
use super::tema::tema;
use crate::servicos::Qual;

const ESTREITO: f32 = 56.;
const INTEIRO: f32 = 240.;
/// Amortecimento critico: chega sem passar do ponto, em cerca de 0,2 s.
const MOLA: SpringConfig = SpringConfig::new(900., 60., 1.);

/// O clique no menu nao tira o foco da lista nem da ficha: os atalhos delas (Ctrl+S, F5, setas) seguem valendo. Pelo Tab, o
/// foco chega aqui do mesmo jeito.
fn sem_tomar_o_foco(_: &MouseDownEvent, window: &mut Window, _: &mut App) {
    window.prevent_default();
}

impl Raiz {
    fn item(
        &self,
        id: impl Into<ElementId>,
        rotulo: impl Into<SharedString>,
        icone: IconName,
        aberto: bool,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let t = tema(cx);
        let rotulo = rotulo.into();
        div()
            .id(id)
            .role(Role::Button)
            .aria_label(rotulo.clone())
            .focusable()
            .tab_index(0)
            .on_mouse_down(MouseButton::Left, sem_tomar_o_foco)
            .flex()
            .items_center()
            .flex_none()
            .h(px(40.))
            .mx(px(7.))
            .my(px(2.))
            .rounded(px(6.))
            .border_1()
            .border_color(gpui_kit::transparent_black())
            .overflow_hidden()
            .text_color(t.texto_fraco)
            .cursor_pointer()
            .hover(move |s| s.bg(t.superficie_2).text_color(t.texto))
            .focus_visible(move |s| s.border_color(t.acento))
            .child(
                div()
                    .flex()
                    .flex_none()
                    .w(px(40.))
                    .justify_center()
                    .child(Icon::new(icone).size(px(20.))),
            )
            .when(aberto, |d| {
                d.child(div().flex_1().min_w_0().truncate().child(rotulo.clone()))
            })
            .when(!aberto, |d| {
                d.tooltip(move |window, cx| Tooltip::new(rotulo.clone()).build(window, cx))
            })
    }

    fn filho(&self, qual: Qual, cx: &mut Context<Self>) -> Option<impl IntoElement> {
        let t = tema(cx);
        let rotulo = qual.descricao()?.rotulo;
        let ativo = self.qual() == Some(qual);
        Some(
            div()
                .id(qual.nome())
                .role(Role::Button)
                .aria_label(rotulo)
                .aria_selected(ativo)
                .test_support()
                .focusable()
                .tab_index(0)
                .on_mouse_down(MouseButton::Left, sem_tomar_o_foco)
                .flex()
                .flex_none()
                .items_center()
                .h(px(34.))
                .px(px(12.))
                .border_l_2()
                .border_color(if ativo { t.marca } else { t.borda })
                .text_color(if ativo { t.texto } else { t.texto_fraco })
                .when(ativo, |d| {
                    d.bg(t.superficie_2).font_weight(FontWeight::SEMIBOLD)
                })
                .cursor_pointer()
                .hover(move |s| s.bg(t.superficie_2).text_color(t.texto))
                .focus_visible(move |s| s.bg(t.superficie_2).border_color(t.acento))
                .child(rotulo)
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.ir(Destino::lista(qual), window, cx);
                })),
        )
    }

    pub(super) fn menu(&self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let t = tema(cx);
        // so' o foco do teclado abre o menu: o do clique ficaria preso aberto depois de o mouse sair
        let teclado =
            window.last_input_was_keyboard() && self.foco_menu.contains_focused(window, cx);
        let aberto = self.preferencias.menu_fixo() || self.sobre_menu || teclado;
        let marca = div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(10.))
            .h(px(52.))
            .px(px(8.))
            .border_b_1()
            .border_color(t.borda)
            .font_weight(FontWeight::BOLD)
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .w(px(39.))
                    .h(px(32.))
                    .rounded(px(6.))
                    .bg(t.marca)
                    .text_color(t.sobre_marca)
                    .text_xs()
                    .child("CF"),
            )
            .when(aberto, |d| {
                d.child(
                    texto(self.ajustes.empresa.clone(), t.texto)
                        .flex_1()
                        .truncate(),
                )
            });
        let itens = v_flex()
            .id("menu-itens")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .py_2()
            .child(
                // aberto ou estreito, cada item fica no mesmo lugar: o menu se abre debaixo do mouse, e o clique que ja'
                // vinha nao pode cair em outro
                self.item("grupo-cadastro", "Cadastro", IconName::Contact, aberto, cx)
                    .aria_expanded(aberto && self.grupo_aberto)
                    .test_support()
                    .when(!aberto, |d| d.text_color(t.marca))
                    .when(aberto, |d| {
                        d.child(
                            div().flex_none().mr(px(10.)).child(
                                Icon::new(if self.grupo_aberto {
                                    IconName::ChevronDown
                                } else {
                                    IconName::ChevronRight
                                })
                                .size(px(16.)),
                            ),
                        )
                    })
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.grupo_aberto = !this.grupo_aberto;
                        cx.notify();
                    })),
            )
            .when(aberto && self.grupo_aberto, |d| {
                let filhos: Vec<_> = Qual::TODOS
                    .into_iter()
                    .filter_map(|q| self.filho(q, cx).map(IntoElement::into_any_element))
                    .collect();
                d.child(v_flex().ml(px(27.)).mr(px(8.)).children(filhos))
            });
        let (rotulo_tema, icone_tema) = if t.escuro {
            ("Tema claro", IconName::Sun)
        } else {
            ("Tema escuro", IconName::Moon)
        };
        let fixo = self.preferencias.menu_fixo();
        let (rotulo_pino, icone_pino) = if fixo {
            ("Soltar menu", IconName::ChevronsLeft)
        } else {
            ("Fixar menu", IconName::ChevronsRight)
        };
        let pe = v_flex()
            .flex_none()
            .py_1()
            .border_t_1()
            .border_color(t.borda)
            .child(
                self.item("tema", rotulo_tema, icone_tema, aberto, cx)
                    .test_support()
                    .on_click(cx.listener(|this, _, window, cx| this.trocar_tema(window, cx))),
            )
            .child(
                self.item("pino", rotulo_pino, icone_pino, aberto, cx)
                    .aria_selected(fixo)
                    .test_support()
                    .on_click(cx.listener(|this, _, window, cx| this.trocar_pino(window, cx))),
            );
        let largura = if aberto { INTEIRO } else { ESTREITO };
        v_flex()
            .id("menu")
            .role(Role::Navigation)
            .aria_label("Menu principal")
            .aria_expanded(aberto)
            .test_support()
            .track_focus(&self.foco_menu)
            .on_mouse_down(MouseButton::Left, sem_tomar_o_foco)
            .flex_none()
            .h_full()
            .overflow_hidden()
            .bg(t.fundo)
            .border_r_1()
            .border_color(t.borda)
            .on_hover(cx.listener(|this, sobre: &bool, _, cx| {
                this.sobre_menu = *sobre;
                cx.notify();
            }))
            .child(marca)
            .child(itens)
            .child(pe)
            .with_spring(
                "largura-do-menu",
                SpringAnimation::new(MOLA).to(px(largura)),
                |d, w| d.w(w),
            )
            .into_any_element()
    }
}
