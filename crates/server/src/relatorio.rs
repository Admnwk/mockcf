// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! O relatorio em PDF. Duas passagens: a primeira reparte o que ha' para mostrar pelas paginas, porque o rodape diz quantas
//! sao; a segunda desenha.

use krilla::color::rgb;
use krilla::geom::{PathBuilder, Point, Rect};
use krilla::metadata::Metadata;
use krilla::page::PageSettings;
use krilla::paint::Fill;
use krilla::surface::Surface;
use krilla::text::{Font, GlyphId, KrillaGlyph};
use krilla::{Document, SerializeSettings};
use mockcf_core::relatorio::{COLUNAS, Grupo, Linha, Relatorio, TITULO, VAZIO, pagina_de};
use skrifa::MetadataProvider as _;
use skrifa::charmap::Charmap;
use skrifa::instance::{LocationRef, Size};
use skrifa::metrics::GlyphMetrics;

// A4, com margem de 15 mm. As medidas sao em pontos, com o zero no alto da pagina
const LARGURA: f32 = 595.28;
const ALTURA: f32 = 841.89;
const MARGEM: f32 = 42.52;
const UTIL: f32 = LARGURA - 2.0 * MARGEM;
const FIM: f32 = ALTURA - MARGEM;
/// A parte da largura que cabe a cada coluna.
const PARTES: [f32; 4] = [0.50, 0.18, 0.26, 0.06];
const TEXTO: f32 = 9.0;
const RODAPE: f32 = 8.0;
/// O espaco em volta do texto na celula.
const AO_LADO: f32 = 4.0;
const ACIMA: f32 = 2.0;
const RISCO: f32 = 0.75;
type Cor = (u8, u8, u8);
const PRETO: Cor = (0, 0, 0);
const CINZA: Cor = (0xcc, 0xcc, 0xcc);
const FAIXA: Cor = (0xe8, 0xee, 0xf7);

const NORMAL: &[u8] = include_bytes!("../../../fontes/Roboto-Regular.ttf");
const NEGRITO: &[u8] = include_bytes!("../../../fontes/Roboto-Bold.ttf");

/// Uma fonte, com a conta da largura de cada letra. A mesma conta quebra a linha e desenha: o que foi medido e' o que sai.
struct Letra {
    fonte: Font,
    mapa: Charmap<'static>,
    larguras: GlyphMetrics<'static>,
    /// Da linha de base ao alto da linha e de uma linha a' outra, para o tamanho 1.
    subida: f32,
    entrelinha: f32,
}

impl Letra {
    fn nova(bytes: &'static [u8]) -> Result<Self, String> {
        let lida = skrifa::FontRef::new(bytes).map_err(|e| format!("fonte ilegivel: {e}"))?;
        let inteira = LocationRef::default();
        let m = lida.metrics(Size::new(1.0), inteira);
        Ok(Self {
            fonte: Font::new(bytes.into(), 0).ok_or("fonte recusada pelo gerador de PDF")?,
            mapa: lida.charmap(),
            larguras: lida.glyph_metrics(Size::new(1.0), inteira),
            subida: m.ascent + m.leading / 2.0,
            entrelinha: m.ascent - m.descent + m.leading,
        })
    }

    /// O desenho da letra e a largura dele, no tamanho 1. A que a fonte nao tem sai como um quadrado vazio, e nao some.
    fn da(&self, c: char) -> (u32, f32) {
        // CALADO-OK: a letra que a fonte nao tem aparece no papel como um quadrado vazio
        let qual = self.mapa.map(c).unwrap_or_default();
        (
            qual.to_u32(),
            // CALADO-OK: todo desenho da fonte tem largura, o do quadrado tambem; sem ela, as letras se encostariam
            self.larguras.advance_width(qual).unwrap_or_default(),
        )
    }

    fn medir(&self, texto: &str) -> f32 {
        texto.chars().map(|c| self.da(c).1).sum()
    }

    /// As linhas em que o texto cabe na largura. Quebra no espaco; a palavra que sozinha nao cabe se parte onde der.
    fn quebrar<'a>(&self, texto: &'a str, tamanho: f32, largura: f32) -> Vec<&'a str> {
        let cabe = largura / tamanho;
        if self.medir(texto) <= cabe {
            return vec![texto];
        }
        let mut linhas = Vec::new();
        let (mut inicio, mut espaco, mut ate) = (0, None, 0.0);
        for (i, c) in texto.char_indices() {
            if c == ' ' {
                espaco = Some(i);
            }
            let desta = self.da(c).1;
            // while: o que sobra da palavra, mais esta letra, ainda pode nao caber na linha nova
            while ate + desta > cabe && i > inicio {
                let (fim, volta) = match espaco.filter(|e| *e > inicio) {
                    Some(e) => (e, e + 1),
                    None => (i, i),
                };
                linhas.push(&texto[inicio..fim]);
                inicio = volta;
                espaco = None;
                // o espaco que estourou a linha fica no fim dela: a seguinte comeca depois dele
                ate = texto.get(volta..i).map_or(0.0, |t| self.medir(t));
            }
            if i >= inicio {
                ate += desta;
            }
        }
        linhas.push(&texto[inicio..]);
        linhas
    }
}

