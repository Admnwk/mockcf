// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

import 'dart:async';
import 'dart:convert';

import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:mockcf/ponte/api.dart';
import 'package:mockcf/registro.dart';
import 'package:mockcf/tema.dart';

import 'prova.dart';

/// Cenário do contrato e o teste que o prova nesta tela, ou por que ele não se aplica. O aplicativo não fala HTTP: o executor
/// do contrato não o alcança.
const cobertura = {
  '01_paginas.json': 'a lista anda página por página',
  '02_busca.json': 'a busca não liga para acento nem pontuação',
  '03_vizinhos.json': 'a ficha anda dentro do filtro e volta para a linha',
  '04_contato.json': 'criar, alterar e excluir um contato',
  '05_validacao.json': 'dado inválido é recusado no campo',
  '06_categoria.json': 'categoria não repete nem some em uso',
  '07_pedido_repetido.json': 'o mesmo pedido repetido grava um só',
  '08_parametros.json': 'os parâmetros gravam juntos e mudam a tela',
  '09_cep.json': 'o CEP preenche o endereço',
  '10_quem_chama.json':
      'não se aplica: sem HTTP, nenhum outro programa alcança o aplicativo',
  '11_descricao.json': 'a tela tem todo campo do dicionário',
  '12_relatorio.json':
      'não se aplica: o relatório é dos servidores, o aplicativo ainda não tem',
};

String contatoNovo(String nome, {int? rev}) => jsonEncode({
  'nome': nome,
  'telefone': '',
  'cep': '',
  'logradouro': '',
  'bairro': '',
  'cidade': '',
  'uf': '',
  'categoria_id': null,
  'ativo': true,
  'rev': ?rev,
});

