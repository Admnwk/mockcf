// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! O relatorio em PDF: quanto demora, quanto gasta e o que acontece com quem usa o programa enquanto ele sai.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

use super::{Medidor, certo, igual, mega, milissegundos, nome};
use crate::Falha;
use crate::pedido::{Cliente, Resposta};
use crate::servidor::{Programa, Vigia, consumo};

const RELATORIO: &str = "/relatorios/contatos";
/// Por menos que caiba no tempo, a mediana sai de tres.
const MINIMO: usize = 3;
/// Quantas paginas a mais um arquivo pode ter: cada gerador tem a sua entrelinha.
const FOLGA_DE_PAGINAS: f64 = 0.03;
const CABECALHO: &str = "NomeTelefoneCidadeUF";

/// O que o arquivo diz, sem o que muda de um gerador para o outro. A ordem do texto dentro do arquivo muda: tabela comprida o
/// bloodpdf grava por coluna, e o krilla, por linha. Dentro de cada coluna ela e' a mesma.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Lido {
    /// Os numeros, por quantidade de algarismos e na ordem: o do nome tem seis; o telefone, dois, cinco e quatro. Iguais nos
    /// dois arquivos, cada nome esta' na mesma linha e com o mesmo telefone.
    numeros: BTreeMap<usize, Vec<String>>,
    letras: BTreeMap<char, usize>,
    paginas: usize,
}

impl Lido {
    pub(super) fn de(pdf: &[u8]) -> Result<Self, Falha> {
        let torto = |e: lopdf::Error| Falha::Resposta(format!("o PDF nao se le: {e}"));
        let doc = lopdf::Document::load_mem(pdf).map_err(torto)?;
        let paginas: Vec<u32> = doc.get_pages().into_keys().collect();
        let mut texto = String::new();
        for (i, n) in paginas.iter().enumerate() {
            let pagina: String = doc
                .extract_text(&[*n])
                .map_err(torto)?
                .split_whitespace()
                .collect();
            let rodape = format!("Página{}de{}", i + 1, paginas.len());
            if !pagina.contains(&rodape) || !pagina.contains(CABECALHO) {
                return Err(Falha::Resposta(format!("pagina {n} sem rodape ou colunas")));
            }
            texto += &pagina.replacen(&rodape, "", 1).replace(CABECALHO, "");
        }
        // a hora em que saiu, entre o nome da empresa e o total
        let (antes, resto) = texto
            .split_once('·')
            .ok_or_else(|| Falha::Resposta("PDF sem a linha da empresa".to_owned()))?;
        let depois = resto
            .find("Total:")
            .and_then(|i| resto.get(i..))
            .ok_or_else(|| Falha::Resposta("PDF sem o total".to_owned()))?;
        Ok(Self::do_texto(&format!("{antes}{depois}"), paginas.len()))
    }

    fn do_texto(texto: &str, paginas: usize) -> Self {
        let mut numeros: BTreeMap<usize, Vec<String>> = BTreeMap::new();
        for n in texto
            .split(|c: char| !c.is_ascii_digit())
            .filter(|n| !n.is_empty())
        {
            numeros.entry(n.len()).or_default().push(n.to_owned());
        }
        let mut letras = BTreeMap::new();
        for c in texto.chars() {
            *letras.entry(c).or_insert(0) += 1;
        }
        Self {
            numeros,
            letras,
            paginas,
        }
    }

    /// `Err` diz onde esta' a primeira diferenca.
    fn mesmo(&self, outro: &Self) -> Result<(), Falha> {
        let (menos, mais) = (
            self.paginas.min(outro.paginas),
            self.paginas.max(outro.paginas),
        );
        if (mais - menos) as f64 > (menos as f64 * FOLGA_DE_PAGINAS).ceil() {
            return Err(Falha::Resposta(format!(
                "um PDF tem {menos} paginas, e o outro, {mais}"
            )));
        }
        for (tamanho, destes) in &self.numeros {
            // CALADO-OK: o numero que falta no outro aparece logo abaixo como diferenca
            let dele = outro.numeros.get(tamanho).cloned().unwrap_or_default();
            if let Some(i) =
                (0..destes.len().max(dele.len())).find(|i| destes.get(*i) != dele.get(*i))
            {
                return Err(Falha::Resposta(format!(
                    "os PDFs diferem no {}o numero de {tamanho} algarismos: {:?} e {:?}",
                    i + 1,
                    destes.get(i),
                    dele.get(i)
                )));
            }
        }
        if self
            != &(Self {
                paginas: self.paginas,
                ..outro.clone()
            })
        {
            return Err(Falha::Resposta(
                "os PDFs nao tem as mesmas letras".to_owned(),
            ));
        }
        Ok(())
    }
}

