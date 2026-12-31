// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

import 'dart:convert';
import 'dart:io';

import 'package:flutter/services.dart';
import 'package:flutter_rust_bridge/flutter_rust_bridge_for_generated.dart'
    show ExternalLibrary;
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:mockcf/aplicativo.dart';
import 'package:mockcf/estado.dart';
import 'package:mockcf/main.dart' show aoFalhar, aoFalharNaTela, preparar;
import 'package:mockcf/ponte/api.dart';
import 'package:mockcf/ponte/frb_generated.dart';
import 'package:mockcf/preferencias.dart';
import 'package:mockcf/registro.dart';
import 'package:mockcf/tema.dart';

import 'jornadas.dart';
import 'prova.dart';

void main() {
  setUpAll(() async {
    final nome = Platform.isWindows ? 'mockcf_ponte.dll' : 'libmockcf_ponte.so';
    final biblioteca = File('ponte/target/debug/$nome');
    if (!biblioteca.existsSync()) {
      fail('falta a biblioteca do núcleo: rode `cargo build` dentro de ponte/');
    }
    await RustLib.init(
      externalLibrary: ExternalLibrary.open(biblioteca.absolute.path),
    );
  });

  setUp(() {
    final v =
        TestWidgetsFlutterBinding.instance.platformDispatcher.views.single;
    v
      ..devicePixelRatio = 3
      ..physicalSize = const Size(360, 772) * 3;
    addTearDown(v.reset);
  });

  jornadas();

  test('todo cenário do contrato tem resposta aqui', () {
    final cenarios = [
      for (final f in Directory('../contrato/casos').listSync())
        f.uri.pathSegments.last,
    ]..sort();
    expect(cenarios, cobertura.keys);
    final aqui = File('test/jornadas.dart').readAsStringSync();
    for (final teste in cobertura.values) {
      expect(
        teste.startsWith('não se aplica: ') ||
            aqui.contains("testWidgets('$teste'"),
        isTrue,
        reason: teste,
      );
    }
  });

  // o texto que não cabe estoura, e o estouro reprova o teste
  for (final (nome, tamanho) in [
    ('num aparelho pequeno', const Size(320, 640)),
    ('deitado', const Size(772, 360)),
  ]) {
    testWidgets('letra em dobro cabe $nome', (t) async {
      t.view.physicalSize = tamanho * 3;
      t.platformDispatcher.textScaleFactorTestValue = 2;
      addTearDown(t.platformDispatcher.clearTextScaleFactorTestValue);
      final p = await Prova.nova(t);
      await p.abrirLinha(0);
      await p.digitar('nome', 'Z');
      await p.tocar('salvar');
      await p.ateTexto('pelo menos 2 letras');
      await p.tocar('categoria_id');
      await p.ate('a folha', () => p.existe('criar-relacao'));
      await p.tocar('criar-relacao');
      await p.ate('o diálogo', () => p.existe('nova-nome'));
      for (var i = 0; i < 2; i++) {
        await p.voltar();
        await p.ate('fechar', () => true);
      }
      await p.voltar();
      await p.ate('a pergunta', () => p.existe('confirmar'));
      await p.tocar('confirmar');
      await p.ate('a lista', () => !p.existe('salvar'));
      await p.peloMenu('menu-parametros');
      await p.ate('os parâmetros', () => p.existe('empresa_nome'));
      await p.tocar('guia-Cadastro');
      await p.tocar('por_pagina-10');
      await p.tocar('desfazer');
      await p.peloMenu('menu-resumo');
      await p.ate('o resumo', () => p.existe('resumo-Contatos'));
    });
  }

  // deitado, a tela é baixa: o que deu errado tem de vir para dentro dela, sem ninguém rolar
  testWidgets('a falha aparece com a tela rolada', (t) async {
    t.view.physicalSize = const Size(772, 360) * 3;
    final p = await Prova.nova(t);
    void rolarAteOFim() {
      final s = t.state<ScrollableState>(find.byType(Scrollable).first);
      s.position.jumpTo(s.position.maxScrollExtent);
    }

    void aVista(String id) {
      final r = t.getRect(chave(id));
      expect(r.top, greaterThanOrEqualTo(0), reason: id);
      expect(r.bottom, lessThanOrEqualTo(360), reason: id);
      expect(chave(id).hitTestable(), findsOneWidget, reason: id);
    }

    // a lista: a página que não veio
    p.nucleo.antes = (pedido) async => throw falhaProvocada;
    rolarAteOFim();
    await t.pump();
    await t.tap(chave('pag-proxima'));
    await p.ateTexto('Falha provocada.');
    aVista('tentar');
    p.nucleo.antes = null;
    await p.tocar('tentar');
    await p.ate('a lista', () => !p.existe('tentar'));

    // a ficha
    await p.tocar('nome-0');
    await p.ate('a ficha', () => p.existe('salvar'));
    final c = (await p.procurar(p.valor('nome'))).single;
    await p.digitar('nome', 'Zz Rolada');
    await p.noBanco(
      (b) => b.excluir(cadastro: 'contatos', id: c.id, rev: c.rev),
    );
    rolarAteOFim();
    await t.pump();
    await t.tap(chave('salvar'));
    await p.ate('o aviso', () => p.existe('sair'));
    aVista('sair');
  });

  testWidgets('deitado, nada fica sob os botões do aparelho', (t) async {
    const largura = 772.0;
    const barra = 48.0;
    t.view.physicalSize = const Size(largura, 360) * 3;
    t.view.padding = const FakeViewPadding(right: barra * 3);
    t.view.viewPadding = const FakeViewPadding(right: barra * 3);
    final p = await Prova.nova(t);
    void conferir(String id) => expect(
      t.getRect(chave(id)).right,
      lessThanOrEqualTo(largura - barra),
      reason: id,
    );
    conferir('acoes-0');
    conferir('pag-ultima');
    await p.abrirLinha(0);
    conferir('nome');
    conferir('salvar');
    // com o teclado aberto não sobra altura para o campo e a barra: fica o campo
    t.view.viewInsets = const FakeViewPadding(bottom: 200 * 3);
    await p.ate('a barra sair', () => !p.existe('salvar'));
    await p.digitar('cidade', 'Olinda');
    await p.respirar();
    final campo = t.getRect(chave('cidade'));
    expect(campo.top, greaterThanOrEqualTo(56));
    expect(campo.bottom, lessThanOrEqualTo(160));
    t.view.viewInsets = FakeViewPadding.zero;
    await p.ate('a barra voltar', () => p.existe('salvar'));
    await p.salvar();
    await p.voltar();
    await p.ate('a lista', () => !p.existe('salvar'));
    await p.peloMenu('menu-parametros');
    await p.ate('os parâmetros', () => p.existe('empresa_nome'));
    conferir('empresa_nome');
    await p.peloMenu('menu-resumo');
    await p.ate('o resumo', () => p.existe('resumo-Contatos'));
    conferir('resumo-Contatos');
  });

  testWidgets('falha no meio de um toque também aparece', (t) async {
    final antes = FlutterError.onError;
    await t.pumpWidget(
      MaterialApp(
        scaffoldMessengerKey: recados,
        home: Scaffold(
          body: TextButton(
            onPressed: () => throw StateError('no toque'),
            child: const Text('Tocar'),
          ),
        ),
      ),
    );
    FlutterError.onError = aoFalharNaTela;
    await t.tap(find.text('Tocar'));
    await t.pump();
    await t.pump();
    FlutterError.onError = antes;
    expect(find.textContaining('Algo deu errado'), findsOneWidget);
    expect(find.textContaining('no toque'), findsNothing);
  });

  testWidgets('em pé, a barra sobe com o teclado', (t) async {
    final p = await Prova.nova(t);
    await p.abrirLinha(0);
    t.view.viewInsets = const FakeViewPadding(bottom: 300 * 3);
    await p.ate('assentar', () => true);
    expect(t.getRect(chave('salvar')).bottom, lessThanOrEqualTo(772 - 300));
  });

  testWidgets('começar de novo depois de uma falha funciona', (t) async {
    const canal = MethodChannel('mockcf');
    final pasta = Directory.systemTemp.createTempSync('mockcf_');
    addTearDown(() => pasta.deleteSync(recursive: true));
    var vezes = 0;
    t.binding.defaultBinaryMessenger.setMockMethodCallHandler(canal, (_) async {
      if (vezes++ == 0) throw PlatformException(code: 'falhou');
      return pasta.path;
    });
    addTearDown(
      () => t.binding.defaultBinaryMessenger.setMockMethodCallHandler(
        canal,
        null,
      ),
    );
    // a biblioteca já está aberta, como depois de uma primeira tentativa
    await t.runAsync(() async {
      await expectLater(preparar(), throwsA(isA<PlatformException>()));
      expect(await preparar(), pasta.path);
    });
  });

  test('erro sem tela para mostrar fica no registro', () {
    final linhas = <String?>[];
    final antes = debugPrint;
    debugPrint = (texto, {wrapWidth}) => linhas.add(texto);
    addTearDown(() => debugPrint = antes);
    expect(aoFalhar(StateError('sumiu'), StackTrace.current), isTrue);
    expect(linhas.join('\n'), contains('sumiu'));
  });

  testWidgets('o toque e o leitor de tela acham tudo', (t) async {
    final leitor = t.ensureSemantics();
    final p = await Prova.nova(t);
    Future<void> conferir() async {
      await expectLater(t, meetsGuideline(androidTapTargetGuideline));
      await expectLater(t, meetsGuideline(labeledTapTargetGuideline));
      await expectLater(t, meetsGuideline(textContrastGuideline));
    }

    await conferir();
    await p.abrirLinha(0);
    await conferir();
    await p.voltar();
    await p.ate('a lista', () => !p.existe('salvar'));
    await t.tap(find.byType(DrawerButton));
    await p.ate('o menu', () => p.existe('tema'));
    await conferir();
    await p.tocar('tema');
    await p.voltar();
    await p.ate('o menu fechar', () => !p.existe('tema'));
    await conferir();
    // nos dois temas: o de agora, o claro, e o escuro
    for (var i = 0; i < 2; i++) {
      await p.peloMenu('menu-parametros');
      await p.ate('os parâmetros', () => p.existe('empresa_nome'));
      await conferir();
      await p.peloMenu('menu-resumo');
      await p.ate('o resumo', () => p.existe('resumo-copia'));
      await conferir();
      await t.tap(find.byType(DrawerButton));
      await p.ate('o menu', () => p.existe('tema'));
      await p.tocar('tema');
      await p.voltar();
      await p.ate('o menu fechar', () => !p.existe('tema'));
    }
    leitor.dispose();
  });

  testWidgets('banco estragado volta à cópia mais nova', (t) async {
    final a = await _Abertura.nova(t);
    await a.copiar('2026-01-01', 'Zz Primeira');
    await a.copiar('2026-01-02', 'Zz Segunda');
    await a.copiar('2026-01-03', 'Zz Terceira');
    // a mais nova também estragou: quem se oferece é a anterior
    await a.estragar('copias/mockcf-2026-01-03.db');
    await a.estragar('mockcf.db');
    await a.abrir();
    await a.ate(() => existe('voltar-copia'));
    expect(
      find.textContaining('está estragado. A cópia mais nova é de 02/01/2026,'),
      findsOneWidget,
    );
    expect(find.textContaining('not a database'), findsNothing);
    // cancelar não mexe em nada
    await t.tap(chave('voltar-copia'));
    await a.ate(() => existe('cancelar'));
    expect(
      find.textContaining('O banco estragado fica guardado.'),
      findsOneWidget,
    );
    await t.tap(chave('cancelar'));
    await a.ate(() => !existe('cancelar'));
    expect(a.arquivo('mockcf.db').readAsStringSync(), _estragado);
    await t.tap(chave('voltar-copia'));
    await a.ate(() => existe('confirmar'));
    await t.tap(chave('confirmar'));
    await a.ate(() => existe('linha-0'));
    await a.ate(
      () => find
          .textContaining('O banco voltou à cópia de 02/01/2026,')
          .evaluate()
          .isNotEmpty,
    );
    expect(await a.quantos('zz'), 2);
    expect(
      a.arquivo('copias/mockcf-estragado-1.db').readAsStringSync(),
      _estragado,
    );
  });

  testWidgets('banco que sumiu volta à cópia', (t) async {
    final a = await _Abertura.nova(t);
    await a.copiar('2026-01-01', 'Zz Primeira');
    a.arquivo('mockcf.db').deleteSync();
    await a.abrir();
    await a.ate(() => existe('voltar-copia'));
    expect(find.textContaining('O arquivo do banco sumiu.'), findsOneWidget);
    await t.tap(chave('voltar-copia'));
    await a.ate(() => existe('confirmar'));
    // não há o que guardar
    expect(find.textContaining('fica guardado'), findsNothing);
    await t.tap(chave('confirmar'));
    await a.ate(() => existe('linha-0'));
    expect(await a.quantos('zz'), 1);
  });

  testWidgets('sem cópia que sirva, o recado diz e tenta de novo', (t) async {
    final a = await _Abertura.nova(t);
    await a.estragar('mockcf.db');
    await a.abrir();
    await a.ate(() => existe('tentar'));
    expect(find.textContaining('Não há cópia que sirva.'), findsOneWidget);
    expect(existe('voltar-copia'), isFalse);
    expect(find.textContaining('not a database'), findsNothing);
    a.arquivo('mockcf.db').deleteSync();
    await t.tap(chave('tentar'));
    await a.ate(() => existe('linha-0'));
  });

  testWidgets('a cópia que estragou depois de oferecida não entra', (t) async {
    final a = await _Abertura.nova(t);
    await a.copiar('2026-01-01', 'Zz Primeira');
    await a.copiar('2026-01-02', 'Zz Segunda');
    await a.estragar('mockcf.db');
    await a.abrir();
    await a.ate(() => existe('voltar-copia'));
    await a.estragar('copias/mockcf-2026-01-02.db');
    await t.tap(chave('voltar-copia'));
    await a.ate(() => existe('confirmar'));
    await t.tap(chave('confirmar'));
    await a.ate(
      () => find.textContaining('é de 01/01/2026,').evaluate().isNotEmpty,
    );
    expect(
      find.textContaining('Não consegui voltar à cópia de 02/01/2026,'),
      findsOneWidget,
    );
    expect(existe('voltar-copia'), isTrue);
    expect(a.arquivo('mockcf.db').readAsStringSync(), _estragado);
  });

  testWidgets('parâmetros que não vêm não deixam o banco aberto', (t) async {
    final a = await _Abertura.nova(t);
    await t.runAsync(() async {
      final n = NucleoDeProva(await Nucleo.abrir(pasta: a.pasta.path))
        ..antes = (_) => throw falhaProvocada;
      await expectLater(Estado.com(n, a.pasta.path), throwsA(falhaProvocada));
      expect(n.fechado, 1);
    });
  });

  test('o tema novo entra inteiro no lugar do velho', () async {
    final pasta = Directory.systemTemp.createTempSync('mockcf_');
    addTearDown(() => pasta.deleteSync(recursive: true));
    final arquivo = File('${pasta.path}/aparelho.json');
    await Preferencias(pasta.path).guardarTema(escuro: false);
    // sem ter onde escrever o novo, o de antes continua
    final parte = Directory('${arquivo.path}.parte')..createSync();
    final p = Preferencias(pasta.path);
    await expectLater(
      p.guardarTema(escuro: true),
      throwsA(isA<FileSystemException>()),
    );
    expect(Preferencias(pasta.path).temaEscuro, isFalse);
    parte.deleteSync();
    await p.guardarTema(escuro: true);
    expect(Preferencias(pasta.path).temaEscuro, isTrue);
    expect(pasta.listSync(), hasLength(1));
  });

  test('toda cor do núcleo tem nome na tela', () {
    final descricao = jsonDecode(
      File('../contrato/openapi.json').readAsStringSync(),
    );
    final doNucleo =
        // ignore: avoid_dynamic_calls
        descricao['components']['schemas']['Cor']['enum'] as List<Object?>;
    expect(cores.keys, unorderedEquals(doNucleo));
  });

  test('nada do aplicativo sai do aparelho', () {
    final regras = File('android/app/src/main/res/xml/copias.xml')
        .readAsStringSync();
    for (final modo in ['cloud-backup', 'device-transfer']) {
      final parte = regras.split('<$modo>')[1].split('</$modo>').first;
      final dominios = [
        for (final m in RegExp(
          r'<exclude domain="(\w+)" path="\." />',
        ).allMatches(parte))
          m[1],
      ];
      const comuns = ['root', 'file', 'database', 'sharedpref'];
      expect(dominios, [
        ...comuns,
        'external',
        for (final d in comuns) 'device_$d',
      ], reason: modo);
    }
  });

  testWidgets('banco mais novo não oferece tentar de novo', (t) async {
    const recado = 'Este banco é de uma versão mais nova do programa.';
    await t.pumpWidget(
      Aplicativo(
        pasta: () async => 'x',
        abrir: (_) async =>
            throw const Falha(codigo: 'banco_mais_novo', mensagem: recado),
      ),
    );
    await t.pump();
    expect(find.text(recado), findsOneWidget);
    expect(chave('tentar'), findsNothing);
    await t.pumpWidget(const SizedBox());
  });

  test('registro incompleto não se forma', () {
    expect(Registro.de('{"id":7,"rev":3,"nome":"Zz"}').id, 7);
    for (final ruim in [
      '{"rev":3,"nome":"Zz"}',
      '{"id":7,"nome":"Zz"}',
      '{"id":7,"rev":3}',
      '[]',
    ]) {
      expect(() => Registro.de(ruim), throwsFormatException, reason: ruim);
    }
  });

  test('a versão é uma só', () {
    final pubspec = File('pubspec.yaml').readAsStringSync();
    expect(pubspec, contains('\nversion: ${versao()}+'));
    expect(
      File('../Cargo.toml').readAsStringSync(),
      contains('\nversion = "${versao()}"'),
    );
  });

  test('as cores são as mesmas da tela web', () {
    final css = File('../web/src/css/temas.css').readAsStringSync();
    Map<String, int> doBloco(String inicio) {
      final bloco = css.split(inicio)[1].split('}').first;
      return {
        for (final m in RegExp(r'--([a-z0-9-]+): (.+);').allMatches(bloco))
          m[1]!: _lerCor(m[2]!),
      };
    }

    final noEscuro = doBloco('html[data-tema="escuro"] {');
    expect(escuro.valores, noEscuro);
    expect(claro.valores, {
      ...noEscuro,
      ...doBloco('html[data-tema="claro"] {'),
    });
  });

  test('cor só se escreve no tema, e todo fonte tem o aviso da licença', () {
    final fontes = [
      for (final pasta in ['lib', 'test', 'integration_test', 'ponte/src'])
        ...Directory(pasta).listSync(recursive: true).whereType<File>(),
    ].where((f) => RegExp(r'\.(dart|rs)$').hasMatch(f.path));
    expect(fontes.length, greaterThan(15));
    for (final f in fontes) {
      final texto = f.readAsStringSync();
      expect(
        texto,
        contains(
          '// This Source Code Form is subject to the terms of the Mozilla Public',
        ),
        reason: f.path,
      );
      if (f.path.startsWith('lib') && !f.path.endsWith('tema.dart')) {
        expect(
          texto,
          isNot(matches(RegExp(r'Color\(|Color\.from|\bColors\.'))),
          reason: f.path,
        );
      }
    }
  });
}

