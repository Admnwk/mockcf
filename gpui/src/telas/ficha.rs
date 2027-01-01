// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! A ficha de um registro, montada pelo dicionario.

use std::cell::Cell;
use std::collections::BTreeMap;
use std::rc::Rc;

use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{Input, InputEvent, InputState, MovePageDown, MovePageUp};
use gpui_kit::component::searchable_list::{SearchableListItem, SearchableVec};
use gpui_kit::component::select::{Select, SelectEvent, SelectState};
use gpui_kit::component::switch::Switch;
use gpui_kit::component::{Disableable as _, IndexPath, Sizable as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, AppContext as _, Context, Div, Entity, EventEmitter, FocusHandle,
    InteractiveElement as _, IntoElement, ParentElement as _, Render, Role, ScrollHandle,
    SharedString, StatefulInteractiveElement as _, Styled as _, Subscription, Task,
    TestSupportExt as _, Window, canvas, div, px,
};
use mockcf_core::categoria::{CORES, Cor};
use mockcf_core::cep::Cep;
use mockcf_core::dicionario::{Cadastro, Campo, TipoCampo};
use mockcf_core::pagina::Vizinhos;
use serde_json::{Map, Value, json};

use super::pecas::{
    avisar_certo, avisar_erro, aviso, campo, cartao, confirmar, em_texto, etiqueta, icone, ler_cor,
    na_tela, seminegrito, sortear_chave, texto,
};
use super::raiz::{Destino, Recado};
use super::relacao::{Escolheu, Relacao};
use super::tema::tema;
use super::{Anterior, Salvar, Seguinte, Voltar};
use crate::regras;
use crate::servicos::{
    Aberto, Ajustes, Falha, Filtro, Lugar, Opcao, Qual, Registro, Salvo, Servicos,
};