/// Um pedaco da pagina, da altura que ocupa.
enum Peca<'a> {
    Texto {
        linha: &'a str,
        negrito: bool,
        tamanho: f32,
    },
    Cabecalho,
    Linha(&'a Linha),
}

struct Pagina<'a> {
    /// A distancia ao alto da pagina e o que vai ali.
    pecas: Vec<(f32, Peca<'a>)>,
}

struct Reparte<'a> {
    normal: &'a Letra,
    negrito: &'a Letra,
    prontas: Vec<Pagina<'a>>,
    /// Onde comeca a proxima peca da pagina em curso.
    y: f32,
}

impl<'a> Reparte<'a> {
    fn cabe(&self, altura: f32) -> bool {
        self.y + altura <= FIM
    }

    fn virar(&mut self) {
        self.prontas.push(Pagina { pecas: Vec::new() });
        self.y = MARGEM;
    }

    fn por(&mut self, altura: f32, peca: Peca<'a>) {
        if let Some(p) = self.prontas.last_mut() {
            p.pecas.push((self.y, peca));
        }
        self.y += altura;
    }

    fn texto(&mut self, texto: &'a str, negrito: bool, tamanho: f32) {
        let letra = if negrito { self.negrito } else { self.normal };
        let altura = letra.entrelinha * tamanho;
        for linha in letra.quebrar(texto, tamanho, UTIL) {
            if !self.cabe(altura) {
                self.virar();
            }
            self.por(
                altura,
                Peca::Texto {
                    linha,
                    negrito,
                    tamanho,
                },
            );
        }
    }

    fn altura_da_linha(&self, linha: &Linha) -> f32 {
        let linhas = linha
            .iter()
            .zip(PARTES)
            .map(|(t, parte)| {
                self.normal
                    .quebrar(t, TEXTO, parte * UTIL - 2.0 * AO_LADO)
                    .len()
            })
            .max()
            .unwrap_or(1);
        altura_da_celula(self.normal, linhas)
    }

    fn grupo(&mut self, grupo: &'a Grupo) {
        let cabecalho = altura_da_celula(self.negrito, 1);
        let primeira = grupo
            .linhas
            .first()
            .map_or(0.0, |l| self.altura_da_linha(l));
        let titulo = self.negrito.quebrar(&grupo.titulo, 12.0, UTIL).len() as f32
            * self.negrito.entrelinha
            * 12.0;
        // titulo sozinho no pe' da pagina parece grupo vazio
        if self.cabe(12.0 + titulo + 4.0 + cabecalho + primeira) {
            self.y += 12.0;
        } else {
            self.virar();
        }
        self.texto(&grupo.titulo, true, 12.0);
        self.y += 4.0;
        self.por(cabecalho, Peca::Cabecalho);
        for linha in &grupo.linhas {
            let altura = self.altura_da_linha(linha);
            if !self.cabe(altura) {
                self.virar();
                self.por(cabecalho, Peca::Cabecalho);
            }
            self.por(altura, Peca::Linha(linha));
        }
    }
}

fn altura_da_celula(letra: &Letra, linhas: usize) -> f32 {
    linhas as f32 * letra.entrelinha * TEXTO + 2.0 * ACIMA + RISCO
}

fn repartir<'a>(r: &'a Relatorio, normal: &'a Letra, negrito: &'a Letra) -> Vec<Pagina<'a>> {
    let mut m = Reparte {
        normal,
        negrito,
        prontas: Vec::new(),
        y: MARGEM,
    };
    m.virar();
    m.texto(TITULO, true, 16.0);
    m.y += 6.0;
    for linha in &r.cabecalho {
        m.texto(linha, false, TEXTO);
        m.y += 2.0;
    }
    if r.grupos.is_empty() {
        m.y += 12.0;
        m.texto(VAZIO, false, TEXTO);
    }
    for g in &r.grupos {
        m.grupo(g);
    }
    m.prontas
}

