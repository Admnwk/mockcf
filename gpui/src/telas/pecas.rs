// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Pecas de desenho que as telas repetem.

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::label::Label;
use gpui_kit::component::notification::{Notification, NotificationType};
use gpui_kit::component::{Icon, Sizable as _, WindowExt as _, h_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    App, Div, FontWeight, Hsla, InteractiveElement as _, IntoElement, ParentElement as _,
    SharedString, Stateful, Styled as _, Window, div, px,
};
use mockcf_core::categoria::Cor;
use mockcf_core::dicionario::{Campo, TipoCampo};
use serde_json::Value;
use std::cell::Cell;
use std::rc::Rc;

use super::tema::tema;
use crate::regras;
use crate::servicos::{Ajustes, Falha, Registro};

pub(super) const CORES: [(Cor, &str); 5] = [
    (Cor::Acento, "Azul"),
    (Cor::Marca, "Laranja"),
    (Cor::Ok, "Verde"),
    (Cor::Alerta, "Amarelo"),
    (Cor::Ruim, "Vermelho"),
];

pub(super) fn ler_cor(v: &Value) -> Option<Cor> {
    CORES
        .into_iter()
        .map(|(c, _)| c)
        .find(|c| serde_json::to_value(c).is_ok_and(|x| x == *v))
}

/// O valor como a pessoa le. O que nao tem texto vira vazio.
pub(super) fn em_texto(campo: &Campo, r: &Registro, a: &Ajustes) -> String {
    let v = match campo.tipo {
        TipoCampo::Relacao => r.valor(&regras::par_da_relacao(campo.nome, "nome")),
        _ => r.valor(campo.nome),
    };
    let s = match v {
        Value::Null => return String::new(),
        Value::String(s) => s.clone(),
        outro => outro.to_string(),
    };
    match campo.tipo {
        TipoCampo::Telefone if a.mascara_telefone => regras::formatar_telefone(&s),
        TipoCampo::Cep => regras::formatar_cep(&s),
        TipoCampo::Cor => ler_cor(v)
            .and_then(|c| CORES.into_iter().find(|(x, _)| *x == c))
            .map_or(s, |(_, rotulo)| rotulo.to_owned()),
        _ => s,
    }
}

/// A cor da etiqueta, quando o valor se mostra como uma.
pub(super) fn cor_da_etiqueta(campo: &Campo, r: &Registro) -> Option<Cor> {
    match campo.tipo {
        TipoCampo::Relacao => ler_cor(r.valor(&regras::par_da_relacao(campo.nome, "cor"))),
        TipoCampo::Cor => ler_cor(r.valor(campo.nome)),
        _ => None,
    }
}

/// Texto que o leitor de tela le e que os testes enxergam: texto solto num `div` so' existe em pixels.
#[track_caller]
pub(super) fn texto(s: impl Into<SharedString>, cor: Hsla) -> Label {
    Label::new(s).min_w_0().text_color(cor)
}

pub(super) fn etiqueta(rotulo: impl Into<SharedString>, cor: Cor, cx: &App) -> Div {
    let (frente, fundo) = tema(cx).etiqueta(cor);
    div()
        .max_w_full()
        .px(px(10.))
        .py(px(1.))
        .rounded_full()
        .border_1()
        .border_color(frente)
        .bg(fundo)
        .min_w_0()
        .text_xs()
        .child(texto(rotulo, frente).truncate())
}

pub(super) fn cartao(cx: &App) -> Div {
    let t = tema(cx);
    div()
        .bg(t.superficie)
        .border_1()
        .border_color(t.borda)
        .rounded(px(10.))
}

/// O que deu errado, com o botao do que fazer.
pub(super) fn aviso(falha: &Falha, acao: Option<Button>, cx: &App) -> Stateful<Div> {
    let t = tema(cx);
    h_flex()
        .id("aviso")
        .gap_3()
        .px_3()
        .py_2()
        .rounded(px(6.))
        .border_1()
        .border_color(t.alerta_texto)
        .bg(t.alerta_fundo)
        .text_color(t.alerta_texto)
        .child(texto(falha.mensagem.clone(), t.alerta_texto).flex_1())
        .when_some(acao, |d, b| d.child(b.small().outline()))
}

