// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! O campo que escolhe um registro de outro cadastro, procurando enquanto se digita.

use std::cell::Cell;
use std::rc::Rc;

use gpui_kit::component::IndexPath;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::combobox::{Combobox, ComboboxEvent, ComboboxState};
use gpui_kit::component::searchable_list::{SearchableListDelegate, SearchableListItem};
use gpui_kit::component::{Sizable as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    App, AppContext as _, Context, Entity, EventEmitter, IntoElement, ParentElement as _, Render,
    SharedString, Styled as _, Subscription, Task, WeakEntity, Window, div,
};

use super::nova_categoria;
use super::pecas::{etiqueta, na_tela, texto};
use super::tema::tema;
use crate::servicos::{Falha, Opcao, Servicos};

impl SearchableListItem for Opcao {
    type Value = i64;

    fn title(&self) -> SharedString {
        self.nome.clone().into()
    }

    fn render(&self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let nome = match self.cor {
            Some(cor) => etiqueta(self.nome.clone(), cor, cx),
            None => div().child(self.nome.clone()),
        };
        h_flex().gap_2().child(nome).when(self.desativada, |d| {
            d.child(texto("desativada", tema(cx).texto_fraco).text_xs())
        })
    }

    fn value(&self) -> &i64 {
        &self.id
    }
}

struct Opcoes {
    itens: Vec<Opcao>,
    /// A escolhida, que pode nao estar entre as achadas: procurar outra coisa nao desfaz a escolha.
    escolhida: Option<Opcao>,
    servicos: Servicos,
    dona: WeakEntity<Relacao>,
    vez: Rc<Cell<u64>>,
    so_ativas: bool,
}

impl SearchableListDelegate for Opcoes {
    type Item = Opcao;

    fn items_count(&self, _: usize) -> usize {
        self.itens.len()
    }

    fn item(&self, ix: IndexPath) -> Option<&Opcao> {
        self.itens.get(ix.row).or_else(|| {
            self.escolhida
                .as_ref()
                .filter(|_| ix.row == self.itens.len())
        })
    }

    fn position<V>(&self, valor: &V) -> Option<IndexPath>
    where
        Opcao: SearchableListItem<Value = V>,
        V: PartialEq,
    {
        self.itens
            .iter()
            .chain(&self.escolhida)
            .position(|o| o.value() == valor)
            .map(IndexPath::new)
    }

    fn perform_search(&mut self, q: &str, window: &mut Window, cx: &mut App) -> Task<()> {
        let vez = self.vez.clone();
        Relacao::procurar(
            &self.servicos,
            self.dona.clone(),
            vez,
            q.to_owned(),
            self.so_ativas,
            window,
            cx,
        )
    }
}

/// A escolha mudou.
pub(super) struct Escolheu;

pub(super) struct Relacao {
    servicos: Servicos,
    estado: Entity<ComboboxState<Opcoes>>,
    escolhida: Option<Opcao>,
    itens: Vec<Opcao>,
    total: i64,
    pub(super) procurado: String,
    /// O numero da ultima busca pedida: a resposta de outra mais antiga se larga.
    vez: Rc<Cell<u64>>,
    falha: Option<Falha>,
    rotulo: &'static str,
    /// Na ficha: oferece criar o que nao achou, e so' as ativas. No filtro valem todas: os registros das desativadas
    /// continuam la'.
    cria: bool,
    travada: bool,
    _carga: Task<()>,
    _assinatura: Subscription,
}

impl EventEmitter<Escolheu> for Relacao {}

impl Relacao {
    pub(super) fn new(
        servicos: Servicos,
        rotulo: &'static str,
        cria: bool,
        escolhida: Option<Opcao>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let vez = Rc::new(Cell::new(0));
        let opcoes = Opcoes {
            itens: Vec::new(),
            escolhida: escolhida.clone(),
            servicos: servicos.clone(),
            dona: cx.weak_entity(),
            vez: vez.clone(),
            so_ativas: cria,
        };
        let inicial = opcoes.escolhida.iter().map(|_| IndexPath::new(0)).collect();
        let estado = cx.new(|cx| ComboboxState::new(opcoes, inicial, window, cx).searchable(true));
        let assinatura = cx.subscribe_in(&estado, window, Self::ouvir);
        let carga = Self::procurar(
            &servicos,
            cx.weak_entity(),
            vez.clone(),
            String::new(),
            cria,
            window,
            cx,
        );
        Self {
            servicos,
            estado,
            escolhida,
            itens: Vec::new(),
            total: 0,
            procurado: String::new(),
            vez,
            falha: None,
            rotulo,
            cria,
            travada: false,
            _carga: carga,
            _assinatura: assinatura,
        }
    }

    pub(super) fn escolhida(&self) -> Option<&Opcao> {
        self.escolhida.as_ref()
    }

    pub(super) fn travar(&mut self, sim: bool, cx: &mut Context<Self>) {
        self.travada = sim;
        cx.notify();
    }