struct Caneta<'a, 'b> {
    folha: &'a mut Surface<'b>,
    /// As letras da linha em curso: a memoria e' a mesma do comeco ao fim.
    letras: Vec<KrillaGlyph>,
}

impl Caneta<'_, '_> {
    fn cor(&mut self, (r, g, b): Cor) {
        self.folha.set_fill(Some(Fill {
            paint: rgb::Color::new(r, g, b).into(),
            ..Fill::default()
        }));
    }

    /// `y` e' o alto da linha, e nao a linha de base.
    fn escrever(&mut self, letra: &Letra, tamanho: f32, x: f32, y: f32, texto: &str) {
        if texto.is_empty() {
            return;
        }
        self.letras.clear();
        self.letras.extend(texto.char_indices().map(|(i, c)| {
            let (qual, largura) = letra.da(c);
            KrillaGlyph::new(
                GlyphId::new(qual),
                largura,
                0.0,
                0.0,
                0.0,
                i..i + c.len_utf8(),
                None,
            )
        }));
        let base = Point::from_xy(x, y + letra.subida * tamanho);
        self.folha.draw_glyphs(
            base,
            &self.letras,
            letra.fonte.clone(),
            texto,
            tamanho,
            false,
        );
    }

    fn retangulo(&mut self, cor: Cor, y: f32, altura: f32) {
        let mut risco = PathBuilder::new();
        if let Some(r) = Rect::from_xywh(MARGEM, y, UTIL, altura) {
            risco.push_rect(r);
        }
        if let Some(risco) = risco.finish() {
            self.cor(cor);
            self.folha.draw_path(&risco);
            self.cor(PRETO);
        }
    }

    fn celulas<'c>(&mut self, letra: &Letra, y: f32, textos: impl Iterator<Item = &'c str>) {
        let (mut x, mut linhas) = (MARGEM, 1);
        for (texto, parte) in textos.zip(PARTES) {
            let partes = letra.quebrar(texto, TEXTO, parte * UTIL - 2.0 * AO_LADO);
            linhas = linhas.max(partes.len());
            for (i, t) in partes.into_iter().enumerate() {
                let desce = ACIMA + i as f32 * letra.entrelinha * TEXTO;
                self.escrever(letra, TEXTO, x + AO_LADO, y + desce, t);
            }
            x += parte * UTIL;
        }
        let altura = altura_da_celula(letra, linhas);
        self.retangulo(CINZA, y + altura - RISCO, RISCO);
    }
}

/// O arquivo inteiro. O erro e' para o registro, nao para a pessoa.
pub(crate) fn desenhar(r: &Relatorio) -> Result<Vec<u8>, String> {
    let (normal, negrito) = (Letra::nova(NORMAL)?, Letra::nova(NEGRITO)?);
    let paginas = repartir(r, &normal, &negrito);
    let folha = PageSettings::from_wh(LARGURA, ALTURA).ok_or("tamanho de pagina recusado")?;
    let mut doc = Document::new_with(SerializeSettings::default());
    doc.set_metadata(
        Metadata::new()
            .title(TITULO.to_owned())
            .language("pt-BR".to_owned()),
    );
    for (i, pagina) in paginas.iter().enumerate() {
        let mut aberta = doc.start_page_with(folha.clone());
        let mut superficie = aberta.surface();
        let mut caneta = Caneta {
            folha: &mut superficie,
            letras: Vec::new(),
        };
        caneta.cor(PRETO);
        for (y, peca) in &pagina.pecas {
            match peca {
                Peca::Texto {
                    linha,
                    negrito: forte,
                    tamanho,
                } => {
                    let letra = if *forte { &negrito } else { &normal };
                    caneta.escrever(letra, *tamanho, MARGEM, *y, linha);
                }
                Peca::Cabecalho => {
                    caneta.retangulo(FAIXA, *y, altura_da_celula(&negrito, 1));
                    caneta.celulas(&negrito, *y, COLUNAS.into_iter());
                }
                Peca::Linha(l) => caneta.celulas(&normal, *y, l.iter().map(String::as_str)),
            }
        }
        let numero = pagina_de(i + 1, paginas.len());
        let x = LARGURA - MARGEM - normal.medir(&numero) * RODAPE;
        let meio = (MARGEM - normal.entrelinha * RODAPE) / 2.0;
        caneta.escrever(&normal, RODAPE, x, FIM + meio, &numero);
        superficie.finish();
        aberta.finish();
    }
    doc.finish().map_err(|e| e.to_string())
}

#[cfg(test)]
mod testes {
    use super::*;

    fn letras() -> (Letra, Letra) {
        (Letra::nova(NORMAL).unwrap(), Letra::nova(NEGRITO).unwrap())
    }