/// O arquivo muda a cada minuto, por causa da hora: durante a medida confere-se o comeco e o fim, e o texto so' no ultimo.
fn inteiro(r: Result<Resposta, Falha>) -> Result<Resposta, Falha> {
    let r = certo(r, 200)?;
    if r.corpo.starts_with(b"%PDF-") && r.corpo.trim_ascii_end().ends_with(b"%%EOF") {
        Ok(r)
    } else {
        Err(Falha::Resposta("o PDF veio cortado".to_owned()))
    }
}

impl Medidor<'_> {
    pub(super) fn relatorios(&mut self, contatos: u32) -> Result<(), Falha> {
        let teste = nome("relatório em PDF", contatos);
        let ficha = format!("/contatos/{}", contatos / 2);
        let mut esperado: Option<Lido> = None;
        for p in self.programas {
            let (servidor, _) = self.abrir(p, contatos, false)?;
            let lido = Lido::de(&inteiro(Cliente::novo(&servidor.base).ler(RELATORIO))?.corpo);
            let lido = match lido {
                Ok(l) => l,
                Err(e) => {
                    self.anular(&teste, &format!("{}: {e}", p.nome));
                    return Ok(());
                }
            };
            eprintln!("{teste}: {} fez {} paginas", p.nome, lido.paginas);
            if let Some(Err(e)) = esperado.as_ref().map(|e| e.mesmo(&lido)) {
                self.anular(&teste, &format!("{}: {e}", p.nome));
                return Ok(());
            }
            esperado.get_or_insert(lido);
        }
        let Some(esperado) = esperado else {
            return Ok(());
        };
        for rodada in 1..=self.medidas.rodadas {
            for p in self.ordem(rodada) {
                if let Err(e) = self.um_relatorio(p, rodada, &teste, &esperado, contatos) {
                    self.anular(&teste, &format!("{}: {e}", p.nome));
                }
                self.ficha_no_meio(p, rodada, &ficha, contatos)?;
            }
            eprintln!("{teste}: rodada {rodada} de {}", self.medidas.rodadas);
        }
        Ok(())
    }

    /// Uma pessoa, um relatorio atras do outro.
    fn um_relatorio(
        &mut self,
        p: &Programa,
        rodada: u32,
        teste: &str,
        esperado: &Lido,
        contatos: u32,
    ) -> Result<(), Falha> {
        let (servidor, _) = self.abrir(p, contatos, false)?;
        let vigia = Vigia::de(servidor.pid())?;
        let cliente = Cliente::novo(&servidor.base);
        inteiro(cliente.ler(RELATORIO))?;
        let antes = consumo(servidor.pid())?.processador_ms;
        let inicio = Instant::now();
        let mut tempos = Vec::new();
        let ultimo = loop {
            let r = inteiro(cliente.ler(RELATORIO))?;
            tempos.push(milissegundos(r.tempo));
            let acabou = inicio.elapsed() > self.medidas.limite
                || tempos.len() >= self.medidas.pedidos as usize;
            if acabou && tempos.len() >= MINIMO {
                break r.corpo;
            }
        };
        let gasto = consumo(servidor.pid())?
            .processador_ms
            .saturating_sub(antes);
        let pico = vigia.pico();
        Lido::de(&ultimo)?.mesmo(esperado)?;
        let n = tempos.len();
        if self.anotar_tempos(teste, p, rodada, &tempos) {
            for (medida, valor) in [
                ("processador por pedido (ms)", gasto as f64 / n as f64),
                ("memória no pico (MB)", mega(pico)),
                ("tamanho do arquivo (MB)", mega(ultimo.len() as u64)),
            ] {
                self.anotar(teste, medida, &p.nome, rodada, valor, n);
            }
        }
        Ok(())
    }

    /// Alguem abre fichas enquanto outra pessoa pede um relatorio atras do outro.
    fn ficha_no_meio(
        &mut self,
        p: &Programa,
        rodada: u32,
        ficha: &str,
        contatos: u32,
    ) -> Result<(), Falha> {
        let teste = format!("{}, com um relatório saindo", nome("uma ficha", contatos));
        let (servidor, _) = self.abrir(p, contatos, false)?;
        let cliente = Cliente::novo(&servidor.base);
        let quer = certo(cliente.ler(ficha), 200)?.corpo;
        let chega = AtomicBool::new(false);
        let (tempos, relatorios) = std::thread::scope(|s| {
            let outra = s.spawn(|| {
                let c = Cliente::novo(&servidor.base);
                let mut feitos = 0;
                while !chega.load(Ordering::Relaxed) {
                    inteiro(c.ler(RELATORIO))?;
                    feitos += 1;
                }
                Ok::<u32, Falha>(feitos)
            });
            std::thread::sleep(self.medidas.juntos_aquecer);
            let inicio = Instant::now();
            let mut tempos = Vec::new();
            let feito = loop {
                match cliente.ler(ficha).and_then(|r| igual(r, &quer)) {
                    Ok(r) => tempos.push(milissegundos(r.tempo)),
                    Err(e) => break Err(e),
                }
                if inicio.elapsed() > self.medidas.limite && tempos.len() >= MINIMO {
                    break Ok(tempos);
                }
                // gente nao abre fichas sem parar, e sem a pausa os pedidos curtos afogariam os lentos na conta
                std::thread::sleep(self.medidas.pausa / 4);
            };
            chega.store(true, Ordering::Relaxed);
            (feito, outra.join().unwrap_or_else(|_| Err(super::caiu())))
        });
        let tempos = match relatorios {
            Ok(0) => Err(Falha::Resposta("nenhum relatorio saiu no tempo".to_owned())),
            Ok(_) => tempos,
            Err(e) => Err(e),
        };
        self.anotar_ou_anular(&teste, p, rodada, tempos);
        Ok(())
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn lido(texto: &str, paginas: usize) -> Lido {
        Lido::do_texto(texto, paginas)
    }

    #[test]
    fn as_paginas_podem_diferir_pouco() {
        assert!(lido("a", 100).mesmo(&lido("a", 103)).is_ok());
        assert!(lido("a", 2).mesmo(&lido("a", 3)).is_ok());
        assert!(lido("a", 100).mesmo(&lido("a", 104)).is_err());
    }

    #[test]
    fn por_linha_ou_por_coluna_e_o_mesmo_e_trocar_ou_sumir_nao() {
        let linhas = lido("Zoé000001(11)90000-0001PAAna000002(21)90000-0002AL", 1);
        let bate = |t: &str| linhas.mesmo(&lido(t, 1)).is_ok();
        assert!(bate("Zoé000001Ana000002(11)90000-0001(21)90000-0002PAAL"));
        // telefone trocado, ordem trocada, letra a menos, contato a menos e contato a mais
        assert!(!bate("Zoé000001Ana000002(21)90000-0002(11)90000-0001PAAL"));
        assert!(!bate("Ana000002Zoé000001(11)90000-0001(21)90000-0002PAAL"));
        assert!(!bate("Zo000001Ana000002(11)90000-0001(21)90000-0002PAAL"));
        assert!(!bate("Zoé000001(11)90000-0001PA"));
        assert!(lido("Zoé000001(11)90000-0001PA", 1).mesmo(&linhas).is_err());
    }

    #[test]
    fn arquivo_cortado_ou_que_nao_e_pdf_nao_conta() {
        let r = |corpo: &[u8], status| {
            inteiro(Ok(Resposta {
                status,
                corpo: corpo.to_vec(),
                tempo: std::time::Duration::ZERO,
            }))
            .is_ok()
        };
        assert!(r(b"%PDF-1.7 x %%EOF\n", 200));
        assert!(!r(b"%PDF-1.7 x", 200));
        assert!(!r(b"{}", 200));
        assert!(!r(b"%PDF-1.7 x %%EOF", 500));
        assert!(Lido::de(b"%PDF-1.7 x %%EOF").is_err());
    }
}