    /// Poe a escolha sem avisar: quem chama ja' sabe.
    pub(super) fn definir(
        &mut self,
        opcao: Option<Opcao>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.escolhida = opcao;
        self.trocar_itens(window, cx);
        let valores: Vec<i64> = self.escolhida.iter().map(|o| o.id).collect();
        self.estado
            .update(cx, |e, cx| e.set_selected_values(&valores, window, cx));
        cx.notify();
    }

    fn trocar_itens(&self, window: &mut Window, cx: &mut Context<Self>) {
        let opcoes = Opcoes {
            itens: self.itens.clone(),
            escolhida: self.escolhida.clone(),
            servicos: self.servicos.clone(),
            dona: cx.weak_entity(),
            vez: self.vez.clone(),
            so_ativas: self.cria,
        };
        self.estado
            .update(cx, |e, cx| e.set_items(opcoes, window, cx));
    }

    fn procurar(
        servicos: &Servicos,
        dona: WeakEntity<Self>,
        contador: Rc<Cell<u64>>,
        q: String,
        so_ativas: bool,
        window: &mut Window,
        cx: &mut App,
    ) -> Task<()> {
        let vez = contador.get() + 1;
        contador.set(vez);
        let pedido = servicos.categorias(q.clone(), so_ativas);
        window.spawn(cx, async move |cx| {
            let r = pedido.await;
            na_tela(dona.update_in(cx, |this, window, cx| {
                this.chegou(vez, q, r, window, cx);
            }));
        })
    }

    pub(super) fn chegou(
        &mut self,
        vez: u64,
        q: String,
        r: Result<(Vec<Opcao>, i64), Falha>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if vez != self.vez.get() {
            return;
        }
        self.procurado = q;
        match r {
            Ok((itens, total)) => {
                self.itens = itens;
                self.total = total;
                self.falha = None;
            }
            Err(f) => {
                self.itens.clear();
                self.total = 0;
                self.falha = Some(f);
            }
        }
        self.trocar_itens(window, cx);
        cx.notify();
    }

    #[cfg(test)]
    pub(super) fn procurar_ja(&mut self, q: &str, window: &mut Window, cx: &mut Context<Self>) {
        self._carga = Self::procurar(
            &self.servicos,
            cx.weak_entity(),
            self.vez.clone(),
            q.to_owned(),
            self.cria,
            window,
            cx,
        );
    }

    /// O que a procura oferece.
    #[cfg(test)]
    pub(super) fn oferecidas(&self) -> Vec<(String, bool)> {
        self.itens
            .iter()
            .map(|o| (o.nome.clone(), o.desativada))
            .collect()
    }

    fn ouvir(
        &mut self,
        estado: &Entity<ComboboxState<Opcoes>>,
        evento: &ComboboxEvent<Opcoes>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !matches!(evento, ComboboxEvent::Change(_)) {
            return;
        }
        self.escolhida = estado.read(cx).selection().first().map(|(_, o)| o.clone());
        self.trocar_itens(window, cx);
        cx.emit(Escolheu);
        cx.notify();
    }

    /// Escolhe a que acabou de ser criada e avisa.
    pub(super) fn criada(&mut self, o: Opcao, window: &mut Window, cx: &mut Context<Self>) {
        self.definir(Some(o), window, cx);
        cx.emit(Escolheu);
    }
}

impl Render for Relacao {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let fraco = tema(cx).texto_fraco;
        let faltam = self.total > self.itens.len() as i64;
        let resumo = faltam.then(|| {
            SharedString::from(format!(
                "Mostrando {} de {}. Digite para achar as outras.",
                self.itens.len(),
                self.total
            ))
        });
        let nada: SharedString = self.falha.as_ref().map_or_else(
            || "Nada com esse nome.".into(),
            |f| f.mensagem.clone().into(),
        );
        let procurado = self.procurado.trim().to_owned();
        let rotulo_criar = SharedString::from(if procurado.is_empty() {
            "Criar nova".to_owned()
        } else {
            format!("Criar \"{procurado}\"")
        });
        let cria = self.cria;
        let dona = cx.weak_entity();
        let servicos = self.servicos.clone();
        Combobox::new(&self.estado)
            .placeholder(self.rotulo)
            .search_placeholder("Digite para procurar")
            .cleanable(true)
            .disabled(self.travada)
            .empty(move |_, _| div().p_3().text_color(fraco).child(nada.clone()))
            .when(cria || resumo.is_some(), |c| {
                c.footer(move |_, _| {
                    let dona = dona.clone();
                    let servicos = servicos.clone();
                    let procurado = procurado.clone();
                    v_flex()
                        .when_some(resumo.clone(), |d, r| {
                            d.child(div().p_2().text_xs().text_color(fraco).child(r))
                        })
                        .when(cria, |d| {
                            d.child(
                                Button::new("criar-relacao")
                                    .ghost()
                                    .small()
                                    .label(rotulo_criar.clone())
                                    .on_click(move |_, window, cx| {
                                        nova_categoria::abrir(
                                            servicos.clone(),
                                            dona.clone(),
                                            &procurado,
                                            window,
                                            cx,
                                        );
                                    }),
                            )
                        })
                })
            })
    }
}