    /// `linhas` contatos em cada grupo; um em cada sete tem nome que nao cabe numa linha.
    fn grande(linhas: &[usize]) -> Relatorio {
        let grupo = |(g, n): (usize, &usize)| Grupo {
            titulo: format!("Grupo {g} ({n})"),
            linhas: (0..*n)
                .map(|i| {
                    let meio = if i % 7 == 3 {
                        "Comprido ".repeat(11)
                    } else {
                        String::new()
                    };
                    let nome = format!("Zz {meio}g{g}n{i}f");
                    [
                        nome,
                        "(11) 90000-0001".into(),
                        "São Paulo".into(),
                        "SP".into(),
                    ]
                })
                .collect(),
        };
        Relatorio {
            cabecalho: vec!["Empresa · 01/01/2027 10:00".into(), "Total".into()],
            grupos: linhas.iter().enumerate().map(grupo).collect(),
        }
    }

    fn paginas(r: &Relatorio) -> Vec<String> {
        let pdf = lopdf::Document::load_mem(&desenhar(r).unwrap()).unwrap();
        let numeros: Vec<u32> = pdf.get_pages().into_keys().collect();
        numeros
            .iter()
            .map(|n| pdf.extract_text(&[*n]).unwrap())
            .collect()
    }

    #[test]
    fn todo_contato_sai_uma_vez_e_toda_pagina_se_explica() {
        let quantos = [1, 200, 47, 90];
        let paginas = paginas(&grande(&quantos));
        assert!(paginas.len() > 5, "{} paginas", paginas.len());
        let tudo = paginas.concat();
        for (g, n) in quantos.iter().enumerate() {
            for i in 0..*n {
                assert_eq!(tudo.matches(&format!("g{g}n{i}f")).count(), 1, "g{g}n{i}");
            }
        }
        for (i, p) in paginas.iter().enumerate() {
            assert!(
                p.contains(&pagina_de(i + 1, paginas.len())),
                "pagina {i}: {p}"
            );
            for coluna in COLUNAS {
                assert!(p.contains(coluna), "pagina {i} sem {coluna}");
            }
        }
    }

    #[test]
    fn nada_passa_do_pe_e_titulo_nao_fica_sozinho() {
        let (normal, negrito) = letras();
        // um tamanho de grupo por vez: em algum deles o titulo seguinte cai bem no pe' da pagina
        for n in 30..90 {
            let r = grande(&[n, 2]);
            for p in repartir(&r, &normal, &negrito) {
                let (y, ultima) = p.pecas.last().unwrap();
                let Peca::Linha(linha) = ultima else {
                    panic!("{n}: a pagina termina em titulo ou cabecalho");
                };
                let partes = normal.quebrar(&linha[0], TEXTO, PARTES[0] * UTIL - 2.0 * AO_LADO);
                let fim = y + altura_da_celula(&normal, partes.len());
                assert!(fim <= FIM, "{n}: a linha vai ate' {fim}");
            }
        }
    }

    #[test]
    fn a_linha_quebrada_cabe_e_nao_perde_letra() {
        let (normal, _) = letras();
        for texto in [
            String::new(),
            "Ana".to_owned(),
            "Comprido ".repeat(13) + "fim",
            "W".repeat(120),
            format!("i {}", "W".repeat(120)),
            format!(". {}", "m".repeat(120)),
            format!("{} {}", "a".repeat(60), "b".repeat(60)),
            format!("Zz {} c", "é".repeat(117)),
            "漢字 emoji 😀 ".repeat(8) + "fim",
        ] {
            for largura in (20_u8..=250).map(f32::from) {
                let linhas = normal.quebrar(&texto, TEXTO, largura);
                for l in &linhas {
                    assert!(
                        normal.medir(l) * TEXTO <= largura + 0.01,
                        "{l:?} em {largura}"
                    );
                }
                let sem = |s: &str| s.replace(' ', "");
                assert_eq!(sem(&linhas.concat()), sem(&texto));
            }
        }
    }

    /// A busca do cabecalho nao tem tamanho maximo.
    #[test]
    fn filtro_enorme_vira_pagina_e_o_resto_continua() {
        let mut r = grande(&[3]);
        r.cabecalho.insert(1, "palavra ".repeat(4000));
        let paginas = paginas(&r);
        assert!(paginas.len() > 3);
        assert!(paginas.last().unwrap().contains("g0n2f"));
    }

    #[test]
    fn sem_contato_diz_que_nao_ha() {
        let paginas = paginas(&grande(&[]));
        assert_eq!(paginas.len(), 1);
        assert!(paginas[0].contains(VAZIO));
    }
}
