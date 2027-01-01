// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

import 'dart:io';

import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:mockcf/aplicativo.dart';
import 'package:mockcf/estado.dart';
import 'package:mockcf/ponte/api.dart';
import 'package:mockcf/registro.dart';

Finder chave(String id) => find.byKey(ValueKey(id));

/// Uma pasta nova, que some no fim mesmo que o teste caia no meio. O banco pode ainda estar se fechando por trás, e o Windows
/// não apaga arquivo aberto: tenta por uns segundos.
Future<Directory> pastaDoTeste(WidgetTester t) async {
  final pasta = (await t.runAsync(
    () => Directory.systemTemp.createTemp('mockcf_'),
  ))!;
  addTearDown(
    () => t.runAsync(() async {
      for (var i = 0; pasta.existsSync(); i++) {
        try {
          pasta.deleteSync(recursive: true);
        } on FileSystemException {
          if (i == 100) rethrow;
          await Future<void>.delayed(const Duration(milliseconds: 50));
        }
      }
    }),
  );
  return pasta;
}

/// O aplicativo aberto num banco novo, tocado como uma pessoa tocaria.
class Prova {
  Prova._(this.t, this.pasta, this.banco);

  static Future<Prova> nova(WidgetTester t) async {
    late Prova p;
    // registrada antes: o que se registra depois, como fechar o banco, roda primeiro
    final pasta = await pastaDoTeste(t);
    await t.runAsync(() async {
      final banco = await Nucleo.abrir(pasta: pasta.path);
      p = Prova._(t, pasta, banco);
    });
    addTearDown(() async {
      // tirar da tela fecha o banco do aplicativo
      await t.pumpWidget(const SizedBox());
      await t.runAsync(() async {
        await p.banco.fechar();
        // um teste pode ter aberto o aplicativo mais de uma vez: espera cada banco terminar de se fechar
        for (final n in p._abertos) {
          await n.fechar();
        }
      });
    });
    await p.abrirAplicativo();
    return p;
  }

  final WidgetTester t;
  final Directory pasta;

  /// Outra porta para o mesmo banco, como um segundo programa aberto.
  final Nucleo banco;

  /// O que o aplicativo usa.
  late NucleoDeProva nucleo;
  final _abertos = <Nucleo>[];

  Future<void> abrirAplicativo() async {
    await t.pumpWidget(
      Aplicativo(
        key: UniqueKey(),
        pasta: () async => pasta.path,
        abrir: (pasta) async {
          nucleo = NucleoDeProva(await Nucleo.abrir(pasta: pasta));
          _abertos.add(nucleo);
          return Estado.com(nucleo, pasta);
        },
      ),
    );
    await ate('a lista chegar', () => existe('linha-0'));
  }

  bool existe(String id) => chave(id).evaluate().isNotEmpty;
  bool temTexto(String texto) =>
      find.textContaining(texto).evaluate().isNotEmpty;

  /// Espera de verdade: o banco roda em outra thread, fora do relógio do teste.
  Future<void> ate(String oQue, bool Function() pronto) async {
    final relogio = Stopwatch()..start();
    while (!pronto()) {
      if (relogio.elapsed > const Duration(seconds: 10)) {
        fail('esperando $oQue');
      }
      await respirar();
    }
    // a animação de entrada ou de saída termina antes do próximo toque
    for (var i = 0; i < 8; i++) {
      await respirar();
    }
  }

  Future<void> respirar() async {
    await t.runAsync(
      () => Future<void>.delayed(const Duration(milliseconds: 4)),
    );
    await t.pump(const Duration(milliseconds: 60));
  }

  Future<void> ateTexto(String texto) =>
      ate('o texto "$texto"', () => temTexto(texto));

  /// Os botões dos recados de falha. Quem toca não os procura rolando a tela: eles é que têm de vir à vista.
  static const _dosRecados = {
    'tentar',
    'ver-atual',
    'salvar-outro',
    'salvar-novo',
    'sair',
    'reler',
  };

  Future<void> tocar(String id) async {
    if (_dosRecados.contains(id)) {
      expect(chave(id).hitTestable(), findsOneWidget, reason: '$id à vista');
    } else {
      await t.ensureVisible(chave(id));
      await t.pump();
    }
    await t.tap(chave(id));
    await t.pump();
  }

  EditableText _campo(String id) => t.widget<EditableText>(
    find.descendant(of: chave(id), matching: find.byType(EditableText)),
  );

  bool comFoco(String id) => _campo(id).focusNode.hasFocus;

  /// Toca no campo e troca o texto inteiro.
  Future<void> digitar(String id, String texto) async {
    if (!comFoco(id)) await tocar(id);
    for (var i = 0; i < 50 && !comFoco(id); i++) {
      await respirar();
    }
    expect(comFoco(id), isTrue, reason: 'sem foco em $id');
    await t.enterText(chave(id), texto);
    await t.pump();
  }

  /// O gesto ou o botão "voltar" do aparelho.
  Future<void> voltar() async {
    await t.binding.handlePopRoute();
    await t.pump();
  }

  String valor(String id) => _campo(id).controller.text;

