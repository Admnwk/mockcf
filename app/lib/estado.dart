// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

import 'package:flutter/widgets.dart';

import 'ponte/api.dart';
import 'preferencias.dart';

/// O que toda tela usa: o núcleo aberto, a descrição dos cadastros e os parâmetros.
class Estado extends ChangeNotifier {
  Estado._(this.nucleo, this.preferencias, this._parametros);

  static Future<Estado> abrir(String pasta) async =>
      com(await Nucleo.abrir(pasta: pasta), pasta);

  /// Sem os parâmetros não há estado, e ninguém mais fecharia o banco: "Tentar de novo" abriria outro por cima.
  static Future<Estado> com(Nucleo nucleo, String pasta) async {
    try {
      return Estado._(nucleo, Preferencias(pasta), await nucleo.parametros());
    } catch (_) {
      await nucleo.fechar();
      rethrow;
    }
  }

  static Estado de(BuildContext contexto) =>
      contexto.dependOnInheritedWidgetOfExactType<EscopoDoEstado>()!.notifier!;

  final Nucleo nucleo;
  final Preferencias preferencias;
  final List<Cadastro> dicionario = cadastros();
  List<Parametro> _parametros;

  List<Parametro> get parametros => _parametros;
  set parametros(List<Parametro> lista) {
    _parametros = lista;
    notifyListeners();
  }

  Cadastro cadastro(String nome) =>
      dicionario.firstWhere((c) => c.nome == nome);

  String get empresa => _valor('empresa_nome');
  bool get mascara => _valor('mascara_telefone') == 'sim';
  bool get temaEscuro =>
      preferencias.temaEscuro ?? _valor('tema_padrao') == 'escuro';

  Future<void> alternarTema() {
    final gravou = preferencias.guardarTema(escuro: !temaEscuro);
    notifyListeners();
    return gravou;
  }

  String _valor(String chave) =>
      _parametros.firstWhere((p) => p.chave == chave).valor;
}

class EscopoDoEstado extends InheritedNotifier<Estado> {
  const EscopoDoEstado({
    required Estado estado,
    required super.child,
    super.key,
  }) : super(notifier: estado);

  /// O estado sem refazer a tela quando ele muda: para usar fora do `build`.
  static Estado sem(BuildContext contexto) =>
      contexto.getInheritedWidgetOfExactType<EscopoDoEstado>()!.notifier!;
}