#[derive(Clone)]
pub(super) struct ItemCor(Cor, &'static str);

impl SearchableListItem for ItemCor {
    type Value = Cor;

    fn title(&self) -> SharedString {
        self.1.into()
    }

    fn render(&self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        etiqueta(self.1, self.0, cx)
    }

    fn value(&self) -> &Cor {
        &self.0
    }
}

pub(super) type EscolhaCor = SelectState<SearchableVec<ItemCor>>;

pub(super) fn escolha_cor(cor: Cor, window: &mut Window, cx: &mut App) -> Entity<EscolhaCor> {
    let itens: Vec<_> = CORES.into_iter().map(|(c, _, r)| ItemCor(c, r)).collect();
    let escolhida = itens.iter().position(|i| i.0 == cor).map(IndexPath::new);
    cx.new(|cx| SelectState::new(SearchableVec::new(itens), escolhida, window, cx))
}

enum Controle {
    Texto(Entity<InputState>),
    Liga(bool),
    Cor(Entity<EscolhaCor>),
    Relacao(Entity<Relacao>),
}

/// O nome da faixa de falha em `Ficha::a_vista`. Nenhum campo se chama assim.
const FAIXA: &str = "aviso";

pub(super) struct Ficha {
    servicos: Servicos,
    qual: Qual,
    cadastro: Cadastro,
    ajustes: Ajustes,
    id: Option<i64>,
    filtro: Filtro,
    registro: Option<Registro>,
    lugar: Option<Lugar>,
    campos: Vec<(Campo, Controle)>,
    original: Map<String, Value>,
    erros: BTreeMap<&'static str, String>,
    falha: Option<Falha>,
    pronta: bool,
    aviso_cep: Option<SharedString>,
    /// O CEP ja' procurado: mexer na pontuacao dele nao procura de novo.
    cep_visto: Option<String>,
    /// O que o ultimo CEP escreveu em cada campo.
    posto_pelo_cep: BTreeMap<&'static str, String>,
    /// O endereco achado que nao entrou por cima do digitado: a pessoa e' que decide.
    endereco_do_cep: Option<Cep>,
    /// Identifica o pedido de criacao: o clique repetido, ou o envio cuja resposta se perdeu, nao cria dois.
    pub(super) chave: String,
    gravando: bool,
    /// O que se grava e' a exclusao.
    excluindo: bool,
    foco: FocusHandle,
    rolagem: ScrollHandle,
    /// O que o proximo desenho tem de trazer para dentro da vista: um campo, ou a `FAIXA`.
    a_vista: Rc<Cell<Option<&'static str>>>,
    leitura: Option<Task<()>>,
    busca_cep: Option<Task<()>>,
    /// Pediram para salvar com o CEP ainda em busca: a ficha espera travada, e salva quando o endereco chegar.
    salvar_depois: bool,
    _assinaturas: Vec<Subscription>,
}

impl EventEmitter<Recado> for Ficha {}

impl Ficha {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn new(
        servicos: Servicos,
        qual: Qual,
        cadastro: Cadastro,
        ajustes: Ajustes,
        id: Option<i64>,
        filtro: Filtro,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let mut assinaturas = Vec::new();
        let campos: Vec<_> = cadastro
            .campos
            .iter()
            .filter(|c| c.na_ficha)
            .map(|c| {
                let controle = Self::controle(c, &servicos, &mut assinaturas, window, cx);
                (c.clone(), controle)
            })
            .collect();
        let foco = cx.focus_handle();
        foco.focus(window, cx);
        let mut nova = Self {
            servicos,
            qual,
            cadastro,
            ajustes,
            id,
            filtro,
            registro: None,
            lugar: None,
            campos,
            original: Map::new(),
            erros: BTreeMap::new(),
            falha: None,
            pronta: false,
            aviso_cep: None,
            cep_visto: None,
            posto_pelo_cep: BTreeMap::new(),
            endereco_do_cep: None,
            chave: sortear_chave(),
            gravando: false,
            excluindo: false,
            foco,
            rolagem: ScrollHandle::new(),
            a_vista: Rc::default(),
            leitura: None,
            busca_cep: None,
            salvar_depois: false,
            _assinaturas: assinaturas,
        };
        nova.ler(window, cx);
        nova
    }

    fn controle(
        c: &Campo,
        servicos: &Servicos,
        assinaturas: &mut Vec<Subscription>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Controle {
        let nome = c.nome;
        match c.tipo {
            TipoCampo::Liga => Controle::Liga(true),
            TipoCampo::Cor => {
                let estado = escolha_cor(Cor::Acento, window, cx);
                assinaturas.push(cx.subscribe(
                    &estado,
                    move |this, _, _: &SelectEvent<SearchableVec<ItemCor>>, cx| {
                        this.erros.remove(nome);
                        cx.notify();
                    },
                ));
                Controle::Cor(estado)
            }
            TipoCampo::Relacao => {
                let servicos = servicos.clone();
                let estado = cx.new(|cx| Relacao::new(servicos, "Escolha", true, None, window, cx));
                assinaturas.push(cx.subscribe(&estado, move |this, _, _: &Escolheu, cx| {
                    this.erros.remove(nome);
                    cx.notify();
                }));
                Controle::Relacao(estado)
            }
            tipo => {
                let estado = cx.new(|cx| InputState::new(window, cx));
                assinaturas.push(cx.subscribe_in(
                    &estado,
                    window,
                    move |this, estado, evento, window, cx| match evento {
                        InputEvent::Change => {
                            this.erros.remove(nome);
                            if tipo == TipoCampo::Cep {
                                this.buscar_cep(estado, window, cx);
                            }
                            cx.notify();
                        }
                        InputEvent::PressEnter { .. } => this.salvar(window, cx),
                        InputEvent::Blur => {
                            this.arrumar(tipo, estado, window, cx);
                            cx.notify();
                        }
                        InputEvent::Focus => {}
                    },
                ));
                Controle::Texto(estado)
            }
        }
    }

    #[cfg(test)]
    pub(super) fn gravando(&self) -> bool {
        self.gravando
    }

    /// O que a ficha espera terminar, como se diz a' pessoa.
    pub(super) fn fazendo(&self) -> Option<&'static str> {
        match (self.gravando, self.excluindo) {
            (false, _) => None,
            (true, false) => Some("salvando"),
            (true, true) => Some("excluindo"),
        }
    }

    pub(super) fn sujo(&self, cx: &App) -> bool {
        self.pronta && self.modelo(cx) != self.original
    }

    /// O que esta' na ficha agora, no formato que o nucleo recebe.
    fn modelo(&self, cx: &App) -> Map<String, Value> {
        self.campos
            .iter()
            .map(|(c, controle)| {
                let v = match controle {
                    Controle::Texto(i) => json!(i.read(cx).value().as_ref()),
                    Controle::Liga(b) => json!(b),
                    Controle::Cor(s) => json!(s.read(cx).selected_value()),
                    Controle::Relacao(r) => json!(r.read(cx).escolhida().map(|o| o.id)),
                };
                (c.nome.to_owned(), v)
            })
            .collect()
    }

    /// O campo que a ficha nao sabe mostrar. Um valor de reserva pareceria certo, e o proximo "Salvar" o gravaria.
    fn ilegivel(&self, r: &Registro) -> Option<&'static str> {
        self.campos.iter().map(|(c, _)| c).find_map(|c| {
            let v = r.valor(c.nome);
            let serve = match c.tipo {
                TipoCampo::Liga => v.is_boolean(),
                TipoCampo::Cor => ler_cor(v).is_some(),
                TipoCampo::Relacao => v.is_null() || v.is_i64(),
                _ => v.is_string() || v.is_null(),
            };
            (!serve).then_some(c.nome)
        })
    }

    pub(super) fn encher(
        &mut self,
        r: Option<Registro>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(campo) = r.as_ref().and_then(|r| self.ilegivel(r)) {
            self.nao_leu(Falha::interna(format!("nao sei mostrar o campo {campo}")));
            return;
        }
        for (c, controle) in &mut self.campos {
            match controle {
                Controle::Texto(i) => {
                    let valor = r
                        .as_ref()
                        .map_or_else(String::new, |r| em_texto(c, r, &self.ajustes));
                    i.update(cx, |i, cx| i.set_value(valor, window, cx));
                }
                Controle::Liga(b) => {
                    // o novo nasce ligado
                    *b = r
                        .as_ref()
                        .is_none_or(|r| r.valor(c.nome).as_bool() == Some(true));
                }
                Controle::Cor(s) => {
                    let cor = r
                        .as_ref()
                        .map_or(Some(Cor::Acento), |r| ler_cor(r.valor(c.nome)));
                    if let Some(cor) = cor {
                        s.update(cx, |s, cx| s.set_selected_value(&cor, window, cx));
                    }
                }
                Controle::Relacao(rel) => {
                    let opcao = r.as_ref().and_then(|r| {
                        Some(Opcao {
                            id: r.valor(c.nome).as_i64()?,
                            nome: em_texto(c, r, &self.ajustes),
                            cor: ler_cor(r.valor(&regras::par_da_relacao(c.nome, "cor"))),
                            desativada: false,
                        })
                    });
                    rel.update(cx, |rel, cx| rel.definir(opcao, window, cx));
                }
            }
        }
        self.registro = r;
        self.erros.clear();
        self.aviso_cep = None;
        self.busca_cep = None;
        self.endereco_do_cep = None;
        self.posto_pelo_cep.clear();
        self.cep_visto = self.campos.iter().find_map(|(c, controle)| match controle {
            Controle::Texto(i) if c.tipo == TipoCampo::Cep => {
                regras::cep_inteiro(&i.read(cx).value())
            }
            _ => None,
        });
        if std::mem::take(&mut self.salvar_depois) {
            self.travar(false, cx);
        }
        self.pronta = true;
        self.original = self.modelo(cx);
    }

    fn nao_leu(&mut self, f: Falha) {
        self.pronta = false;
        self.registro = None;
        self.lugar = None;
        self.falha = Some(f);
    }

    #[cfg(test)]
    pub(super) fn relacao(&self) -> Entity<Relacao> {
        self.campos
            .iter()
            .find_map(|(_, controle)| match controle {
                Controle::Relacao(r) => Some(r.clone()),
                _ => None,
            })
            .unwrap()
    }

    #[cfg(test)]
    pub(super) fn lendo(&self) -> bool {
        self.leitura.is_some()
    }

    pub(super) fn ler(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // a releitura trocaria os campos debaixo do que se grava
        if self.gravando {
            return;
        }
        self.falha = None;
        let Some(id) = self.id else {
            self.encher(None, window, cx);
            self.focar("nome", window, cx);
            return;
        };
        let pedido = self
            .servicos
            .abrir_registro(self.qual, id, self.filtro.clone());
        let antes = self.pronta.then(|| self.modelo(cx));
        self.leitura = Some(cx.spawn_in(window, async move |this, cx| {
            let r = pedido.await;
            na_tela(this.update_in(cx, |this, window, cx| {
                this.leitura = None;
                // o que se digitou depois do pedido vale mais que ele: trocar os campos agora o apagaria sem aviso
                if antes.is_some_and(|a| this.modelo(cx) != a) {
                    avisar_erro("Não troquei: você mudou um campo.", window, cx);
                    cx.notify();
                    return;
                }
                match r {
                    Ok(Aberto {
                        registro,
                        lugar,
                        ajustes,
                    }) => {
                        this.ajustes = ajustes.clone();
                        this.lugar = Some(lugar);
                        this.encher(Some(registro), window, cx);
                        cx.emit(Recado::Ajustes(ajustes));
                    }
                    Err(f) => this.nao_leu(f),
                }
                cx.notify();
            }));
        }));
        cx.notify();
    }

    fn focar(&self, nome: &str, window: &mut Window, cx: &mut Context<Self>) {
        for (c, controle) in &self.campos {
            if c.nome == nome
                && let Controle::Texto(i) = controle
            {
                i.update(cx, |i, cx| i.focus(window, cx));
            }
        }
    }

    fn travar(&mut self, sim: bool, cx: &mut Context<Self>) {
        self.gravando = sim;
        for (_, controle) in &self.campos {
            if let Controle::Relacao(r) = controle {
                r.update(cx, |r, cx| r.travar(sim, cx));
            }
        }
        cx.notify();
    }

    fn salvar(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.gravando
            || self.leitura.is_some()
            || !self.pronta
            || (self.id.is_some() && !self.sujo(cx))
        {
            return;
        }
        if self.busca_cep.is_some() {
            self.salvar_depois = true;
            self.travar(true, cx);
            return;
        }
        self.falha = None;
        self.erros.clear();
        let mut corpo = self.modelo(cx);
        match &self.registro {
            Some(r) => corpo.insert("rev".to_owned(), json!(r.rev())),
            None => corpo.insert("chave".to_owned(), json!(self.chave)),
        };
        let pedido = self
            .servicos
            .salvar(self.qual, self.id, corpo, self.filtro.clone());
        self.travar(true, cx);
        // solta: a ficha nao sai da tela enquanto grava, e a gravacao tem de contar como terminou
        cx.spawn_in(window, async move |this, cx| {
            let r = pedido.await;
            na_tela(this.update_in(cx, |this, window, cx| {
                this.travar(false, cx);
                match r {
                    Ok(salvo) => this.gravou(salvo, window, cx),
                    Err(f) => this.recusou(f, window, cx),
                }
            }));
        })
        .detach();
    }

    pub(super) fn gravou(&mut self, salvo: Salvo, window: &mut Window, cx: &mut Context<Self>) {
        avisar_certo("Salvo.", window, cx);
        self.id = Some(salvo.registro.id());
        match salvo.lugar {
            Ok(l) => self.lugar = Some(l),
            Err(f) => avisar_erro(
                format!("Salvo, mas não li o lugar na lista: {}", f.mensagem),
                window,
                cx,
            ),
        }
        self.encher(Some(salvo.registro), window, cx);
    }

    fn recusou(&mut self, f: Falha, window: &mut Window, cx: &mut Context<Self>) {
        match f.campo {
            Some(nome) if self.campos.iter().any(|(c, _)| c.nome == nome) => {
                self.erros.insert(nome, f.mensagem);
                self.focar(nome, window, cx);
                self.a_vista.set(Some(nome));
            }
            _ => self.falhou(f),
        }
        cx.notify();
    }

    /// Com a ficha rolada, a faixa nasceria fora da vista e o botao pareceria nao ter feito nada.
    fn falhou(&mut self, f: Falha) {
        self.falha = Some(f);
        self.a_vista.set(Some(FAIXA));
    }

    /// Poe o elemento onde a ficha sabe rolar ate' ele, quando `a_vista` o pede pelo nome.
    fn rolavel(&self, nome: &'static str, elemento: Div) -> Div {
        let (pedido, rolagem) = (self.a_vista.clone(), self.rolagem.clone());
        elemento.relative().child(
            canvas(
                move |onde, window, _| {
                    if pedido.get() != Some(nome) {
                        return;
                    }
                    pedido.set(None);
                    let vista = rolagem.bounds();
                    let mut ate = rolagem.offset();
                    if onde.top() < vista.top() {
                        ate.y += vista.top() - onde.top() + px(8.);
                    } else if onde.bottom() > vista.bottom() {
                        ate.y -= onde.bottom() - vista.bottom() + px(8.);
                    } else {
                        return;
                    }
                    rolagem.set_offset(ate);
                    // este quadro ja' tem o lugar de tudo: a rolagem vale no proximo
                    window.on_next_frame(|window, _| window.refresh());
                },
                |_, (), _, _| {},
            )
            .absolute()
            .size_full()
            .top_0()
            .left_0(),
        )
    }

    /// A resposta do primeiro envio se perdeu e a pessoa mudou os dados: so' ela sabe se quer mesmo dois cadastros.
    fn salvar_como_outro(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.chave = sortear_chave();
        self.salvar(window, cx);
    }

    /// Outra pessoa excluiu este registro: a ficha passa a ser a de um novo, com o que esta' digitado.
    fn salvar_como_novo(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.id = None;
        self.registro = None;
        self.lugar = None;
        self.salvar_como_outro(window, cx);
    }

    fn ver_atual(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.sujo(cx) {
            self.ler(window, cx);
            return;
        }
        let ficha = cx.weak_entity();
        confirmar(
            "Descartar as alterações?",
            "O que você digitou some, e a ficha volta como está gravada agora.",
            "Descartar",
            window,
            cx,
            move |window, cx| {
                na_tela(ficha.update(cx, |f, cx| f.ler(window, cx)));
            },
        );
    }

    fn excluir(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(r) = &self.registro else { return };
        if self.gravando {
            return;
        }
        let ficha = cx.weak_entity();
        confirmar(
            "Excluir",
            format!("Excluir \"{}\"? Não dá para desfazer.", r.nome()),
            "Excluir",
            window,
            cx,
            move |window, cx| {
                na_tela(ficha.update(cx, |f, cx| f.excluir_ja(window, cx)));
            },
        );
    }

    fn excluir_ja(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(r) = &self.registro else { return };
        let pedido = self.servicos.excluir(self.qual, r);
        self.falha = None;
        self.excluindo = true;
        self.travar(true, cx);
        cx.spawn_in(window, async move |this, cx| {
            let r = pedido.await;
            na_tela(this.update_in(cx, |this, window, cx| {
                this.excluindo = false;
                this.travar(false, cx);
                match r {
                    Ok(recado) => {
                        avisar_certo(recado, window, cx);
                        cx.emit(Recado::Sair(this.lista_de_volta()));
                    }
                    Err(f) => {
                        this.falhou(f);
                        cx.notify();
                    }
                }
            }));
        })
        .detach();
    }

    /// A pagina da lista onde este registro esta', com ele escolhido.
    fn lista_de_volta(&self) -> Destino {
        let pagina = self.lugar.as_ref().and_then(|l| {
            let posicao = l.vizinhos.posicao?;
            Some(regras::pagina_da_posicao(posicao, l.por_pagina))
        });
        Destino::Lista {
            qual: self.qual,
            filtro: self.filtro.clone(),
            pagina: pagina.unwrap_or(1),
            escolhido: self.id,
        }
    }

    fn voltar(&mut self, cx: &mut Context<Self>) {
        cx.emit(Recado::Ir(self.lista_de_volta()));
    }

    fn ir_para(&mut self, id: Option<i64>, cx: &mut Context<Self>) {
        if id.is_some() && id != self.id {
            cx.emit(Recado::Ir(Destino::Ficha {
                qual: self.qual,
                id,
                filtro: self.filtro.clone(),
            }));
        }
    }

    fn vizinho(&self, qual: impl Fn(&Vizinhos) -> Option<i64>) -> Option<i64> {
        self.lugar.as_ref().and_then(|l| qual(&l.vizinhos))
    }

    /// Ao sair do campo, tira o espaco que veio na colagem e poe a mascara, se o que foi digitado esta' completo.
    fn arrumar(
        &self,
        tipo: TipoCampo,
        estado: &Entity<InputState>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let digitado = estado.read(cx).value();
        let pronto = match tipo {
            TipoCampo::Telefone => regras::telefone_inteiro(&digitado).map(|d| {
                if self.ajustes.mascara_telefone {
                    regras::formatar_telefone(&d)
                } else {
                    d
                }
            }),
            TipoCampo::Cep => regras::cep_inteiro(&digitado).map(|d| regras::formatar_cep(&d)),
            _ => Some(regras::limpar(&digitado)),
        };
        if let Some(p) = pronto.filter(|p| *p != digitado.as_ref()) {
            estado.update(cx, |i, cx| i.set_value(p, window, cx));
        }
    }

    /// Completo o CEP, traz o endereco. Mudar o CEP larga a busca anterior.
    fn buscar_cep(
        &mut self,
        estado: &Entity<InputState>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let cep = regras::cep_inteiro(&estado.read(cx).value());
        if cep == self.cep_visto {
            return;
        }
        self.cep_visto.clone_from(&cep);
        self.aviso_cep = None;
        self.busca_cep = None;
        self.endereco_do_cep = None;
        let Some(cep) = cep else { return };
        let pedido = self.servicos.cep(cep);
        self.busca_cep = Some(cx.spawn_in(window, async move |this, cx| {
            let r = pedido.await;
            na_tela(this.update_in(cx, |this, window, cx| {
                this.busca_cep = None;
                let depois = std::mem::take(&mut this.salvar_depois);
                if depois {
                    this.travar(false, cx);
                }
                match r {
                    Ok(achado) => {
                        this.encaixar_endereco(achado, window, cx);
                        if depois && this.endereco_do_cep.is_some() {
                            avisar_erro(
                                "Ainda não salvei: o endereço do CEP é outro. Confira e salve de novo.",
                                window,
                                cx,
                            );
                        } else if depois {
                            this.salvar(window, cx);
                        }
                    }
                    Err(f) => {
                        this.aviso_cep = Some(f.mensagem.into());
                        // o endereco na tela pode ser o do CEP anterior: quem decide e' a pessoa
                        if depois {
                            avisar_erro(
                                "Ainda não salvei: o endereço não veio pelo CEP. Confira e salve de novo.",
                                window,
                                cx,
                            );
                        }
                    }
                }
                cx.notify();
            }));
        }));
    }

    /// O CEP so' escreve no campo vazio, ou no que ainda tem o que o CEP anterior pos. O que a pessoa digitou fica, e ela
    /// decide se troca.
    fn encaixar_endereco(&mut self, achado: Cep, window: &mut Window, cx: &mut Context<Self>) {
        let mut muda = BTreeMap::new();
        let mut ficou = false;
        for (nome, valor, i) in self.partes_do_endereco(&achado) {
            let atual = i.read(cx).value();
            let do_cep = self
                .posto_pelo_cep
                .get(nome)
                .is_some_and(|p| *p == atual.as_ref());
            if atual.trim().is_empty() || do_cep {
                muda.insert(nome, valor);
            } else if !valor.is_empty() && valor != atual.as_ref() {
                ficou = true;
            }
        }
        self.preencher(&achado, muda, window, cx);
        if ficou {
            self.aviso_cep = Some("Mantive o endereço que já estava na ficha.".into());
            self.endereco_do_cep = Some(achado);
        }
    }

    fn usar_endereco_do_cep(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(achado) = self.endereco_do_cep.take() else {
            return;
        };
        // o que a tabela nao sabe nao apaga o digitado
        let partes = self
            .partes_do_endereco(&achado)
            .into_iter()
            .filter(|(_, valor, _)| !valor.is_empty())
            .map(|(nome, valor, _)| (nome, valor))
            .collect();
        self.preencher(&achado, partes, window, cx);
        cx.notify();
    }

    fn preencher(
        &mut self,
        achado: &Cep,
        partes: BTreeMap<&'static str, String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        for (nome, _, i) in self.partes_do_endereco(achado) {
            if let Some(valor) = partes.get(nome) {
                i.update(cx, |i, cx| i.set_value(valor.clone(), window, cx));
                self.erros.remove(nome);
            }
        }
        self.posto_pelo_cep = partes;
        self.aviso_cep = Some("Endereço preenchido pela tabela de exemplo.".into());
    }

    /// Cada parte do endereco que esta ficha tem, com o valor achado e o campo dela.
    fn partes_do_endereco(&self, e: &Cep) -> Vec<(&'static str, String, Entity<InputState>)> {
        self.campos
            .iter()
            .filter_map(|(c, controle)| {
                let valor = match c.nome {
                    "logradouro" => &e.logradouro,
                    "bairro" => &e.bairro,
                    "cidade" => &e.cidade,
                    "uf" => &e.uf,
                    _ => return None,
                };
                match controle {
                    Controle::Texto(i) => Some((c.nome, valor.clone(), i.clone())),
                    _ => None,
                }
            })
            .collect()
    }

    fn topo(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let t = tema(cx);
        let seta = |id: &'static str, nome: IconName, rotulo: &'static str, para: Option<i64>| {
            Button::new(id)
                .ghost()
                .small()
                .icon(icone(nome))
                .accessibility_label(rotulo)
                .tooltip(rotulo)
                .disabled(para.is_none() || para == self.id)
                .on_click(cx.listener(move |this, _, _, cx| this.ir_para(para, cx)))
        };
        h_flex()
            .justify_between()
            .min_h(px(38.))
            .mb_3()
            .child(
                Button::new("voltar")
                    .ghost()
                    .icon(icone(IconName::ArrowLeft))
                    .label("Lista")
                    .tooltip("Esc")
                    .on_click(cx.listener(|this, _, _, cx| this.voltar(cx))),
            )
            .when_some(self.lugar.as_ref().map(|l| &l.vizinhos), |d, v| {
                let posicao = v.posicao.map_or_else(
                    || "fora do filtro".to_owned(),
                    |p| format!("{p} / {}", v.total),
                );
                d.child(
                    cartao(cx)
                        .flex()
                        .items_center()
                        .p(px(2.))
                        .child(seta(
                            "viz-primeiro",
                            IconName::ChevronFirst,
                            "Primeiro",
                            v.primeiro,
                        ))
                        .child(seta(
                            "viz-anterior",
                            IconName::ChevronLeft,
                            "Anterior (Page Up)",
                            v.anterior,
                        ))
                        .child(
                            div()
                                .id("posicao")
                                .role(Role::Status)
                                .aria_label(posicao.clone())
                                .test_support()
                                .min_w(px(78.))
                                .px_2()
                                .text_center()
                                .child(texto(posicao, t.texto)),
                        )
                        .child(seta(
                            "viz-proximo",
                            IconName::ChevronRight,
                            "Próximo (Page Down)",
                            v.proximo,
                        ))
                        .child(seta(
                            "viz-ultimo",
                            IconName::ChevronLast,
                            "Último",
                            v.ultimo,
                        )),
                )
            })
    }

    fn faixa_de_falha(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let f = self.falha.as_ref()?;
        let mut como_novo = None;
        let acao = match f.codigo {
            "rev_antiga" => Some(
                Button::new("ver-atual")
                    .label("Ver a versão atual")
                    .on_click(cx.listener(|this, _, window, cx| this.ver_atual(window, cx))),
            ),
            _ if f.chave_gasta() => Some(
                Button::new("salvar-outro")
                    .label("Salvar como outro cadastro")
                    .on_click(
                        cx.listener(|this, _, window, cx| this.salvar_como_outro(window, cx)),
                    ),
            ),
            "nao_encontrado" => {
                como_novo = self.pronta.then(|| {
                    Button::new("salvar-novo")
                        .label("Salvar como novo")
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.salvar_como_novo(window, cx);
                        }))
                });
                // com algo digitado, a moldura pergunta antes de sair
                Some(
                    Button::new("sair")
                        .label("Voltar à lista")
                        .on_click(cx.listener(|this, _, _, cx| this.voltar(cx))),
                )
            }
            _ if !self.pronta => Some(
                Button::new("tentar")
                    .label("Tentar de novo")
                    .on_click(cx.listener(|this, _, window, cx| this.ler(window, cx))),
            ),
            _ => None,
        };
        let faixa = div()
            .mb_3()
            .child(aviso(f, como_novo.into_iter().chain(acao), cx));
        Some(self.rolavel(FAIXA, faixa).into_any_element())
    }

    fn um_campo(&self, i: usize, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (c, controle) = self.campos.get(i)?;
        let colunas = match (c.nome, c.tipo) {
            ("nome" | "logradouro", _) => 6,
            (_, TipoCampo::Cep | TipoCampo::Uf) => 2,
            _ => 3,
        };
        let nao_cabe = || match controle {
            Controle::Texto(i) => regras::passou(&i.read(cx).value(), c.maximo),
            _ => None,
        };
        let erro = self
            .erros
            .get(c.nome)
            .cloned()
            .or_else(nao_cabe)
            .map(SharedString::from);
        let ajuda = match c.tipo {
            TipoCampo::Cep => self.aviso_cep.clone(),
            _ => None,
        }
        .or(c.ajuda.map(Into::into));
        let rotulo = if c.obrigatorio {
            format!("{} *", c.rotulo)
        } else {
            c.rotulo.to_owned()
        };
        let pronto = match controle {
            Controle::Texto(estado) => campo(
                rotulo,
                ajuda,
                erro,
                Input::new(estado)
                    .id(c.nome)
                    .aria_label(c.rotulo)
                    .disabled(self.gravando),
                cx,
            )
            .when(
                c.tipo == TipoCampo::Cep && self.endereco_do_cep.is_some(),
                |d| {
                    d.child(
                        Button::new("usar-endereco")
                            .outline()
                            .small()
                            .label("Usar o endereço do CEP")
                            .disabled(self.gravando)
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.usar_endereco_do_cep(window, cx);
                            })),
                    )
                },
            ),
            Controle::Cor(estado) => campo(
                rotulo,
                ajuda,
                erro,
                Select::new(estado)
                    .id(c.nome)
                    .accessibility_label(c.rotulo)
                    .disabled(self.gravando),
                cx,
            ),
            Controle::Relacao(estado) => campo(
                rotulo,
                ajuda,
                erro,
                div().id(c.nome).test_support().child(estado.clone()),
                cx,
            ),
            Controle::Liga(ligado) => div().flex().items_center().child(
                Switch::new(c.nome)
                    .label(c.rotulo)
                    .checked(*ligado)
                    .disabled(self.gravando)
                    .on_change(cx.listener(move |this, sim: &bool, _, cx| {
                        if let Some((_, Controle::Liga(b))) = this.campos.get_mut(i) {
                            *b = *sim;
                        }
                        cx.notify();
                    })),
            ),
        };
        let pronto = self.rolavel(c.nome, pronto);
        Some(pronto.col_span(colunas).into_any_element())
    }

    fn grupos(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let mut nomes: Vec<&'static str> = Vec::new();
        for (c, _) in &self.campos {
            if !nomes.contains(&c.grupo) {
                nomes.push(c.grupo);
            }
        }
        nomes
            .into_iter()
            .map(|grupo| {
                let campos: Vec<_> = (0..self.campos.len())
                    .filter(|i| self.campos.get(*i).is_some_and(|(c, _)| c.grupo == grupo))
                    .filter_map(|i| self.um_campo(i, cx))
                    .collect();
                cartao(cx)
                    .mb(px(14.))
                    .px_4()
                    .py_3()
                    .child(
                        seminegrito(div())
                            .mb_2()
                            .child(texto(grupo, tema(cx).texto)),
                    )
                    .child(
                        div()
                            .grid()
                            .grid_cols(6)
                            .gap_x(px(14.))
                            .gap_y(px(4.))
                            .children(campos),
                    )
                    .into_any_element()
            })
            .collect()
    }

    fn botoes(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let novo = self.id.is_none();
        h_flex()
            .gap_2()
            .when(!novo, |d| {
                d.child(
                    Button::new("excluir")
                        .outline()
                        .danger()
                        .label("Excluir")
                        .disabled(self.gravando)
                        .on_click(cx.listener(|this, _, window, cx| this.excluir(window, cx))),
                )
            })
            .child(div().flex_1())
            .child(
                Button::new("cancelar-ficha")
                    .ghost()
                    .label("Cancelar")
                    .on_click(cx.listener(|this, _, _, cx| this.voltar(cx))),
            )
            .child(
                Button::new("salvar")
                    .primary()
                    .label("Salvar")
                    .tooltip("Ctrl+S")
                    .loading(self.gravando)
                    .disabled(!novo && !self.sujo(cx))
                    .on_click(cx.listener(|this, _, window, cx| this.salvar(window, cx))),
            )
    }
}