/// As mesmas jornadas no computador (`flutter test`) e no aparelho (`integration_test`), sempre com o núcleo de verdade.
void jornadas() {
  testWidgets('a lista anda página por página', (t) async {
    final p = await Prova.nova(t);
    final todos = [for (final r in await p.procurar('')) r.nome];
    expect(todos.length, 45);
    expect(p.nomes(), todos.sublist(0, 20));
    expect(p.nomes().take(2), ['Abel Jatobá', 'Ágata Quartzo']);
    expect(p.rotulo('faixa'), '1–20 de 45');
    expect(p.ligado('pag-anterior'), isFalse);
    await p.tocar('pag-proxima');
    await p.ateFaixa('21–40 de 45');
    expect(p.nomes(), todos.sublist(20, 40));
    await p.tocar('pag-ultima');
    await p.ateFaixa('41–45 de 45');
    expect(p.nomes(), todos.sublist(40));
    // depois do fim não há para onde ir
    expect(p.ligado('pag-proxima'), isFalse);
    await p.tocar('pag-primeira');
    await p.ateFaixa('1–20 de 45');
  });

  testWidgets('a busca não liga para acento nem pontuação', (t) async {
    final p = await Prova.nova(t);
    final ursula = (await p.procurar('ursula')).single.nome;
    await p.buscar('URSULA');
    await p.ateNomes([ursula]);
    final comTelefone = (await p.procurar('(11) 90000-0002')).single.nome;
    await p.buscar('(11) 90000-0002');
    await p.ateNomes([comTelefone]);
    await p.buscar('%');
    await p.ateTexto('Nada neste filtro.');
    expect(p.rotulo('faixa'), '0–0 de 0');
    await p.tocar('limpar');
    await p.ateFaixa('1–20 de 45');
    expect(p.valor('busca'), '');
    // só espaços não filtram: a busca que havia sai, e voltam todos
    await p.buscar('ursula');
    await p.ateNomes([ursula]);
    await p.buscar('  ');
    await p.ateFaixa('1–20 de 45');
  });

  testWidgets('a ficha anda dentro do filtro e volta para a linha', (t) async {
    final p = await Prova.nova(t);
    final todos = [for (final r in await p.procurar('')) r.nome];
    await p.abrirLinha(0);
    expect(p.rotulo('posicao'), '1 / 45');
    expect(p.ligado('viz-anterior'), isFalse);
    await p.tocar('viz-proximo');
    await p.ate('o segundo', () => p.rotulo('posicao') == '2 / 45');
    expect(p.valor('nome'), todos[1]);
    // o último é o último de todos, não o da página
    await p.tocar('viz-ultimo');
    await p.ate('o último', () => p.rotulo('posicao') == '45 / 45');
    expect(p.valor('nome'), todos.last);
    expect(p.ligado('viz-proximo'), isFalse);
    // o gesto de voltar cai na página e na linha dele
    await p.voltar();
    await p.ateFaixa('41–45 de 45');
    expect(_acesa(p, 4), isTrue);
    expect(_acesa(p, 0), isFalse);
    // com filtro, só os que casam
    await p.buscar('ipe');
    await p.ateNomes(['Bento Ipê']);
    await p.abrirLinha(0);
    expect(p.rotulo('posicao'), '1 / 1');
    // mudou de nome e saiu do filtro
    await p.digitar('nome', 'Bento Outro');
    await p.salvar();
    await p.ate(
      'sair do filtro',
      () => p.rotulo('posicao') == 'fora do filtro',
    );
    await p.voltar();
    await p.ateTexto('Nada neste filtro.');
  });

  testWidgets('os filtros da lista se somam', (t) async {
    final p = await Prova.nova(t);
    final colaborador = (await p.procurar(
      'colaborador',
      cadastro: 'categorias',
    )).single;
    final todos = await p.procurar('');
    List<String> doNucleo({required bool soAtivos}) => [
      for (final r in todos)
        if (r['categoria_id'] == colaborador.id &&
            (!soAtivos || r['ativo'] == true))
          r.nome,
    ];
    expect(doNucleo(soAtivos: true), isNotEmpty);
    await p.tocar('filtro-relacao');
    await p.ate('as opções', () => p.existe('opcao-${colaborador.id}'));
    await p.tocar('opcao-${colaborador.id}');
    await p.ateNomes(doNucleo(soAtivos: false).take(20).toList());
    await p.tocar('so-ativos');
    await p.ateNomes(doNucleo(soAtivos: true).take(20).toList());
    // trocar um filtro antes de a busca digitada ter ido não a perde
    await p.digitar('busca', 'zz ninguem');
    await p.tocar('so-ativos');
    await p.ateTexto('Nada neste filtro.');
    await p.buscar('');
    await p.tocar('so-ativos');
    await p.ateNomes(doNucleo(soAtivos: true).take(20).toList());
  });

  testWidgets('criar, alterar e excluir um contato', (t) async {
    final p = await Prova.nova(t);
    await p.abrirNova();
    await p.digitar('nome', '  Zzelda   Nova ');
    await p.digitar('telefone', '11900000099');
    await p.digitar('uf', 'sp');
    // ao sair do campo a máscara aparece
    expect(p.valor('telefone'), '(11) 90000-0099');
    await p.salvar();
    var c = (await p.procurar('zzelda nova')).single;
    expect(
      (c.nome, c['telefone'], c['uf']),
      ('Zzelda Nova', '11900000099', 'SP'),
    );
    expect(p.valor('nome'), 'Zzelda Nova');
    // sem mexer não há o que salvar
    expect(p.ligado('salvar'), isFalse);
    await p.digitar('cidade', 'Santos');
    await p.salvar();
    c = (await p.procurar('zzelda')).single;
    expect((c['cidade'], c.rev), ('Santos', 2));

    // outro programa altera: esta ficha não grava por cima
    await p.noBanco(
      (b) => b.salvar(
        cadastro: 'contatos',
        id: c.id,
        corpo: contatoNovo('Zzelda De Fora', rev: 2),
      ),
    );
    await p.digitar('cidade', 'Olinda');
    await p.tocar('salvar');
    await p.ate('o aviso', () => p.existe('ver-atual'));
    expect((await p.procurar('zzelda')).single['cidade'], '');
    await p.tocar('ver-atual');
    await p.ate('a pergunta', () => p.existe('confirmar'));
    await p.tocar('confirmar');
    await p.ate('a versão atual', () => p.valor('nome') == 'Zzelda De Fora');

    // cancelar não exclui
    await p.tocar('excluir');
    await p.ate('a pergunta', () => p.existe('cancelar'));
    await p.tocar('cancelar');
    await p.ate('fechar a pergunta', () => !p.existe('cancelar'));
    expect(await p.procurar('zzelda'), hasLength(1));
    await p.tocar('excluir');
    await p.ate('a pergunta', () => p.existe('confirmar'));
    await p.tocar('confirmar');
    await p.ate('a lista', () => !p.existe('salvar') && p.existe('linha-0'));
    expect(await p.procurar('zzelda'), isEmpty);
  });

  testWidgets('excluir pela lista confere a versão', (t) async {
    final p = await Prova.nova(t);
    final primeiro = (await p.procurar('')).first;
    Future<void> excluir() async {
      await p.tocar('acoes-0');
      await p.ate('as ações', () => p.existe('acao-excluir'));
      await p.tocar('acao-excluir');
      await p.ate('a pergunta', () => p.existe('confirmar'));
      await p.tocar('confirmar');
    }

    // outro programa mudou o que esta lista ainda mostra como antes
    await p.noBanco(
      (b) => b.salvar(
        cadastro: 'contatos',
        id: primeiro.id,
        corpo: contatoNovo('Abel Mudou', rev: primeiro.rev),
      ),
    );
    await excluir();
    await p.ateTexto('Outra pessoa alterou este registro.');
    await p.ate('reler', () => p.nomes().first == 'Abel Mudou');
    await p.semRecado();
    // enquanto a exclusão não volta, a linha não se exclui de novo
    final solta = Completer<void>();
    p.nucleo.antes = (pedido) =>
        pedido == 'excluir' ? solta.future : Future.value();
    await excluir();
    await p.ate('fechar a pergunta', () => !p.existe('confirmar'));
    await p.tocar('acoes-0');
    await p.respirar();
    expect(p.existe('acao-excluir'), isFalse);
    solta.complete();
    await p.ateTexto('Excluído: Abel Mudou.');
    await p.ateFaixa('1–20 de 44');
    expect(await p.procurar('abel mudou'), isEmpty);
  });

  testWidgets('dado inválido é recusado no campo', (t) async {
    final p = await Prova.nova(t);
    await p.abrirNova();
    await p.digitar('nome', 'Z');
    await p.tocar('salvar');
    await p.ateTexto('O nome precisa ter pelo menos 2 letras.');
    expect(p.comFoco('nome'), isTrue);
    await p.digitar('nome', 'Zz Um');
    expect(p.temTexto('pelo menos 2 letras'), isFalse);
    for (final (campo, ruim, recado) in [
      ('telefone', '123', 'Telefone tem DDD'),
      ('cep', '123', 'CEP tem 8 dígitos'),
      ('uf', 'XX', 'UF é a sigla de um estado'),
    ]) {
      await p.digitar(campo, ruim);
      // o cursor está em outro campo: a recusa é que leva a pessoa ao errado
      await p.digitar('bairro', 'Centro');
      await p.tocar('salvar');
      await p.ateTexto(recado);
      expect(p.comFoco(campo), isTrue, reason: campo);
      await p.digitar(campo, '');
    }
    // o que passa do limite fica inteiro, com o aviso, e não se grava cortado
    await p.digitar('cidade', 'x' * 121);
    expect(p.valor('cidade').length, 121);
    expect(p.temTexto('até 120 letras, e aqui há 121'), isTrue);
    await p.tocar('salvar');
    await p.ateTexto('Este campo pode ter até 120 letras.');
    expect(await p.procurar('zz um'), isEmpty);
    // o espaço que veio na colagem sai ao deixar o campo
    await p.digitar('cidade', '');
    await p.digitar('uf', ' SP ');
    expect(p.temTexto('letras, e aqui'), isFalse);
    await p.digitar('bairro', 'Centro');
    expect(p.valor('uf'), 'SP');
  });

  testWidgets('categoria não repete nem some em uso', (t) async {
    final p = await Prova.nova(t);
    await p.peloMenu('menu-categorias');
    final categorias = await p.procurar('', cadastro: 'categorias');
    await p.ateNomes([for (final c in categorias) c.nome]);
    final emUso = categorias.first;
    expect(emUso['uso'], greaterThan(0));
    await p.abrirNova();
    await p.digitar('nome', emUso.nome.toUpperCase());
    await p.tocar('cor-ruim');
    await p.tocar('salvar');
    await p.ateTexto('Já existe uma categoria com esse nome.');
    await p.digitar('nome', 'Zz Vip');
    await p.salvar();
    final vip = (await p.procurar('zz vip', cadastro: 'categorias')).single;
    expect((vip['cor'], vip['ativa']), ('ruim', true));
    await p.voltar();
    await p.ateNomes([for (final c in categorias) c.nome, 'Zz Vip']);
    await p.tocar('acoes-0');
    await p.ate('as ações', () => p.existe('acao-excluir'));
    await p.tocar('acao-excluir');
    await p.ate('a pergunta', () => p.existe('confirmar'));
    await p.tocar('confirmar');
    await p.ateTexto('usam esta categoria');
    expect(
      (await p.procurar(emUso.nome, cadastro: 'categorias')).single.id,
      emUso.id,
    );
  });

  testWidgets('o mesmo pedido repetido grava um só', (t) async {
    final p = await Prova.nova(t);
    await p.abrirNova();
    await p.digitar('nome', 'Zz Clique Duplo');
    // dois toques antes de a tela mudar
    await t.tap(chave('salvar'));
    await t.tap(chave('salvar'));
    await p.ateTexto('Salvo.');
    await p.semRecado();
    expect(await p.procurar('zz clique'), hasLength(1));
    // na alteração, o segundo toque levaria a versão velha e acusaria conflito
    await p.digitar('cidade', 'Recife');
    await t.tap(chave('salvar'));
    await t.tap(chave('salvar'));
    await p.ateTexto('Salvo.');
    await p.semRecado();
    expect(p.existe('ver-atual'), isFalse);
    expect((await p.procurar('zz clique')).single['cidade'], 'Recife');
    await p.voltar();
    await p.ate('a lista', () => !p.existe('salvar'));

    // gravou, mas a resposta se perdeu: salvar de novo não faz outro
    await p.abrirNova();
    await p.digitar('nome', 'Zz Resposta Perdida');
    p.nucleo.depois = (pedido) async {
      if (pedido == 'salvar') throw falhaProvocada;
    };
    await p.tocar('salvar');
    await p.ateTexto('Falha provocada.');
    p.nucleo.depois = null;
    // com outros dados não finge que gravou
    await p.digitar('cidade', 'Olinda');
    await p.tocar('salvar');
    await p.ate('o aviso', () => p.existe('salvar-outro'));
    expect((await p.procurar('zz resposta')).single['cidade'], '');
    await p.digitar('cidade', '');
    await p.salvar();
    expect(await p.procurar('zz resposta'), hasLength(1));
    await p.voltar();
    await p.ate('a lista', () => !p.existe('salvar'));

    // gravou, a resposta se perdeu, e o registro foi excluído: ele não volta sozinho
    await p.abrirNova();
    await p.digitar('nome', 'Zz Voltou');
    p.nucleo.depois = (pedido) async {
      if (pedido == 'salvar') throw falhaProvocada;
    };
    await p.tocar('salvar');
    await p.ateTexto('Falha provocada.');
    p.nucleo.depois = null;
    final criado = (await p.procurar('zz voltou')).single;
    await p.noBanco(
      (b) => b.excluir(cadastro: 'contatos', id: criado.id, rev: criado.rev),
    );
    await p.tocar('salvar');
    await p.ateTexto('já foi criado e depois excluído');
    expect(await p.procurar('zz voltou'), isEmpty);
    await p.tocar('salvar-outro');
    await p.ateTexto('Salvo.');
    await p.semRecado();
    expect(await p.procurar('zz voltou'), hasLength(1));

    // excluiu, e a resposta se perdeu: excluir de novo não é erro
    p.nucleo.depois = (pedido) async {
      if (pedido == 'excluir') throw falhaProvocada;
    };
    Future<void> excluir() async {
      await p.tocar('excluir');
      await p.ate('a pergunta', () => p.existe('confirmar'));
      await p.tocar('confirmar');
    }

    await excluir();
    await p.ateTexto('Falha provocada.');
    p.nucleo.depois = null;
    await excluir();
    await p.ateTexto('Já estava excluído: Zz Voltou.');
    await p.ate('a lista', () => !p.existe('salvar') && p.existe('linha-0'));
  });

  testWidgets('os parâmetros gravam juntos e mudam a tela', (t) async {
    final p = await Prova.nova(t);
    expect(p.temTexto('(11) 9'), isTrue);
    await p.peloMenu('menu-parametros');
    await p.ate('os parâmetros', () => p.existe('empresa_nome'));
    await p.digitar('empresa_nome', 'Zz Empresa');
    await p.tocar('guia-Cadastro');
    await p.tocar('por_pagina-10');
    await p.tocar('mascara_telefone');
    expect(p.temTexto('Salvar 3 mudanças'), isTrue);

    // outro programa grava antes: nenhuma das três entra
    final linhas = (await p.noBanco((b) => b.parametros()))
        .firstWhere((x) => x.chave == 'por_pagina');
    await p.noBanco(
      (b) => b.gravarParametros(
        mudancas: [Mudanca(chave: linhas.chave, valor: '50', rev: linhas.rev)],
      ),
    );
    Future<String> valor(String chave) async =>
        (await p.noBanco((b) => b.parametros()))
            .firstWhere((x) => x.chave == chave)
            .valor;
    await p.tocar('salvar');
    await p.ateTexto('Alguém mudou os parâmetros antes de você.');
    expect(await valor('empresa_nome'), 'Mock CF');
    expect(await valor('por_pagina'), '50');
    await p.tocar('reler');
    await p.ate('a pergunta', () => p.existe('confirmar'));
    await p.tocar('confirmar');
    await p.ate('reler', () => !p.existe('reler') && !p.existe('confirmar'));

    // agora sim
    await p.tocar('por_pagina-10');
    await p.tocar('mascara_telefone');
    await p.digitar('achar', 'nome da emp');
    await p.digitar('empresa_nome', 'Zz Empresa');
    await p.salvar();
    expect(await valor('empresa_nome'), 'Zz Empresa');
    await p.peloMenu('menu-contatos');
    await p.ateFaixa('1–10 de 45');
    expect(p.temTexto('(11) 9'), isFalse);
    await t.tap(find.byType(DrawerButton));
    await p.ateTexto('Zz Empresa');
    await p.voltar();
    await p.ate('o menu fechar', () => !p.existe('tema'));

    // em branco volta para o nome de fábrica
    await p.peloMenu('menu-parametros');
    await p.ate('os parâmetros', () => p.existe('empresa_nome'));
    await p.digitar('empresa_nome', '');
    await p.salvar();
    expect(p.valor('empresa_nome'), 'Mock CF');
  });

  testWidgets('o tema do aparelho vale mais que o do sistema', (t) async {
    final p = await Prova.nova(t);
    Brightness brilho() => Cores.de(t.element(chave('busca'))).brilho;
    expect(brilho(), Brightness.dark);
    await p.peloMenu('menu-aparencia');
    await p.ate('a guia', () => p.existe('tema_padrao-claro'));
    await p.tocar('tema_padrao-claro');
    await p.salvar();
    // o item do menu volta à guia dele, mesmo já estando na tela
    await p.tocar('guia-Cadastro');
    expect(p.existe('tema_padrao-claro'), isFalse);
    await p.peloMenu('menu-aparencia');
    expect(p.existe('tema_padrao-claro'), isTrue);
    // o gesto de voltar leva ao começo, não para fora do aplicativo
    await p.voltar();
    await p.ate('a lista', () => p.existe('linha-0'));
    expect(brilho(), Brightness.light);
    await t.tap(find.byType(DrawerButton));
    await p.ate('o menu', () => p.existe('tema'));
    await p.tocar('tema');
    await p.ate('escurecer', () => brilho() == Brightness.dark);
    // e continua depois de fechar e abrir
    await p.abrirAplicativo();
    expect(brilho(), Brightness.dark);
  });

  testWidgets('o CEP preenche o endereço', (t) async {
    final p = await Prova.nova(t);
    await p.abrirNova();
    await p.digitar('cep', '13015-000');
    await p.ate('o endereço', () => p.valor('cidade') == 'Campinas');
    expect(p.valor('uf'), 'SP');
    expect(p.valor('logradouro'), isNotEmpty);
    await p.digitar('cep', '99999999');
    await p.ateTexto('CEP não encontrado na tabela de exemplo.');
    // não inventa nem apaga
    expect(p.valor('cidade'), 'Campinas');
  });

  testWidgets('o CEP não escreve por cima do digitado', (t) async {
    final p = await Prova.nova(t);
    await p.abrirNova();
    await p.digitar('logradouro', 'Rua Osório, 123, apto 4');
    await p.digitar('cep', '13015-000');
    await p.ate('o endereço', () => p.valor('cidade') == 'Campinas');
    expect(p.valor('logradouro'), 'Rua Osório, 123, apto 4');
    expect(p.temTexto('Mantive o endereço'), isTrue);
    // mexer só na pontuação não procura de novo
    var buscas = 0;
    p.nucleo.antes = (pedido) async {
      if (pedido == 'cep') buscas++;
    };
    await p.digitar('cidade', 'Valinhos');
    await p.digitar('cep', '13015000');
    await p.digitar('cep', '13.015-000');
    await p.respirar();
    expect(buscas, 0);
    // outro CEP troca o que o anterior pôs, e só isso
    await p.digitar('cep', '80010000');
    await p.ate('o outro endereço', () => p.valor('uf') == 'PR');
    expect(p.valor('cidade'), 'Valinhos');
    expect(p.valor('logradouro'), 'Rua Osório, 123, apto 4');
    // quem quer o endereço do CEP pede
    await p.tocar('usar-endereco');
    expect(p.valor('logradouro'), 'Rua XV de Novembro');
    expect(p.valor('cidade'), 'Curitiba');
    expect(p.existe('usar-endereco'), isFalse);
  });

  testWidgets('mudar o CEP de um contato não apaga o endereço dele', (t) async {
    final p = await Prova.nova(t);
    await p.abrirLinha(0);
    final logradouro = p.valor('logradouro');
    expect(logradouro, isNotEmpty);
    await p.digitar(
      'cep',
      p.valor('cep') == '80010-000' ? '13015000' : '80010000',
    );
    await p.ate('a oferta', () => p.existe('usar-endereco'));
    expect(p.valor('logradouro'), logradouro);
  });

  testWidgets('salvar espera o endereço do CEP', (t) async {
    final p = await Prova.nova(t);
    await p.abrirNova();
    await p.digitar('nome', 'Zz Do Cep');
    final solta = Completer<void>();
    p.nucleo.antes = (pedido) =>
        pedido == 'cep' ? solta.future : Future.value();
    await p.digitar('cep', '13015000');
    await p.tocar('salvar');
    await p.respirar();
    expect(await p.procurar('zz do cep'), isEmpty);
    // salvando, a ficha não deixa sair
    await p.voltar();
    await p.ateTexto('Ainda salvando.');
    await p.semRecado();
    solta.complete();
    await p.ateTexto('Salvo.');
    expect((await p.procurar('zz do cep')).single['cidade'], 'Campinas');
  });

  testWidgets('salvar com o CEP em busca espera a pessoa decidir', (t) async {
    final p = await Prova.nova(t);
    final antes = (await p.procurar('')).first;
    await p.abrirLinha(0);
    final solta = Completer<void>();
    p.nucleo.antes = (pedido) =>
        pedido == 'cep' ? solta.future : Future.value();
    await p.digitar(
      'cep',
      antes['cep'] == '80010000' ? '13015000' : '80010000',
    );
    await p.tocar('salvar');
    solta.complete();
    await p.ateTexto('o endereço do CEP é outro');
    expect(p.existe('usar-endereco'), isTrue);
    expect((await p.procurar('')).first.rev, antes.rev);
    await p.semRecado();
    await p.salvar();
    final depois = (await p.procurar('')).first;
    expect(depois['logradouro'], antes['logradouro']);
    expect(depois['cep'], isNot(antes['cep']));
  });

  testWidgets('salvar sem a posição diz que salvou', (t) async {
    final p = await Prova.nova(t);
    await p.abrirLinha(0);
    await p.digitar('cidade', 'Olinda');
    p.nucleo.antes = (pedido) async {
      if (pedido == 'vizinhos') throw falhaProvocada;
    };
    await p.tocar('salvar');
    await p.ateTexto('Salvo, mas não li o lugar na lista');
    expect((await p.procurar('')).first['cidade'], 'Olinda');
  });

  testWidgets('sem o endereço do CEP não salva calado', (t) async {
    final p = await Prova.nova(t);
    final antes = (await p.procurar('')).first;
    await p.abrirLinha(0);
    final solta = Completer<void>();
    p.nucleo.antes = (pedido) =>
        pedido == 'cep' ? solta.future : Future.value();
    await p.digitar('cep', '99999999');
    await p.tocar('salvar');
    solta.complete();
    await p.ateTexto('Ainda não salvei');
    expect((await p.procurar('')).first.rev, antes.rev);
    await p.semRecado();
    // avisada, a pessoa manda salvar assim mesmo
    await p.salvar();
    expect((await p.procurar('')).first['cep'], '99999999');
  });

  testWidgets('a tela tem todo campo do dicionário', (t) async {
    final p = await Prova.nova(t);
    for (final cad in cadastros()) {
      await p.peloMenu('menu-${cad.nome}');
      await p.ate('a lista', () => p.existe('linha-0'));
      final registros = await p.procurar('', cadastro: cad.nome);
      final primeiro = registros.first;
      for (final c in cad.campos.where((c) => c.naLista)) {
        final texto = emTexto(c, primeiro, mascara: true);
        expect(texto, isNotEmpty, reason: c.nome);
        expect(
          find.descendant(
            of: chave('linha-0'),
            matching: find.textContaining(texto, findRichText: true),
          ),
          // a cor se mostra na etiqueta; o resto, em texto
          findsWidgets,
          reason: c.nome,
        );
      }
      await p.abrirLinha(0);
      for (final c in cad.campos) {
        expect(p.existe(c.nome), c.naFicha, reason: c.nome);
      }
      expect(p.temTexto('categoria_'), isFalse, reason: 'nome de coluna');
      await p.voltar();
      await p.ate('a lista', () => !p.existe('salvar'));
    }
    final r = await p.noBanco((b) => b.resumo());
    await p.peloMenu('menu-resumo');
    await p.ate('o resumo', () => p.existe('resumo-Contatos'));
    expect(p.temTexto('${r.contatos}'), isTrue);
    await p.tocar('resumo-Contatos ativos');
    await p.ate('a lista', () => p.existe('faixa'));
    await p.ateFaixa('1–20 de ${r.ativos}');
  });

  testWidgets('criado agora volta para a página dele', (t) async {
    final p = await Prova.nova(t);
    await p.abrirNova();
    await p.digitar('nome', 'Rita Zz');
    await p.salvar();
    await p.ate('o lugar', () => p.rotulo('posicao').endsWith('/ 46'));
    await p.voltar();
    await p.ateFaixa('21–40 de 46');
    final linha = p.nomes().indexOf('Rita Zz');
    expect(_acesa(p, linha), isTrue);
    // e a lista rolou até ele
    expect(linha, greaterThan(10));
    expect(chave('nome-$linha').hitTestable(), findsOneWidget);
  });

  testWidgets('voltar logo depois de salvar leva ao lugar novo', (t) async {
    final p = await Prova.nova(t);
    await p.abrirLinha(0);
    final solta = Completer<void>();
    p.nucleo.depois = (pedido) =>
        pedido == 'vizinhos' ? solta.future : Future.value();
    await p.digitar('nome', 'Rita Zz');
    await p.tocar('salvar');
    await p.ateTexto('Salvo.');
    await p.voltar();
    await p.ate('a lista', () => !p.existe('salvar'));
    solta.complete();
    await p.ateFaixa('21–40 de 45');
    expect(_acesa(p, p.nomes().indexOf('Rita Zz')), isTrue);
  });

  testWidgets('dois toques abrem uma ficha só', (t) async {
    final p = await Prova.nova(t);
    await t.tap(chave('nome-0'));
    await t.tap(chave('nome-0'), warnIfMissed: false);
    await p.ate('a ficha', () => p.existe('salvar'));
    await p.voltar();
    await p.ate('a lista', () => !p.existe('salvar'));
    expect(p.nomes(), hasLength(20));
  });

  testWidgets('salvar vale mais que a leitura a caminho', (t) async {
    final p = await Prova.nova(t);
    await p.abrirLinha(0);
    final solta = Completer<void>();
    p.nucleo.depois = (pedido) =>
        pedido == 'registro' ? solta.future : Future.value();
    await p.tocar('viz-proximo');
    await p.digitar('cidade', 'Olinda');
    await p.tocar('salvar');
    solta.complete();
    await p.ateTexto('Salvo.');
    expect(p.rotulo('posicao'), '1 / 45');
    expect(p.valor('cidade'), 'Olinda');
    expect((await p.procurar('')).first['cidade'], 'Olinda');

    // a leitura chega antes da resposta, e a resposta é uma falha: o digitado continua na tela
    final outra = Completer<void>();
    final recusa = Completer<void>();
    p.nucleo.depois = (pedido) async {
      if (pedido == 'registro') await outra.future;
      if (pedido == 'salvar') {
        await recusa.future;
        throw falhaProvocada;
      }
    };
    await p.tocar('viz-proximo');
    await p.digitar('cidade', 'Belém');
    await p.tocar('salvar');
    outra.complete();
    await p.respirar();
    recusa.complete();
    await p.ateTexto('Falha provocada.');
    expect(p.valor('cidade'), 'Belém');
    expect(p.rotulo('posicao'), '1 / 45');
  });

  testWidgets('o que se digita durante uma leitura não some', (t) async {
    final p = await Prova.nova(t);
    await p.abrirLinha(0);
    var solta = Completer<void>();
    p.nucleo.depois = (pedido) async {
      if (pedido == 'registro' || pedido == 'parametros') await solta.future;
    };
    await p.tocar('viz-proximo');
    await p.digitar('cidade', 'Olinda');
    solta.complete();
    await p.ateTexto('Fiquei neste');
    expect(p.valor('cidade'), 'Olinda');
    expect(p.rotulo('posicao'), '1 / 45');
    await p.salvar();
    expect((await p.procurar('')).first['cidade'], 'Olinda');
    await p.voltar();
    await p.ate('a lista', () => !p.existe('salvar'));

    // nos parâmetros, a lista nova não entra por baixo do digitado: levaria a versão nova com o valor velho
    await p.peloMenu('menu-parametros');
    await p.ate('os parâmetros', () => p.existe('empresa_nome'));
    final empresa = (await p.noBanco((b) => b.parametros()))
        .firstWhere((x) => x.chave == 'empresa_nome');
    await p.noBanco(
      (b) => b.gravarParametros(
        mudancas: [
          Mudanca(chave: empresa.chave, valor: 'De outro', rev: empresa.rev),
        ],
      ),
    );
    await p.digitar('empresa_nome', 'Meu');
    await p.tocar('salvar');
    await p.ate('o conflito', () => p.existe('reler'));
    solta = Completer<void>();
    await p.tocar('reler');
    await p.ate('a pergunta', () => p.existe('confirmar'));
    await p.tocar('confirmar');
    await p.ate('fechar a pergunta', () => !p.existe('confirmar'));
    await p.digitar('empresa_nome', 'Meu de novo');
    solta.complete();
    await p.ateTexto('Não troquei');
    expect(p.valor('empresa_nome'), 'Meu de novo');
    await p.tocar('salvar');
    await p.ate('o conflito', () => p.existe('reler'));
    expect(
      (await p.noBanco((b) => b.parametros()))
          .firstWhere((x) => x.chave == 'empresa_nome')
          .valor,
      'De outro',
    );
  });

  testWidgets('sair com alteração pergunta', (t) async {
    final p = await Prova.nova(t);
    await p.abrirLinha(0);
    final nome = p.valor('nome');
    await p.digitar('nome', 'Mudei');
    for (final sair in [p.voltar, () => p.tocar('voltar')]) {
      await sair();
      await p.ate('a pergunta', () => p.existe('cancelar'));
      await p.tocar('cancelar');
      await p.ate('fechar a pergunta', () => !p.existe('cancelar'));
      expect(p.valor('nome'), 'Mudei');
    }
    await p.tocar('viz-proximo');
    await p.ate('a pergunta', () => p.existe('confirmar'));
    await p.tocar('confirmar');
    await p.ate('o segundo', () => p.rotulo('posicao') == '2 / 45');
    expect((await p.procurar('')).first.nome, nome);
    await p.voltar();
    await p.ate('a lista', () => !p.existe('salvar'));

    // e nos parâmetros
    await p.peloMenu('menu-parametros');
    await p.ate('os parâmetros', () => p.existe('empresa_nome'));
    await p.digitar('empresa_nome', 'Zz Não Salvo');
    await p.voltar();
    await p.ate('a pergunta', () => p.existe('confirmar'));
    await p.tocar('confirmar');
    await p.ate('a lista', () => p.existe('linha-0'));
  });

  testWidgets('ficha que outro excluiu se salva como nova', (t) async {
    final p = await Prova.nova(t);
    final c = (await p.procurar('')).first;
    await p.abrirLinha(0);
    await p.digitar('cidade', 'Olinda');
    await p.noBanco(
      (b) => b.excluir(cadastro: 'contatos', id: c.id, rev: c.rev),
    );
    await p.tocar('salvar');
    await p.ate('o aviso', () => p.existe('salvar-novo'));
    // sair pergunta antes de jogar fora
    await p.tocar('sair');
    await p.ate('a pergunta', () => p.existe('cancelar'));
    await p.tocar('cancelar');
    await p.ate('fechar a pergunta', () => !p.existe('cancelar'));
    expect(p.valor('cidade'), 'Olinda');
    // nem a resposta perdida faz dois
    p.nucleo.depois = (pedido) async {
      if (pedido == 'salvar') throw falhaProvocada;
    };
    await p.tocar('salvar-novo');
    await p.ateTexto('Falha provocada.');
    p.nucleo.depois = null;
    await p.salvar();
    final novo = (await p.procurar(c.nome)).single;
    expect((novo['cidade'], novo.id == c.id), ('Olinda', false));
  });

  testWidgets('a categoria desativada continua no filtro', (t) async {
    final p = await Prova.nova(t);
    final c = (await p.procurar('parceiro', cadastro: 'categorias')).single;
    await p.noBanco(
      (b) => b.salvar(
        cadastro: 'categorias',
        id: c.id,
        corpo: jsonEncode({
          'nome': c.nome,
          'cor': c['cor'],
          'ativa': false,
          'rev': c.rev,
        }),
      ),
    );
    await p.tocar('filtro-relacao');
    await p.ate('as opções', () => p.existe('opcao-${c.id}'));
    expect(p.temTexto('desativada'), isTrue);
    await p.tocar('opcao-${c.id}');
    await p.ate('filtrar', () => !p.existe('opcao-${c.id}'));
    expect(p.nomes(), isNotEmpty);
    // na ficha, ela não se escolhe mais
    await p.abrirNova();
    await p.tocar('categoria_id');
    await p.ate('a folha', () => p.existe('criar-relacao'));
    await p.digitar('procurar-relacao', c.nome);
    await p.ateTexto('Nada com esse nome.');
  });

  testWidgets('a relação se acha digitando e se cria ali', (t) async {
    final p = await Prova.nova(t);
    await p.abrirNova();
    await p.digitar('nome', 'Zz Com Categoria');
    await p.tocar('categoria_id');
    await p.ate('a folha', () => p.existe('criar-relacao'));
    await p.digitar('procurar-relacao', 'Zz Nova');
    await p.ateTexto('Nada com esse nome.');
    await p.tocar('criar-relacao');
    await p.ate('o diálogo', () => p.existe('nova-nome'));
    expect(p.valor('nova-nome'), 'Zz Nova');
    await p.tocar('nova-criar');
    await p.ate('criar', () => !p.existe('nova-nome'));
    await p.salvar();
    final c = (await p.procurar('zz com')).single;
    expect(c['categoria_nome'], 'Zz Nova');
    await p.tocar('categoria_id-limpar');
    await p.salvar();
    expect((await p.procurar('zz com')).single['categoria_id'], isNull);
  });

  testWidgets('leitura que falha avisa e não mostra o que não vale', (t) async {
    final p = await Prova.nova(t);
    p.nucleo.antes = (pedido) async {
      if (pedido != 'parametros') throw falhaProvocada;
    };
    // a página que não veio não conta
    await p.tocar('pag-proxima');
    await p.ateTexto('Falha provocada.');
    expect(p.temTexto('segredo do banco'), isFalse);
    expect(p.rotulo('faixa'), '1–20 de 45');
    // filtro novo que falhou não deixa as linhas do velho
    await p.buscar('a');
    await p.ate('esvaziar', () => !p.existe('linha-0'));
    p.nucleo.antes = null;
    await p.tocar('tentar');
    final casam = (await p.procurar('a')).length;
    await p.ateFaixa('1–20 de $casam');

    // na ficha, o registro que não veio não fica com os dados do outro
    await p.abrirLinha(0);
    p.nucleo.antes = (_) => throw falhaProvocada;
    await p.tocar('viz-proximo');
    await p.ateTexto('Falha provocada.');
    expect(p.existe('nome'), isFalse);
    expect(p.existe('salvar'), isFalse);
    p.nucleo.antes = null;
    await p.tocar('tentar');
    await p.ate('o segundo', () => p.existe('nome'));
    expect(p.rotulo('posicao'), '2 / $casam');
  });

  testWidgets('resposta atrasada não troca a tela', (t) async {
    final p = await Prova.nova(t);
    // a primeira busca demora mais que a segunda
    final solta = Completer<void>();
    var primeira = true;
    p.nucleo.depois = (pedido) async {
      if (pedido == 'listar' && primeira) {
        primeira = false;
        await solta.future;
      }
    };
    await p.buscar('ursula');
    await p.ate('a primeira busca sair', () => !primeira);
    await p.buscar('ipe');
    await p.ateNomes(['Bento Ipê']);
    solta.complete();
    for (var i = 0; i < 10; i++) {
      await p.respirar();
    }
    expect(p.nomes(), ['Bento Ipê']);
  });
}

bool _acesa(Prova p, int i) {
  final linha = p.t.widget<Container>(
    find
        .descendant(of: chave('linha-$i'), matching: find.byType(Container))
        .first,
  );
  return linha.color != null;
}