bool existe(String id) => chave(id).evaluate().isNotEmpty;

final _estragado = 'isto não é um banco' * 500;

/// Uma pasta com um banco já usado, para abrir o aplicativo como ele abre no aparelho.
class _Abertura {
  _Abertura._(this.t, this.pasta);

  static Future<_Abertura> nova(WidgetTester t) async {
    late _Abertura a;
    await t.runAsync(() async {
      a = _Abertura._(t, await Directory.systemTemp.createTemp('mockcf'));
      await (await Nucleo.abrir(pasta: a.pasta.path)).fechar();
      Directory('${a.pasta.path}/copias').createSync();
    });
    addTearDown(() async {
      await t.pumpWidget(const SizedBox());
      await t.runAsync(() async {
        // o banco ainda se fecha por trás
        for (var i = 0; a.pasta.existsSync(); i++) {
          try {
            a.pasta.deleteSync(recursive: true);
          } on FileSystemException {
            if (i == 100) rethrow;
            await Future<void>.delayed(const Duration(milliseconds: 50));
          }
        }
      });
    });
    return a;
  }

  final WidgetTester t;
  final Directory pasta;
  var _minutos = 0;

  File arquivo(String nome) => File('${pasta.path}/$nome');

  /// Cria um contato e guarda uma cópia do banco como a daquele dia.
  Future<void> copiar(String dia, String nome) => t.runAsync(() async {
    final n = await Nucleo.abrir(pasta: pasta.path);
    await n.salvar(cadastro: 'contatos', corpo: contatoNovo(nome));
    await n.fechar();
    final copia = arquivo('mockcf.db')
        .copySync('${pasta.path}/copias/mockcf-$dia.db');
    copia.setLastModifiedSync(
      DateTime.parse('$dia 10:00').add(Duration(minutes: _minutos++)),
    );
    // a do dia de verdade, que sai ao abrir, não entra nesta prova
    for (final f in Directory('${pasta.path}/copias').listSync()) {
      if (!f.path.contains('mockcf-2026-01-')) f.deleteSync();
    }
  });

