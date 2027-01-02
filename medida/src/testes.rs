// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! O que se mede, rodada a rodada. Cada rodada abre o servidor de novo, sobre uma copia do mesmo banco.

mod arquivo;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Barrier;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::Falha;
use crate::conta::percentil;
use crate::massa::{self, Sorteio};
use crate::navegador;
use crate::pedido::{Cliente, Resposta};
use crate::regras::Cronometro;
use crate::servidor::{Programa, Servidor, Vigia, consumo};

const MEGA: f64 = 1024.0 * 1024.0;
/// Os contatos de uma pagina, sem dizer quantos.
const PAGINA: usize = 20;

/// Quanto dura cada coisa.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Medidas {
    /// Tudo mais curto: para ver se funciona, e nao para publicar.
    pub ensaio: bool,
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
            ensaio: false,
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
    /// As regras puras em WebAssembly. Pede `--navegador`, `--modulos` e `--casos`
    Navegador,
    Http,
    Leitura,
    Entrada,
    Pessoas,
    /// O relatorio em PDF
    Relatorio,
}

/// As leituras de uma pessoa. `meio` e' o contato do meio da lista.
fn leituras(meio: u32) -> Vec<(&'static str, String)> {
    vec![
        ("primeira página", "/contatos".to_owned()),
        ("última página", "/contatos?pagina=999999".to_owned()),
        ("busca por nome", BUSCA.to_owned()),
        ("busca por telefone", "/contatos?q=90000".to_owned()),
        ("busca sem resultado", "/contatos?q=qqqqqq".to_owned()),
        ("uma ficha", format!("/contatos/{meio}")),
        ("vizinhos da ficha", format!("/contatos/{meio}/vizinhos")),
        ("resumo", "/resumo".to_owned()),
    ]
}