  bool ligado(String id) => switch (t.widget(chave(id))) {
    final IconButton b => b.onPressed != null,
    final ButtonStyleButton b => b.enabled,
    final w => fail('$id não é botão: $w'),
  };

  String rotulo(String id) => t.widget<Text>(chave(id)).data!;

  /// Os nomes na tela, em ordem.
  List<String> nomes() => [
    for (var i = 0; existe('nome-$i'); i++)
      (t.widget<Text>(chave('nome-$i')).textSpan! as TextSpan).text!,
  ];

  Future<void> ateNomes(List<String> esperados) => ate(
    'os nomes $esperados',
    () => nomes().join('|') == esperados.join('|'),
  );

  Future<void> ateFaixa(String faixa) =>
      ate('a faixa $faixa', () => existe('faixa') && rotulo('faixa') == faixa);

  Future<void> buscar(String q) => digitar('busca', q);

  Future<void> abrirLinha(int i) async {
    await tocar('nome-$i');
    await ate('a ficha', () => existe('salvar'));
  }

  Future<void> abrirNova() async {
    await tocar('novo');
    await ate('a ficha', () => existe('salvar'));
  }

  Future<void> salvar() async {
    await tocar('salvar');
    await ateTexto('Salvo.');
    await semRecado();
  }

  /// O recado some sozinho; aqui some já.
  Future<void> semRecado() async {
    recados.currentState!.clearSnackBars();
    await ate('o recado sair', () => find.byType(SnackBar).evaluate().isEmpty);
  }

  Future<void> peloMenu(String id) async {
    await t.tap(find.byType(DrawerButton));
    await ate('o menu', () => existe(id));
    await tocar(id);
    await ate('o menu fechar', () => !existe('tema') || existe('confirmar'));
  }

  Future<T> noBanco<T>(Future<T> Function(Nucleo) pedido) async =>
      (await t.runAsync(() async => [await pedido(banco)]))!.single;

  Future<List<Registro>> procurar(
    String q, {
    String cadastro = 'contatos',
  }) async {
    final l = await noBanco(
      (b) => b.listar(
        cadastro: cadastro,
        filtro: Filtro(q: q, soAtivos: false),
        porPagina: 50,
        pagina: 1,
      ),
    );
    return l.itens.map(Registro.de).toList();
  }
}

/// O núcleo de verdade, com um lugar para atrasar, perder a resposta ou falhar.
class NucleoDeProva implements Nucleo {
  NucleoDeProva(this._real);

  final Nucleo _real;

  /// Roda antes de cada pedido, com o nome dele. Quem lança faz o pedido falhar sem chegar ao banco.
  Future<void> Function(String pedido)? antes;

  /// Roda depois de o banco responder, antes de a tela saber.
  Future<void> Function(String pedido)? depois;

  Future<T> _passar<T>(String pedido, Future<T> Function() fazer) async {
    await antes?.call(pedido);
    final r = await fazer();
    await depois?.call(pedido);
    return r;
  }

  @override
  Future<Cep> cep({required String cep}) =>
      _passar('cep', () => _real.cep(cep: cep));

  @override
  Future<void> excluir({
    required String cadastro,
    required int id,
    required int rev,
  }) => _passar(
    'excluir',
    () => _real.excluir(cadastro: cadastro, id: id, rev: rev),
  );

  /// Quantas vezes o fecharam.
  int fechado = 0;

  @override
  Future<void> fechar() {
    fechado++;
    return _real.fechar();
  }

  @override
  Future<List<Parametro>> gravarParametros({required List<Mudanca> mudancas}) =>
      _passar(
        'gravarParametros',
        () => _real.gravarParametros(mudancas: mudancas),
      );

  @override
  Future<Lista> listar({
    required String cadastro,
    required Filtro filtro,
    int? porPagina,
    required int pagina,
  }) => _passar(
    'listar',
    () => _real.listar(
      cadastro: cadastro,
      filtro: filtro,
      porPagina: porPagina,
      pagina: pagina,
    ),
  );

  @override
  Future<List<Parametro>> parametros() =>
      _passar('parametros', _real.parametros);

  @override
  Future<String> registro({required String cadastro, required int id}) =>
      _passar('registro', () => _real.registro(cadastro: cadastro, id: id));

  @override
  Future<Resumo> resumo() => _passar('resumo', _real.resumo);

  @override
  Future<String> salvar({
    required String cadastro,
    int? id,
    required String corpo,
  }) => _passar(
    'salvar',
    () => _real.salvar(cadastro: cadastro, id: id, corpo: corpo),
  );

  @override
  Future<Vizinhos> vizinhos({
    required String cadastro,
    required int id,
    required Filtro filtro,
  }) => _passar(
    'vizinhos',
    () => _real.vizinhos(cadastro: cadastro, id: id, filtro: filtro),
  );

  @override
  void dispose() => _real.dispose();

  @override
  bool get isDisposed => _real.isDisposed;
}

/// Uma recusa inventada, para ver a tela sem resposta.
const falhaProvocada = Falha(
  codigo: 'erro_interno',
  mensagem: 'Falha provocada.',
  detalhe: 'segredo do banco',
);
