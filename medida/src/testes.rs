// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! O que se mede, rodada a rodada. Cada rodada abre o servidor de novo, sobre uma copia do mesmo banco.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Barrier;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::Falha;
use crate::conta::{MINIMO_P99, percentil};
use crate::massa::{self, Sorteio};
use crate::pedido::{Cliente, Resposta};
use crate::regras::Cronometro;
use crate::servidor::{Programa, Servidor, Vigia, consumo};

const MEGA: f64 = 1024.0 * 1024.0;

/// Quanto dura cada coisa.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Medidas {
    pub rodadas: u32,
    /// Pedidos de aquecimento, que nao contam.
    pub aquecer: u32,
    pub pedidos: u32,
    pub limite: Duration,
    pub juntos: Duration,
    pub juntos_aquecer: Duration,
    pub pausa: Duration,
    pub descanso: Duration,
    /// Contatos que entram pela API no teste de carga.
    pub lote: u32,
    /// Quantas vezes cada regra pura passa por todos os casos.
    pub voltas: u32,
}

impl Default for Medidas {
    fn default() -> Self {
        Self {
            rodadas: 10,
            aquecer: 30,
            pedidos: 300,
            limite: Duration::from_secs(5),
            juntos: Duration::from_secs(5),
            juntos_aquecer: Duration::from_secs(1),
            pausa: Duration::from_millis(200),
            descanso: Duration::from_secs(10),
            lote: 2_000,
            voltas: 200_000,
        }
    }
}

/// Um numero de uma rodada.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Linha {
    pub teste: String,
    pub medida: String,
    pub programa: String,
    pub rodada: u32,
    pub valor: f64,
    /// Quantos pedidos entraram na conta; 0 quando nao e' medida de pedido.
    pub pedidos: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Anulado {
    pub teste: String,
    pub motivo: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum Grupo {
    /// As regras puras, sem rede nem banco. Pede `--regras-blood` e `--casos`
    Regras,
    Http,
    Leitura,
    Entrada,
    Pessoas,
}

/// As leituras de uma pessoa. `meio` e' o contato do meio da lista.
fn leituras(meio: u32) -> Vec<(&'static str, String)> {
    vec![
        ("primeira página", "/contatos".to_owned()),
        ("última página", "/contatos?pagina=999999".to_owned()),
        ("busca por nome", "/contatos?q=araucaria".to_owned()),
        ("busca por telefone", "/contatos?q=90000".to_owned()),
        ("busca sem resultado", "/contatos?q=qqqqqq".to_owned()),
        ("uma ficha", format!("/contatos/{meio}")),
        ("vizinhos da ficha", format!("/contatos/{meio}/vizinhos")),
        ("resumo", "/resumo".to_owned()),
    ]
}

const SEM_BANCO: [(&str, &str); 2] = [("saúde", "/saude"), ("dicionário", "/dicionario")];

#[derive(Debug)]
pub struct Medidor<'a> {
    programas: &'a [Programa],
    medidas: Medidas,
    pasta: PathBuf,
    pub linhas: Vec<Linha>,
    pub anulados: Vec<Anulado>,
    /// A primeira resposta de cada programa a cada leitura: as outras tem de ser iguais.
    esperado: BTreeMap<(String, String), Vec<u8>>,
    vez: u32,
}

impl<'a> Medidor<'a> {
    pub fn novo(programas: &'a [Programa], medidas: Medidas, pasta: &Path) -> Self {
        Self {
            programas,
            medidas,
            pasta: pasta.to_owned(),
            linhas: Vec::new(),
            anulados: Vec::new(),
            esperado: BTreeMap::new(),
            vez: 0,
        }
    }