/// A busca que as gravacoes da medida nao mudam.
const BUSCA: &str = "/contatos?q=araucaria";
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
        if grupo == Grupo::Relatorio {
            return self.relatorios(contatos);
        }
        let leituras = match grupo {
            Grupo::Http => SEM_BANCO
                .iter()
                .map(|(n, r)| (*n, (*r).to_owned()))
                .collect(),
            _ => leituras(contatos / 2),
        };
        let boas = self.mesma_resposta(&leituras, contatos)?;
        if matches!(grupo, Grupo::Entrada | Grupo::Pessoas) && boas.len() < leituras.len() {
            self.anular(
                &nome(&format!("{grupo:?}, o grupo inteiro"), contatos),
                "usa uma leitura em que os servidores nao responderam a mesma coisa",
            );
            return Ok(());
        }
        for rodada in 1..=self.medidas.rodadas {
            for p in self.ordem(rodada) {
                match grupo {
                    Grupo::Regras | Grupo::Navegador | Grupo::Relatorio => {
                        return Err(Falha::Resposta(format!("{grupo:?} se mede a' parte")));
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

    /// Quem vai primeiro se alterna a cada rodada.
    pub(crate) fn ordem(&self, rodada: u32) -> Vec<&'a Programa> {
        let mut ordem: Vec<&Programa> = self.programas.iter().collect();
        if rodada.is_multiple_of(2) {
            ordem.reverse();
        }
        ordem
    }

    /// As regras puras, um programa por vez. Soma diferente anula a regra. Com `referencia`, a soma certa e' a dela, e ela nao
    /// entra na medida.
    pub fn regras(
        &mut self,
        titulo: &str,
        programas: &[Cronometro],
        referencia: Option<&Cronometro>,
        casos: &Path,
    ) -> Result<(), Falha> {
        let mut somas = BTreeMap::new();
        if let Some(r) = referencia {
            for c in r.rodar(casos, self.medidas.voltas)? {
                somas.insert(c.regra, (c.chamadas, c.soma));
            }
        }
        for p in programas {
            let curtas = p.rodar(casos, (self.medidas.voltas / 10).max(1))?;
            let longas = p.rodar(casos, self.medidas.voltas)?;
            for (curta, longa) in curtas.iter().zip(&longas) {
                if !longa.fez_todas(curta) {
                    self.anular(
                        &format!("{titulo} {}", longa.regra),
                        &format!("em {}, a conta nao foi feita em todas as voltas", p.nome),
                    );
                }
            }
        }
        for rodada in 1..=self.medidas.rodadas {
            let mut ordem: Vec<&Cronometro> = programas.iter().collect();
            if rodada % 2 == 0 {
                ordem.reverse();
            }
            for p in ordem {
                for c in p.rodar(casos, self.medidas.voltas)? {
                    let teste = format!("{titulo} {}", c.regra);
                    let desta = (c.chamadas, c.soma);
                    let primeira = *somas.entry(c.regra.clone()).or_insert(desta);
                    if primeira != desta {
                        self.anular(
                            &teste,
                            &format!(
                                "{} fez {desta:?} (chamadas, soma), e o outro, {primeira:?}",
                                p.nome
                            ),
                        );
                        continue;
                    }
                    let cada = c.cada();
                    self.anotar(&teste, "cada chamada (ns)", &p.nome, rodada, cada, 0);
                }
            }
            eprintln!("{titulo}: rodada {rodada} de {}", self.medidas.rodadas);
        }
        Ok(())
    }

    /// O tamanho de um arquivo nao muda de uma rodada para a outra: o mesmo numero vale para todas.
    pub fn tamanho(&mut self, teste: &str, programa: &str, modulo: &Path) -> Result<(), Falha> {
        let (inteiro, comprimido) = navegador::tamanhos(modulo)?;
        for rodada in 1..=self.medidas.rodadas {
            for (medida, bytes) in [("arquivo (KB)", inteiro), ("com gzip (KB)", comprimido)] {
                #[allow(clippy::cast_precision_loss)]
                let kb = bytes as f64 / 1024.0;
                self.anotar(teste, medida, programa, rodada, kb, 0);
            }
        }
        Ok(())
    }

    /// Um servidor aberto sobre um banco com `contatos`, para quem quer medir de outro jeito.
    pub fn aberto(&mut self, p: &Programa, contatos: u32) -> Result<Servidor, Falha> {
        self.preparar(p, contatos)?;
        Ok(self.abrir(p, contatos, false)?.0)
    }

    #[cfg(any(windows, target_os = "linux"))]
    pub(crate) fn medidas(&self) -> Medidas {
        self.medidas
    }

    #[cfg(any(windows, target_os = "linux"))]
    pub(crate) fn pasta(&self) -> &Path {
        &self.pasta
    }

    /// Uma pasta de dados so' com o banco, para um programa que nao se abre como servidor.
    #[cfg(any(windows, target_os = "linux"))]
    pub(crate) fn copia_do_banco(
        &self,
        servidor: &Programa,
        contatos: u32,
        pasta: &str,
    ) -> Result<PathBuf, Falha> {
        self.preparar(servidor, contatos)?;
        let pasta = self.pasta.join(pasta);
        std::fs::create_dir_all(&pasta)?;
        std::fs::write(
            pasta.join(&servidor.banco),
            std::fs::read(self.modelo(servidor, contatos))?,
        )?;
        Ok(pasta)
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

    pub(crate) fn anular(&mut self, teste: &str, motivo: &str) {
        eprintln!("ANULADO {teste}: {motivo}");
        if !self.anulados.iter().any(|a| a.teste == teste) {
            self.anulados.push(Anulado {
                teste: teste.to_owned(),
                motivo: motivo.to_owned(),
            });
        }
    }

    pub(crate) fn anotar(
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

    /// Devolve se valeu: com menos de dois pedidos no tempo dado, nao ha' mediana nem carga.
    fn anotar_tempos(&mut self, teste: &str, p: &Programa, rodada: u32, tempos: &[f64]) -> bool {
        if tempos.len() < 2 {
            self.anular(
                teste,
                &format!("{}: so' {} pedido coube no tempo", p.nome, tempos.len()),
            );
            return false;
        }
        for (medida, parte) in [("p50 (ms)", 50), ("p95 (ms)", 95), ("p99 (ms)", 99)] {
            // com menos que isto, nenhum pedido ficaria acima do percentil
            if tempos.len() < 100 / (100 - parte as usize) {
                continue;
            }
            if let Some(v) = percentil(tempos, parte) {
                self.anotar(teste, medida, &p.nome, rodada, v, tempos.len());
            }
        }
        true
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
    ) -> Result<bool, Falha> {
        let mut todas = true;
        for (titulo, rota) in leituras {
            let teste = nome(titulo, contatos);
            let quer = self.quer(p, rota, contatos)?;
            let tempos = self.repetir(|_| igual(cliente.ler(rota)?, &quer).map(|r| r.tempo));
            todas &= self.anotar_ou_anular(&teste, p, rodada, tempos);
        }
        Ok(todas)
    }

    /// A resposta que este programa deu antes de se cronometrar.
    fn quer(&self, p: &Programa, rota: &str, contatos: u32) -> Result<Vec<u8>, Falha> {
        self.esperado
            .get(&(p.nome.clone(), chave(rota, contatos)))
            .cloned()
            .ok_or_else(|| Falha::Resposta(format!("{rota} nao foi conferida antes")))
    }

    /// Memoria so' conta se o programa fez todo o trabalho: quem parou no meio gastaria menos.
    fn anotar_memoria(
        &mut self,
        (teste, medida): (&str, &str),
        p: &Programa,
        rodada: u32,
        bytes: u64,
        inteiro: bool,
    ) {
        if inteiro && bytes > 0 {
            self.anotar(teste, medida, &p.nome, rodada, mega(bytes), 0);
        } else {
            self.anular(teste, &format!("{} nao completou a carga", p.nome));
        }
    }

    /// Le' de volta: o que o servidor disse que gravou tem de estar na lista. Por uma conexao nova: a que ficou parada durante a
    /// carga o servidor pode ter fechado.
    fn gravou_tudo(
        &mut self,
        p: &Programa,
        base: &str,
        contatos: u32,
        novos: u64,
        testes: &[String],
        inteiro: bool,
    ) -> Result<bool, Falha> {
        if !inteiro {
            // com uma etapa que falhou, nao se sabe o que entrou, e as outras ficam sem prova
            for t in testes {
                self.anular(
                    t,
                    &format!(
                        "{}: outra etapa falhou, e nao da' para conferir o que foi gravado",
                        p.nome
                    ),
                );
            }
            return Ok(false);
        }
        let antes = total(&self.quer(p, "/contatos", contatos)?)?;
        let agora = certo(Cliente::novo(base).ler("/contatos"), 200).and_then(|r| total(&r.corpo));
        let bate = agora.as_ref().is_ok_and(|a| *a == antes + novos);
        if !bate {
            let motivo = format!(
                "{}: havia {antes} contatos, gravou {novos} e agora a lista diz {agora:?}",
                p.nome
            );
            for t in testes {
                self.anular(t, &motivo);
            }
        }
        Ok(bate)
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
            let quer = self.quer(p, rota, contatos)?;
            self.juntos(
                &teste,
                p,
                (&servidor.base, servidor.pid()),
                rodada,
                15,
                Duration::ZERO,
                &|c, _, _| igual(c.ler(rota)?, &quer),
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
        // leitura anulada antes de cronometrar nao foi pedida: a carga ficou menor que a dos outros testes
        let completas = boas.len() == leituras(contatos / 2).len();
        let todas = self.ler_todas(p, &cliente, rodada, contatos, boas)? && completas;
        self.anotar_memoria(
            (&nome("lendo", contatos), "memória no pico (MB)"),
            p,
            rodada,
            vigia.pico(),
            todas,
        );
        Ok(())
    }

    fn entrada(&mut self, p: &Programa, rodada: u32, contatos: u32) -> Result<(), Falha> {
        let (servidor, dados) = self.abrir(p, contatos, false)?;
        let cliente = Cliente::novo(&servidor.base);

        let mut inteiro = true;
        let mut novos = 0;
        let mut testes = vec![nome("criar, uma pessoa", contatos)];
        let criar = self.repetir(|i| {
            let r = certo(cliente.pedir("POST", "/contatos", Some(&novo(0, i))), 201)?;
            novos += 1;
            Ok(r.tempo)
        });
        inteiro &= self.anotar_ou_anular(&testes[0], p, rodada, criar);

        testes.push(nome("alterar, uma pessoa", contatos));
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
        let alterar = alterar.and_then(|t| {
            let lido: Value =
                serde_json::from_slice(&certo(cliente.ler("/contatos/1"), 200)?.corpo)?;
            if lido["rev"] == rev
                && lido["nome"]
                    .as_str()
                    .is_some_and(|n| n.starts_with("Contato Mudado"))
            {
                Ok(t)
            } else {
                Err(Falha::Resposta(format!(
                    "a alteracao {rev} nao ficou: {lido}"
                )))
            }
        });
        inteiro &= self.anotar_ou_anular(&testes[1], p, rodada, alterar);

        let teste = format!(
            "{}, 8 pessoas",
            nome(
                &format!("entrar com {} contatos", self.medidas.lote),
                contatos
            )
        );
        testes.push(teste.clone());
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
        let durou = inicio.elapsed().as_secs_f64();
        match gravou {
            Ok(_) => {
                novos += u64::from(pessoas * cada);
                self.anotar(
                    &teste,
                    "total (s)",
                    &p.nome,
                    rodada,
                    durou,
                    (pessoas * cada) as usize,
                );
            }
            Err(e) => {
                inteiro = false;
                self.anular(&teste, &format!("{}: {e}", p.nome));
            }
        }
        inteiro = self.gravou_tudo(p, &servidor.base, contatos, novos, &testes, inteiro)?;
        self.anotar_memoria(
            (&nome("depois da entrada", contatos), "banco no disco (MB)"),
            p,
            rodada,
            no_disco(&dados, &p.banco)?,
            inteiro,
        );
        Ok(())
    }

    /// Devolve se valeu.
    fn anotar_ou_anular(
        &mut self,
        teste: &str,
        p: &Programa,
        rodada: u32,
        tempos: Result<Vec<f64>, Falha>,
    ) -> bool {
        match tempos {
            Ok(t) => self.anotar_tempos(teste, p, rodada, &t),
            Err(e) => {
                self.anular(teste, &format!("{}: {e}", p.nome));
                false
            }
        }
    }

    fn pessoas(&mut self, p: &Programa, rodada: u32, contatos: u32) -> Result<(), Falha> {
        for um_nucleo in [false, true] {
            let (servidor, _) = self.abrir(p, contatos, um_nucleo)?;
            let vigia = Vigia::de(servidor.pid())?;
            let nucleos = if um_nucleo { ", um núcleo" } else { "" };
            let (mut serie, mut inteiro, mut testes) = (0, true, Vec::new());
            let novos = AtomicU64::new(0);
            let busca = self.quer(p, BUSCA, contatos)?;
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
                    let u = Uso {
                        contatos,
                        serie,
                        busca: &busca,
                        novos: &novos,
                    };
                    inteiro &= self.juntos(
                        &teste,
                        p,
                        (&servidor.base, servidor.pid()),
                        rodada,
                        quantas,
                        pausa,
                        &|c, s, i| u.pedir(c, s, i),
                    )?;
                    testes.push(teste);
                }
            }
            let pico = vigia.pico();
            let mut depois = 0;
            if !um_nucleo {
                std::thread::sleep(self.medidas.descanso);
                // servidor que caiu fica com 0, e a memoria dele sai anulada
                depois = consumo(servidor.pid()).map_or(0, |c| c.memoria);
            }
            let novos = novos.load(Ordering::Relaxed);
            inteiro = self.gravou_tudo(p, &servidor.base, contatos, novos, &testes, inteiro)?;
            if !um_nucleo {
                let teste = nome("com gente usando", contatos);
                self.anotar_memoria((&teste, "memória no pico (MB)"), p, rodada, pico, inteiro);
                let teste = nome("depois do uso", contatos);
                self.anotar_memoria((&teste, "memória (MB)"), p, rodada, depois, inteiro);
            }
        }
        Ok(())
    }

    /// `quantas` pessoas ao mesmo tempo, cada uma com a sua conexao e a sua sequencia de pedidos. `pedir` confere a resposta.
    /// Devolve se valeu.
    #[allow(clippy::too_many_arguments)]
    fn juntos(
        &mut self,
        teste: &str,
        p: &Programa,
        (base, pid): (&str, u32),
        rodada: u32,
        quantas: u32,
        pausa: Duration,
        pedir: &(dyn Fn(&Cliente, &mut Sorteio, u32) -> Result<Resposta, Falha> + Sync),
    ) -> Result<bool, Falha> {
        let largada = Barrier::new(quantas as usize + 1);
        let (aquecer, durar) = (self.medidas.juntos_aquecer, self.medidas.juntos);
        let (tempos, gasto) = std::thread::scope(|s| {
            let linhas: Vec<_> = (0..quantas)
                .map(|n| {
                    let largada = &largada;
                    s.spawn(move || {
                        let cliente = Cliente::novo(base);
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
            let antes = consumo(pid);
            std::thread::sleep(durar);
            let depois = consumo(pid);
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
                return Ok(false);
            }
        };
        if !self.anotar_tempos(teste, p, rodada, &tempos) {
            return Ok(false);
        }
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
        Ok(true)
    }
}

/// Uma pessoa usando o cadastro: 9 leituras para cada contato novo. Cada resposta se confere no que nao muda enquanto os
/// outros gravam; o tempo ja' foi tomado.
struct Uso<'a> {
    contatos: u32,
    serie: u32,
    busca: &'a [u8],
    novos: &'a AtomicU64,
}

impl Uso<'_> {
    fn pedir(&self, c: &Cliente, s: &mut Sorteio, i: u32) -> Result<Resposta, Falha> {
        let id = s.ate(self.contatos as usize) + 1;
        match s.ate(10) {
            0 => {
                let corpo = novo(100 + self.serie, i);
                let r = certo(c.pedir("POST", "/contatos", Some(&corpo)), 201)?;
                self.novos.fetch_add(1, Ordering::Relaxed);
                Ok(r)
            }
            1..=3 => {
                let cheias = (self.contatos as usize / PAGINA).min(50);
                tem(
                    c.ler(&format!("/contatos?pagina={}", s.ate(cheias) + 1)),
                    |v| v["itens"].as_array().is_some_and(|l| l.len() == PAGINA),
                )
            }
            4..=5 => igual(c.ler(BUSCA)?, self.busca),
            6..=8 => tem(c.ler(&format!("/contatos/{id}")), |v| v["id"] == id),
            _ => tem(c.ler(&format!("/contatos/{id}/vizinhos")), |v| {
                v["posicao"].is_i64() && v["total"].as_i64() >= Some(i64::from(self.contatos))
            }),
        }
    }
}

/// 200, e o corpo passa no que `confere` olha.
fn tem(r: Result<Resposta, Falha>, confere: impl Fn(&Value) -> bool) -> Result<Resposta, Falha> {
    let r = certo(r, 200)?;
    if confere(&serde_json::from_slice(&r.corpo)?) {
        Ok(r)
    } else {
        Err(errada(&r))
    }
}

/// 200, e byte a byte o que o mesmo programa respondeu antes.
fn igual(r: Resposta, quer: &[u8]) -> Result<Resposta, Falha> {
    if r.status == 200 && r.corpo == quer {
        Ok(r)
    } else {
        Err(errada(&r))
    }
}

fn errada(r: &Resposta) -> Falha {
    let corpo: String = String::from_utf8_lossy(&r.corpo).chars().take(80).collect();
    Falha::Resposta(format!("resposta errada, status {}: {corpo}", r.status))
}

/// Quantos registros a lista diz que ha'.
fn total(corpo: &[u8]) -> Result<u64, Falha> {
    serde_json::from_slice::<Value>(corpo)?["total"]
        .as_u64()
        .ok_or_else(|| Falha::Resposta("lista sem total".to_owned()))
}

/// O banco e o que o acompanha (`-wal`, `-shm`). Pelo caminho: a listagem da pasta guarda o tamanho velho do arquivo aberto.
fn no_disco(dados: &Path, banco: &str) -> Result<u64, Falha> {
    let mut soma = 0;
    for e in std::fs::read_dir(dados)? {
        let e = e?;
        if e.file_name().to_string_lossy().starts_with(banco) {
            soma += std::fs::metadata(e.path())?.len();
        }
    }
    Ok(soma)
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

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod provas {
    use std::io::{BufRead, BufReader, Write};
    use std::net::TcpListener;
    use std::sync::Arc;
    use std::sync::atomic::AtomicUsize;

    use super::*;

    /// Um servidor de mentira: `responde` recebe a rota e quantos pedidos estao sendo atendidos agora.
    fn de_mentira(
        responde: impl Fn(&str, usize) -> (u16, String) + Send + Sync + 'static,
    ) -> String {
        let ouvinte = TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}", ouvinte.local_addr().unwrap());
        let (responde, agora) = (Arc::new(responde), Arc::new(AtomicUsize::new(0)));
        std::thread::spawn(move || {
            for conexao in ouvinte.incoming() {
                let (responde, agora) = (Arc::clone(&responde), Arc::clone(&agora));
                let mut saida = conexao.unwrap();
                std::thread::spawn(move || {
                    let mut entrada = BufReader::new(saida.try_clone().unwrap());
                    loop {
                        let mut pedido = String::new();
                        while !pedido.ends_with("\r\n\r\n") {
                            if entrada.read_line(&mut pedido).unwrap_or(0) == 0 {
                                return;
                            }
                        }
                        let juntos = agora.fetch_add(1, Ordering::SeqCst) + 1;
                        std::thread::sleep(Duration::from_millis(2));
                        let rota = pedido.split(' ').nth(1).unwrap().to_owned();
                        let (status, corpo) = responde(&rota, juntos);
                        agora.fetch_sub(1, Ordering::SeqCst);
                        let n = corpo.len();
                        let r =
                            format!("HTTP/1.1 {status} X\r\ncontent-length: {n}\r\n\r\n{corpo}");
                        if saida.write_all(r.as_bytes()).is_err() {
                            return;
                        }
                    }
                });
            }
        });
        base
    }

    fn programa() -> Programa {
        Programa {
            nome: "Falso".to_owned(),
            exe: PathBuf::new(),
            argumentos: vec![],
            banco: "falso.db".to_owned(),
        }
    }

    fn curtas() -> Medidas {
        Medidas {
            aquecer: 1,
            pedidos: 5,
            juntos: Duration::from_millis(200),
            juntos_aquecer: Duration::from_millis(50),
            ..Medidas::default()
        }
    }

    #[test]
    fn quem_erra_so_com_gente_junta_sai_anulado() {
        for (mente, vale) in [(false, true), (true, false)] {
            let base = de_mentira(move |_, juntos| {
                (
                    200,
                    if mente && juntos > 1 { "[]" } else { "[1]" }.to_owned(),
                )
            });
            let mut m = Medidor::novo(&[], curtas(), Path::new("."));
            let valeu = m
                .juntos(
                    "lista",
                    &programa(),
                    (&base, std::process::id()),
                    1,
                    15,
                    Duration::ZERO,
                    &|c, _, _| igual(c.ler("/x")?, b"[1]"),
                )
                .unwrap();
            assert_eq!(
                (valeu, m.anulados.is_empty(), m.linhas.is_empty()),
                (vale, vale, !vale)
            );
        }
    }

    #[test]
    fn leitura_que_falha_leva_a_memoria_junto() {
        let base = de_mentira(|_, _| (500, "{}".to_owned()));
        let p = programa();
        let mut m = Medidor::novo(&[], curtas(), Path::new("."));
        m.esperado
            .insert((p.nome.clone(), chave("/x", 9)), b"{}".to_vec());
        let todas = m
            .ler_todas(&p, &Cliente::novo(&base), 1, 9, &[&("x", "/x".to_owned())])
            .unwrap();
        m.anotar_memoria(("lendo", "memória no pico (MB)"), &p, 1, 1 << 20, todas);
        let nomes: Vec<_> = m.anulados.iter().map(|a| a.teste.as_str()).collect();
        assert_eq!(nomes, ["x [9]", "lendo"]);
        assert!(m.linhas.is_empty());
    }

    #[test]
    fn gravacao_que_nao_ficou_anula_os_testes_dela() {
        let base = de_mentira(|_, _| (200, r#"{"itens":[],"total":10}"#.to_owned()));
        let p = programa();
        let mut m = Medidor::novo(&[], curtas(), Path::new("."));
        m.esperado.insert(
            (p.nome.clone(), chave("/contatos", 7)),
            br#"{"total":7}"#.to_vec(),
        );
        assert!(
            m.gravou_tudo(&p, &base, 7, 3, &["criar".to_owned()], true)
                .unwrap()
        );
        assert!(m.anulados.is_empty());
        assert!(
            !m.gravou_tudo(&p, &base, 7, 4, &["criar".to_owned()], true)
                .unwrap()
        );
        // a conta bate, mas outra etapa falhou: sai anulado do mesmo jeito
        assert!(
            !m.gravou_tudo(&p, &base, 7, 3, &["outro".to_owned()], false)
                .unwrap()
        );
        let nomes: Vec<_> = m.anulados.iter().map(|a| a.teste.as_str()).collect();
        assert_eq!(nomes, ["criar", "outro"]);
    }

    #[test]
    fn o_tamanho_e_o_de_agora_com_o_arquivo_aberto() {
        let pasta = tempfile::tempdir().unwrap();
        let mut aberto = std::fs::File::create(pasta.path().join("x.db-wal")).unwrap();
        std::fs::write(pasta.path().join("x.db"), [0; 10]).unwrap();
        std::fs::write(pasta.path().join("outro"), [0; 99]).unwrap();
        aberto.write_all(&[0; 5_000]).unwrap();
        assert_eq!(no_disco(pasta.path(), "x.db").unwrap(), 5_010);
        assert!(no_disco(&pasta.path().join("nao-ha"), "x.db").is_err());
    }

    #[test]
    fn percentil_sem_pedido_bastante_nao_sai() {
        let mut m = Medidor::novo(&[], curtas(), Path::new("."));
        m.anotar_tempos("x", &programa(), 1, &[1.0; 19]);
        m.anotar_tempos("y", &programa(), 1, &[1.0; 99]);
        m.anotar_tempos("z", &programa(), 1, &[1.0; 100]);
        let n = |t: &str| m.linhas.iter().filter(|l| l.teste == t).count();
        assert_eq!((n("x"), n("y"), n("z")), (1, 2, 3));
        assert!(m.anulados.is_empty());
        assert!(!m.anotar_tempos("w", &programa(), 1, &[1.0]));
        assert_eq!(m.anulados[0].teste, "w");
    }
}