pub(super) fn icone(nome: gpui_kit::assets::IconName) -> Icon {
    Icon::new(nome)
}

/// Entrega o resultado a' tela que o pediu. Se ela, ou a janela, ja' saiu, nao ha' a quem mostrar: fica no registro.
pub(super) fn na_tela<T>(r: gpui_kit::Result<T>) {
    if let Err(e) = r {
        tracing::warn!("resposta sem tela: {e}");
    }
}

/// O aviso passageiro. O texto vai como conteudo, e nao como `message`: assim o leitor de tela tambem o le.
fn notificar(
    tipo: NotificationType,
    recado: impl Into<SharedString>,
    window: &mut Window,
    cx: &mut App,
) {
    let recado = recado.into();
    let aviso = Notification::new()
        .with_type(tipo)
        .content(move |_, _, cx| texto(recado.clone(), tema(cx).texto).into_any_element());
    window.push_notification(aviso, cx);
}

pub(super) fn avisar_certo(recado: impl Into<SharedString>, window: &mut Window, cx: &mut App) {
    notificar(NotificationType::Success, recado, window, cx);
}

pub(super) fn avisar_erro(recado: impl Into<SharedString>, window: &mut Window, cx: &mut App) {
    notificar(NotificationType::Error, recado, window, cx);
}

pub(super) fn avisar(recado: impl Into<SharedString>, window: &mut Window, cx: &mut App) {
    notificar(NotificationType::Info, recado, window, cx);
}
/// Pergunta antes do que nao tem volta. O foco nasce em "Cancelar": Enter sem ler nao confirma.
pub(super) fn confirmar(
    titulo: &'static str,
    mensagem: impl Into<SharedString>,
    acao: &'static str,
    window: &mut Window,
    cx: &mut App,
    sim: impl Fn(&mut Window, &mut App) + 'static,
) {
    let mensagem = mensagem.into();
    let sim = Rc::new(sim);
    let foco = cx.focus_handle();
    let primeira = Cell::new(true);
    window.open_dialog(cx, move |dialogo, window, cx| {
        if primeira.replace(false) {
            foco.focus(window, cx);
        }
        let sim = sim.clone();
        dialogo
            .title(titulo)
            .overlay_closable(false)
            .close_button(false)
            // Enter fora dos botoes nao decide nada
            .on_ok(|_, _, _| false)
            .child(texto(mensagem.clone(), tema(cx).texto))
            .footer(
                h_flex()
                    .w_full()
                    .justify_end()
                    .gap_2()
                    .child(
                        Button::new("cancelar")
                            .label("Cancelar")
                            .track_focus(&foco)
                            .on_click(|_, window, cx| window.close_dialog(cx)),
                    )
                    .child(Button::new("confirmar").label(acao).danger().on_click(
                        move |_, window, cx| {
                            window.close_dialog(cx);
                            sim(window, cx);
                        },
                    )),
            )
    });
}

pub(super) fn seminegrito(d: Div) -> Div {
    d.font_weight(FontWeight::SEMIBOLD)
}

/// Um campo da ficha: rotulo, controle e, embaixo, o erro ou a ajuda.
pub(super) fn campo(
    rotulo: impl Into<SharedString>,
    ajuda: Option<SharedString>,
    erro: Option<SharedString>,
    controle: impl IntoElement,
    cx: &App,
) -> Div {
    let t = tema(cx);
    let (recado, cor) = match (erro, ajuda) {
        (Some(e), _) => (Some(e), t.ruim_texto),
        (None, a) => (a, t.texto_fraco),
    };
    div()
        .flex()
        .flex_col()
        .gap_1()
        .min_w_0()
        .child(texto(rotulo, t.texto_fraco).text_xs())
        .child(controle)
        .child(
            div()
                .min_h(px(20.))
                .text_xs()
                .children(recado.map(|r| texto(r, cor))),
        )
}

/// Identificador do pedido de criacao: repetir o clique nao cria dois.
pub(super) fn sortear_chave() -> String {
    uuid::Uuid::new_v4().to_string()
}
