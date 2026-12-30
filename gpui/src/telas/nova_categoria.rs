// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Criar uma categoria sem sair da ficha do contato.

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::dialog::Cancel;
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::select::Select;
use gpui_kit::component::{Disableable as _, WindowExt as _, h_flex, v_flex};
use gpui_kit::{
    App, AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render, Styled as _,
    Subscription, Task, WeakEntity, Window, px,
};
use mockcf_core::categoria::{Cor, NOME_MAXIMO};

use super::ficha::{EscolhaCor, escolha_cor};
use super::pecas::{campo, sortear_chave};
use super::relacao::Relacao;
use crate::servicos::Servicos;

struct NovaCategoria {
    servicos: Servicos,
    dona: WeakEntity<Relacao>,
    nome: Entity<InputState>,
    cor: Entity<EscolhaCor>,
    chave: String,
    erro: Option<String>,
    gravacao: Option<Task<()>>,
    _assinatura: Subscription,
}

pub(super) fn abrir(
    servicos: Servicos,
    dona: WeakEntity<Relacao>,
    nome: &str,
    window: &mut Window,
    cx: &mut App,
) {
    let nome = nome.to_owned();
    // fecha a lista de opcoes antes: o dialogo devolve o foco a quem o tinha, e a lista ja' nao estaria la'
    window.dispatch_action(Box::new(Cancel), cx);
    window
        .spawn(cx, async move |cx| {
            // erro aqui e' a janela ja' fechada
            let _ = cx.update(|window, cx| mostrar(servicos, dona, nome, window, cx));
        })
        .detach();
}

fn mostrar(
    servicos: Servicos,
    dona: WeakEntity<Relacao>,
    nome: String,
    window: &mut Window,
    cx: &mut App,
) {
    let vista = cx.new(|cx| NovaCategoria::new(servicos, dona, nome, window, cx));
    let primeira = std::cell::Cell::new(true);
    window.open_dialog(cx, move |dialogo, window, cx| {
        if primeira.replace(false) {
            vista
                .read(cx)
                .nome
                .clone()
                .update(cx, |n, cx| n.focus(window, cx));
        }
        let gravando = vista.read(cx).gravacao.is_some();
        dialogo
            .title("Nova categoria")
            .w(px(400.))
            .overlay_closable(false)
            .close_button(false)
            .keyboard(!gravando)
            // o Enter do campo ja' salva
            .on_ok(|_, _, _| false)
            .child(vista.clone())
    });
}

impl NovaCategoria {
    fn new(
        servicos: Servicos,
        dona: WeakEntity<Relacao>,
        nome: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let nome = cx.new(|cx| InputState::new(window, cx).default_value(nome));
        let assinatura =
            cx.subscribe_in(&nome, window, |this, _, evento, window, cx| match evento {
                InputEvent::PressEnter { .. } => this.salvar(window, cx),
                InputEvent::Change => {
                    this.erro = None;
                    cx.notify();
                }
                _ => {}
            });
        Self {
            servicos,
            dona,
            nome,
            cor: escolha_cor(Cor::Acento, window, cx),
            chave: sortear_chave(),
            erro: None,
            gravacao: None,
            _assinatura: assinatura,
        }
    }

    fn salvar(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.gravacao.is_some() {
            return;
        }
        self.erro = None;
        let nome = self.nome.read(cx).value().to_string();
        let cor = self
            .cor
            .read(cx)
            .selected_value()
            .copied()
            .unwrap_or(Cor::Acento);
        let pedido = self.servicos.criar_categoria(nome, cor, self.chave.clone());
        self.gravacao = Some(cx.spawn_in(window, async move |this, cx| {
            let r = pedido.await;
            // erro aqui e' a janela ja' fechada
            let _ = this.update_in(cx, |this, window, cx| {
                this.gravacao = None;
                match r {
                    Ok(o) => {
                        window.close_dialog(cx);
                        let _ = this.dona.update(cx, |d, cx| d.criada(o, window, cx));
                    }
                    Err(f) => {
                        // ja' avisada, a pessoa pode salvar de novo: vale como outro cadastro
                        if f.codigo == "chave_usada" {
                            this.chave = sortear_chave();
                        }
                        this.erro = Some(f.mensagem);
                        this.nome.update(cx, |n, cx| n.focus(window, cx));
                    }
                }
                cx.notify();
            });
        }));
        cx.notify();
    }
}

impl Render for NovaCategoria {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let gravando = self.gravacao.is_some();
        v_flex()
            .gap_1()
            .child(campo(
                format!("Nome (até {NOME_MAXIMO} letras)"),
                None,
                self.erro.clone().map(Into::into),
                Input::new(&self.nome)
                    .id("nova-nome")
                    .aria_label("Nome")
                    .disabled(gravando),
                cx,
            ))
            .child(campo(
                "Cor da etiqueta",
                None,
                None,
                Select::new(&self.cor)
                    .id("nova-cor")
                    .accessibility_label("Cor da etiqueta")
                    .disabled(gravando),
                cx,
            ))
            .child(
                h_flex()
                    .justify_end()
                    .gap_2()
                    .child(
                        Button::new("nova-cancelar")
                            .label("Cancelar")
                            .disabled(gravando)
                            .on_click(|_, window, cx| window.close_dialog(cx)),
                    )
                    .child(
                        Button::new("nova-criar")
                            .label("Criar")
                            .primary()
                            .loading(gravando)
                            .on_click(cx.listener(|this, _, window, cx| this.salvar(window, cx))),
                    ),
            )
    }
}