impl Render for Ficha {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = tema(cx);
        let falha = self.faixa_de_falha(cx);
        let titulo = match &self.registro {
            Some(r) => format!("{}: {}", self.cadastro.rotulo, r.nome()),
            None if self.id.is_none() => self.cadastro.novo.to_owned(),
            None => self.cadastro.rotulo.to_owned(),
        };
        div()
            .id("ficha")
            .role(Role::Form)
            .aria_label(titulo)
            .key_context("Ficha")
            .test_support()
            .track_focus(&self.foco)
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&self.rolagem)
            .on_action(cx.listener(|this, _: &Salvar, window, cx| this.salvar(window, cx)))
            .on_action(cx.listener(|this, _: &Voltar, _, cx| this.voltar(cx)))
            .on_action(cx.listener(|this, _: &Anterior, _, cx| {
                this.ir_para(this.vizinho(|v| v.anterior), cx);
            }))
            .on_action(cx.listener(|this, _: &Seguinte, _, cx| {
                this.ir_para(this.vizinho(|v| v.proximo), cx);
            }))
            // num campo de uma linha estas teclas nao tem uso: andam pelos registros tambem dali
            .capture_action(cx.listener(|this, _: &MovePageUp, _, cx| {
                this.ir_para(this.vizinho(|v| v.anterior), cx);
                cx.stop_propagation();
            }))
            .capture_action(cx.listener(|this, _: &MovePageDown, _, cx| {
                this.ir_para(this.vizinho(|v| v.proximo), cx);
                cx.stop_propagation();
            }))
            .child(
                v_flex()
                    .w_full()
                    .max_w(px(860.))
                    .mx_auto()
                    .p_4()
                    .child(self.topo(cx))
                    .children(falha)
                    .when(self.pronta, |d| {
                        d.children(self.grupos(cx)).child(self.botoes(cx))
                    })
                    .when(!self.pronta && self.falha.is_none(), |d| {
                        d.child(texto("Carregando…", t.texto_fraco).p_8())
                    }),
            )
    }
}