    /// Roda um grupo inteiro, com `contatos` no banco.
    pub fn rodar(&mut self, grupo: Grupo, contatos: u32) -> Result<(), Falha> {
        for p in self.programas {
            self.preparar(p, contatos)?;
        }
        let leituras = match grupo {
            Grupo::Http => SEM_BANCO
                .iter()
                .map(|(n, r)| (*n, (*r).to_owned()))
                .collect(),
            _ => leituras(contatos / 2),
        };
        let boas = self.mesma_resposta(&leituras, contatos)?;
        for rodada in 1..=self.medidas.rodadas {
            let mut ordem: Vec<&Programa> = self.programas.iter().collect();
            if rodada % 2 == 0 {
                ordem.reverse();
            }
            for p in ordem {
                match grupo {
                    Grupo::Regras => {
                        return Err(Falha::Resposta(
                            "as regras nao passam por servidor".to_owned(),
                        ));
                    }
                    Grupo::Http => self.http(p, rodada, contatos, &boas)?,
                    Grupo::Leitura => self.leitura(p, rodada, contatos, &boas)?,
                    Grupo::Entrada => self.entrada(p, rodada, contatos)?,
                    Grupo::Pessoas => self.pessoas(p, rodada, contatos)?,
                }
            }
            eprintln!(
                "{grupo:?}, {contatos} contatos: rodada {rodada} de {}",
                self.medidas.rodadas
            );
        }
        Ok(())
    }

    /// As regras puras, um programa por vez. Soma diferente anula a regra.
    pub fn regras(&mut self, programas: &[Cronometro], casos: &Path) -> Result<(), Falha> {
        let mut somas = BTreeMap::new();
        for rodada in 1..=self.medidas.rodadas {
            let mut ordem: Vec<&Cronometro> = programas.iter().collect();
            if rodada % 2 == 0 {
                ordem.reverse();
            }
            for p in ordem {
                for c in p.rodar(casos, self.medidas.voltas)? {
                    let teste = format!("regra {}", c.regra);
                    let soma = *somas.entry(c.regra).or_insert(c.soma);
                    if soma != c.soma {
                        self.anular(
                            &teste,
                            &format!("{} somou {}, e o outro, {soma}", p.nome, c.soma),
                        );
                        continue;
                    }
                    #[allow(clippy::cast_precision_loss)]
                    let cada = c.nanos as f64 / c.chamadas.max(1) as f64;
                    self.anotar(&teste, "cada chamada (ns)", &p.nome, rodada, cada, 0);
                }
            }
        }
        Ok(())
    }

    /// Um servidor aberto sobre um banco com `contatos`, para quem quer medir de outro jeito.
    pub fn aberto(&mut self, p: &Programa, contatos: u32) -> Result<Servidor, Falha> {
        self.preparar(p, contatos)?;
        Ok(self.abrir(p, contatos, false)?.0)
    }

    fn modelo(&self, p: &Programa, contatos: u32) -> PathBuf {
        self.pasta
            .join(format!("modelo-{}-{contatos}", p.nome))
            .join(&p.banco)
    }

    /// O programa cria o proprio banco, e os contatos entram nele fechado.
    fn preparar(&self, p: &Programa, contatos: u32) -> Result<(), Falha> {
        let arquivo = self.modelo(p, contatos);
        if arquivo.exists() {
            return Ok(());
        }
        let pasta = arquivo.with_file_name("");
        drop(Servidor::abrir(p, &pasta, false)?);
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()?
            .block_on(massa::encher(&arquivo, contatos))
    }

    fn abrir(
        &mut self,
        p: &Programa,
        contatos: u32,
        um_nucleo: bool,
    ) -> Result<(Servidor, PathBuf), Falha> {
        self.vez += 1;
        let dados = self.pasta.join(format!("vez-{}", self.vez));
        std::fs::create_dir_all(&dados)?;
        // lido e gravado: a copia do sistema pode so' clonar os blocos, e a 1a leitura sairia do disco, nao da memoria
        std::fs::write(
            dados.join(&p.banco),
            std::fs::read(self.modelo(p, contatos))?,
        )?;
        Ok((Servidor::abrir(p, &dados, um_nucleo)?, dados))
    }