  Future<void> estragar(String nome) =>
      t.runAsync(() => arquivo(nome).writeAsString(_estragado));

  Future<void> abrir() =>
      t.pumpWidget(Aplicativo(pasta: () async => pasta.path));

  Future<void> ate(bool Function() pronto) async {
    for (var i = 0; i < 1000 && !pronto(); i++) {
      await t.runAsync(
        () => Future<void>.delayed(const Duration(milliseconds: 10)),
      );
      await t.pump(const Duration(milliseconds: 40));
    }
    expect(pronto(), isTrue);
  }

  /// Quantos contatos casam, vistos por outra porta.
  Future<int> quantos(String q) async {
    late int total;
    await t.runAsync(() async {
      final n = await Nucleo.abrir(pasta: pasta.path);
      final l = await n.listar(
        cadastro: 'contatos',
        filtro: Filtro(q: q, soAtivos: false),
        pagina: 1,
      );
      total = l.total;
      await n.fechar();
    });
    return total;
  }
}

/// `#rrggbb` ou `rgb(r g b / a%)` em `0xAARRGGBB`.
int _lerCor(String css) {
  if (css.startsWith('#')) {
    return 0xff000000 | int.parse(css.substring(1), radix: 16);
  }
  final n = [for (final m in RegExp(r'\d+').allMatches(css)) int.parse(m[0]!)];
  return (n[3] * 2.55).round() << 24 | n[0] << 16 | n[1] << 8 | n[2];
}