    /// Nenhuma leitura se cronometra antes de os dois servidores responderem a mesma coisa. Devolve as que conferem.
    fn mesma_resposta<'r>(
        &mut self,
        leituras: &'r [(&'static str, String)],
        contatos: u32,
    ) -> Result<Vec<&'r (&'static str, String)>, Falha> {
        let mut respostas = Vec::new();
        for p in self.programas {
            let (servidor, _) = self.abrir(p, contatos, false)?;
            let cliente = Cliente::novo(&servidor.base);
            let mut destas = Vec::new();
            for (_, rota) in leituras {
                let r = cliente
                    .ler(rota)
                    .map_err(|e| Falha::Pedido(format!("{}, {contatos} contatos: {e}", p.nome)))?;
                destas.push((r.status, sem_assinatura(&r.corpo)?));
                self.esperado
                    .insert((p.nome.clone(), chave(rota, contatos)), r.corpo);
            }
            respostas.push(destas);
        }
        let mut boas = Vec::new();
        for (i, leitura) in leituras.iter().enumerate() {
            let destas: Vec<_> = respostas.iter().filter_map(|r| r.get(i)).collect();
            let iguais = destas.windows(2).all(|d| d.first() == d.last());
            if iguais && destas.iter().all(|(status, _)| *status == 200) {
                boas.push(leitura);
            } else {
                self.anular(
                    &nome(leitura.0, contatos),
                    "os servidores nao responderam a mesma coisa",
                );
            }
        }
        Ok(boas)
    }

    fn anular(&mut self, teste: &str, motivo: &str) {
        eprintln!("ANULADO {teste}: {motivo}");
        if !self.anulados.iter().any(|a| a.teste == teste) {
            self.anulados.push(Anulado {
                teste: teste.to_owned(),
                motivo: motivo.to_owned(),
            });
        }
    }

    fn anotar(
        &mut self,
        teste: &str,
        medida: &str,
        programa: &str,
        rodada: u32,
        valor: f64,
        pedidos: usize,
    ) {
        self.linhas.push(Linha {
            teste: teste.to_owned(),
            medida: medida.to_owned(),
            programa: programa.to_owned(),
            rodada,
            valor,
            pedidos,
        });
    }

    fn anotar_tempos(&mut self, teste: &str, p: &Programa, rodada: u32, tempos: &[f64]) {
        for (medida, parte) in [("p50 (ms)", 50), ("p95 (ms)", 95), ("p99 (ms)", 99)] {
            if parte == 99 && tempos.len() < MINIMO_P99 {
                continue;
            }
            if let Some(v) = percentil(tempos, parte) {
                self.anotar(teste, medida, &p.nome, rodada, v, tempos.len());
            }
        }
    }

    /// Pede ate' completar a conta ou o tempo. `um` recebe o numero do pedido.
    fn repetir(
        &self,
        mut um: impl FnMut(u32) -> Result<Duration, Falha>,
    ) -> Result<Vec<f64>, Falha> {
        for i in 0..self.medidas.aquecer {
            um(i)?;
        }
        let inicio = Instant::now();
        let mut tempos = Vec::new();
        for i in 0..self.medidas.pedidos {
            tempos.push(milissegundos(um(self.medidas.aquecer + i)?));
            if inicio.elapsed() > self.medidas.limite {
                break;
            }
        }
        Ok(tempos)
    }

    fn ler_todas(
        &mut self,
        p: &Programa,
        cliente: &Cliente,
        rodada: u32,
        contatos: u32,
        leituras: &[&(&'static str, String)],
    ) -> Result<(), Falha> {
        for (titulo, rota) in leituras {
            let teste = nome(titulo, contatos);
            let quer = self.esperado.get(&(p.nome.clone(), chave(rota, contatos)));
            let tempos = self.repetir(|_| {
                let r = cliente.ler(rota)?;
                if r.status == 200 && Some(&r.corpo) == quer {
                    Ok(r.tempo)
                } else {
                    Err(Falha::Resposta(format!(
                        "{}: {rota} mudou de resposta ({})",
                        p.nome, r.status
                    )))
                }
            });
            match tempos {
                Ok(t) => self.anotar_tempos(&teste, p, rodada, &t),
                Err(e) => self.anular(&teste, &e.to_string()),
            }
        }
        Ok(())
    }

    fn http(
        &mut self,
        p: &Programa,
        rodada: u32,
        contatos: u32,
        boas: &[&(&'static str, String)],
    ) -> Result<(), Falha> {
        let (servidor, _) = self.abrir(p, contatos, false)?;
        let cliente = Cliente::novo(&servidor.base);
        self.ler_todas(p, &cliente, rodada, contatos, boas)?;
        for (titulo, rota) in boas {
            let teste = format!("{}, 15 pessoas sem pausa", nome(titulo, contatos));
            self.juntos(
                &teste,
                p,
                &servidor,
                rodada,
                15,
                Duration::ZERO,
                &|c, _, _| c.ler(rota),
            )?;
        }
        Ok(())
    }

    fn leitura(
        &mut self,
        p: &Programa,
        rodada: u32,
        contatos: u32,
        boas: &[&(&'static str, String)],
    ) -> Result<(), Falha> {
        let (servidor, _) = self.abrir(p, contatos, false)?;
        let partida = nome("abrir o programa", contatos);
        self.anotar(
            &partida,
            "até a 1ª resposta (ms)",
            &p.nome,
            rodada,
            milissegundos(servidor.partida),
            0,
        );
        std::thread::sleep(Duration::from_secs(1));
        let parado = consumo(servidor.pid())?.memoria;
        self.anotar(
            &nome("parado", contatos),
            "memória (MB)",
            &p.nome,
            rodada,
            mega(parado),
            0,
        );
        let vigia = Vigia::de(servidor.pid())?;
        let cliente = Cliente::novo(&servidor.base);
        self.ler_todas(p, &cliente, rodada, contatos, boas)?;
        self.anotar(
            &nome("lendo", contatos),
            "memória no pico (MB)",
            &p.nome,
            rodada,
            mega(vigia.pico()),
            0,
        );
        Ok(())
    }

    fn entrada(&mut self, p: &Programa, rodada: u32, contatos: u32) -> Result<(), Falha> {
        let (servidor, dados) = self.abrir(p, contatos, false)?;
        let cliente = Cliente::novo(&servidor.base);

        let teste = nome("criar, uma pessoa", contatos);
        let criar = self.repetir(|i| {
            certo(cliente.pedir("POST", "/contatos", Some(&novo(0, i))), 201).map(|r| r.tempo)
        });
        match criar {
            Ok(t) => self.anotar_tempos(&teste, p, rodada, &t),
            Err(e) => self.anular(&teste, &e.to_string()),
        }

        let teste = nome("alterar, uma pessoa", contatos);
        let mut rev = 1;
        let alterar = self.repetir(|i| {
            let r = certo(
                cliente.pedir("PUT", "/contatos/1", Some(&mudado(i, rev))),
                200,
            )?;
            rev = serde_json::from_slice::<Value>(&r.corpo)?["rev"]
                .as_i64()
                .unwrap_or(-1);
            Ok(r.tempo)
        });
        match alterar {
            Ok(t) => self.anotar_tempos(&teste, p, rodada, &t),
            Err(e) => self.anular(&teste, &e.to_string()),
        }

        let teste = format!(
            "{}, 8 pessoas",
            nome(
                &format!("entrar com {} contatos", self.medidas.lote),
                contatos
            )
        );
        let (pessoas, cada) = (8, self.medidas.lote / 8);
        let inicio = Instant::now();
        let gravou: Result<Vec<()>, Falha> = std::thread::scope(|s| {
            let linhas: Vec<_> = (1..=pessoas)
                .map(|n| {
                    let base = servidor.base.as_str();
                    s.spawn(move || {
                        let c = Cliente::novo(base);
                        (0..cada).try_for_each(|i| {
                            certo(c.pedir("POST", "/contatos", Some(&novo(n, i))), 201).map(drop)
                        })
                    })
                })
                .collect();
            linhas
                .into_iter()
                .map(|l| l.join().unwrap_or_else(|_| Err(caiu())))
                .collect()
        });
        match gravou {
            Ok(_) => {
                self.anotar(
                    &teste,
                    "total (s)",
                    &p.nome,
                    rodada,
                    inicio.elapsed().as_secs_f64(),
                    self.medidas.lote as usize,
                );
                let tamanho: u64 = std::fs::read_dir(&dados)?
                    .filter_map(Result::ok)
                    .filter(|e| e.file_name().to_string_lossy().starts_with(&p.banco))
                    .filter_map(|e| e.metadata().ok())
                    .map(|m| m.len())
                    .sum();
                self.anotar(
                    &nome("depois da entrada", contatos),
                    "banco no disco (MB)",
                    &p.nome,
                    rodada,
                    mega(tamanho),
                    0,
                );
            }
            Err(e) => self.anular(&teste, &e.to_string()),
        }
        Ok(())
    }

    fn pessoas(&mut self, p: &Programa, rodada: u32, contatos: u32) -> Result<(), Falha> {
        for um_nucleo in [false, true] {
            let (servidor, _) = self.abrir(p, contatos, um_nucleo)?;
            let vigia = Vigia::de(servidor.pid())?;
            let nucleos = if um_nucleo { ", um núcleo" } else { "" };
            let mut serie = 0;
            for (pausa, como) in [
                (self.medidas.pausa, "uso real"),
                (Duration::ZERO, "no limite"),
            ] {
                for quantas in [1, 5, 15, 50] {
                    if um_nucleo && quantas != 15 {
                        continue;
                    }
                    serie += 1;
                    let gente = if quantas == 1 { "pessoa" } else { "pessoas" };
                    let teste = nome(&format!("{como}, {quantas} {gente}{nucleos}"), contatos);
                    self.juntos(&teste, p, &servidor, rodada, quantas, pausa, &|c, s, i| {
                        uso(c, s, contatos, serie, i)
                    })?;
                }
            }
            if !um_nucleo {
                self.anotar(
                    &nome("com gente usando", contatos),
                    "memória no pico (MB)",
                    &p.nome,
                    rodada,
                    mega(vigia.pico()),
                    0,
                );
                std::thread::sleep(self.medidas.descanso);
                let depois = consumo(servidor.pid())?.memoria;
                self.anotar(
                    &nome("depois do uso", contatos),
                    "memória (MB)",
                    &p.nome,
                    rodada,
                    mega(depois),
                    0,
                );
            }
        }
        Ok(())
    }

    /// `quantas` pessoas ao mesmo tempo, cada uma com a sua conexao e a sua sequencia de pedidos.
    #[allow(clippy::too_many_arguments)]
    fn juntos(
        &mut self,
        teste: &str,
        p: &Programa,
        servidor: &Servidor,
        rodada: u32,
        quantas: u32,
        pausa: Duration,
        pedir: &(dyn Fn(&Cliente, &mut Sorteio, u32) -> Result<Resposta, Falha> + Sync),
    ) -> Result<(), Falha> {
        let largada = Barrier::new(quantas as usize + 1);
        let (aquecer, durar) = (self.medidas.juntos_aquecer, self.medidas.juntos);
        let (tempos, gasto) = std::thread::scope(|s| {
            let linhas: Vec<_> = (0..quantas)
                .map(|n| {
                    let largada = &largada;
                    s.spawn(move || {
                        let cliente = Cliente::novo(&servidor.base);
                        let mut sorteio = Sorteio::novo(u64::from(n) + 1);
                        let mut tempos = Vec::new();
                        largada.wait();
                        let inicio = Instant::now();
                        // com pausa, cada um comeca num ponto dela: gente nao aperta o botao no mesmo instante
                        std::thread::sleep(pausa * n / quantas.max(1));
                        let mut i = 0;
                        while inicio.elapsed() < aquecer + durar {
                            let conta = inicio.elapsed() >= aquecer;
                            let r = pedir(&cliente, &mut sorteio, n * 1_000_000 + i)?;
                            if !(200..300).contains(&r.status) {
                                return Err(Falha::Resposta(format!("status {}", r.status)));
                            }
                            if conta {
                                tempos.push(milissegundos(r.tempo));
                            }
                            i += 1;
                            std::thread::sleep(pausa);
                        }
                        Ok(tempos)
                    })
                })
                .collect();
            largada.wait();
            std::thread::sleep(aquecer);
            let antes = consumo(servidor.pid());
            std::thread::sleep(durar);
            let depois = consumo(servidor.pid());
            let tempos: Result<Vec<Vec<f64>>, Falha> = linhas
                .into_iter()
                .map(|l| l.join().unwrap_or_else(|_| Err(caiu())))
                .collect();
            (
                tempos,
                antes.and_then(|a| {
                    depois.map(|d| d.processador_ms.saturating_sub(a.processador_ms))
                }),
            )
        });
        let tempos = match tempos {
            Ok(t) => t.concat(),
            Err(e) => {
                self.anular(teste, &format!("{}: {e}", p.nome));
                return Ok(());
            }
        };
        self.anotar_tempos(teste, p, rodada, &tempos);
        let n = tempos.len();
        if pausa.is_zero() {
            self.anotar(
                teste,
                "pedidos por segundo",
                &p.nome,
                rodada,
                n as f64 / durar.as_secs_f64(),
                n,
            );
        }
        if n > 0 {
            self.anotar(
                teste,
                "processador por pedido (ms)",
                &p.nome,
                rodada,
                gasto? as f64 / n as f64,
                n,
            );
        }
        Ok(())
    }
}

/// Uma pessoa usando o cadastro: 9 leituras para cada contato novo.
fn uso(c: &Cliente, s: &mut Sorteio, contatos: u32, serie: u32, i: u32) -> Result<Resposta, Falha> {
    let id = s.ate(contatos as usize) + 1;
    match s.ate(10) {
        0 => c.pedir("POST", "/contatos", Some(&novo(100 + serie, i))),
        1..=3 => c.ler(&format!("/contatos?pagina={}", s.ate(50) + 1)),
        4..=5 => c.ler("/contatos?q=araucaria"),
        6..=8 => c.ler(&format!("/contatos/{id}")),
        _ => c.ler(&format!("/contatos/{id}/vizinhos")),
    }
}

fn caiu() -> Falha {
    Falha::Pedido("uma das pessoas parou no meio".to_owned())
}

fn certo(r: Result<Resposta, Falha>, status: u16) -> Result<Resposta, Falha> {
    let r = r?;
    if r.status == status {
        Ok(r)
    } else {
        let corpo = String::from_utf8_lossy(&r.corpo).into_owned();
        Err(Falha::Resposta(format!(
            "esperava {status}, veio {}: {corpo}",
            r.status
        )))
    }
}

fn campos(nome: &str) -> Value {
    json!({"nome": nome, "telefone": "(11) 90000-0001", "cep": "13015-000", "logradouro": "Rua Inventada", "bairro": "Centro",
           "cidade": "São Paulo", "uf": "SP", "categoria_id": 1, "ativo": true})
}

fn novo(serie: u32, i: u32) -> String {
    let mut c = campos(&format!("Novo Contato {serie:03} {i:09}"));
    c["chave"] = json!(format!("medida-{serie:03}-{i:09}"));
    c.to_string()
}

fn mudado(i: u32, rev: i64) -> String {
    let mut c = campos(&format!("Contato Mudado {i:06}"));
    c["rev"] = json!(rev);
    c.to_string()
}

/// A resposta sem o que diz qual programa a deu.
fn sem_assinatura(corpo: &[u8]) -> Result<Value, Falha> {
    let mut v: Value = serde_json::from_slice(corpo)?;
    if let Some(o) = v.as_object_mut() {
        o.remove("implementacao");
    }
    Ok(v)
}

fn chave(rota: &str, contatos: u32) -> String {
    format!("{contatos} {rota}")
}

fn nome(teste: &str, contatos: u32) -> String {
    format!("{teste} [{contatos}]")
}

fn milissegundos(d: Duration) -> f64 {
    d.as_secs_f64() * 1000.0
}

fn mega(bytes: u64) -> f64 {
    bytes as f64 / MEGA
}
