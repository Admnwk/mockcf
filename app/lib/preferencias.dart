// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

import 'dart:convert';
import 'dart:io';

import 'package:flutter/foundation.dart';

/// O que se escolheu neste aparelho: por enquanto, só o tema. Mora num arquivo ao lado do banco. Não é parâmetro do sistema:
/// esse vale para todos.
class Preferencias {
  Preferencias(String pasta) : _arquivo = File('$pasta/aparelho.json') {
    try {
      if (!_arquivo.existsSync()) return;
      if (jsonDecode(_arquivo.readAsStringSync()) case {
        'tema_escuro': final bool escuro,
      }) {
        temaEscuro = escuro;
      }
    } on Exception catch (e) {
      // arquivo que não se entende vale como nenhuma escolha
      debugPrint('mockcf: não li o aparelho.json: $e');
    }
  }

  final File _arquivo;

  /// Vazio: ainda não escolheu, vale o parâmetro `tema_padrao`.
  bool? temaEscuro;

  /// O arquivo novo só toma o lugar do outro depois de inteiro: disco cheio ou queda no meio não apagam a escolha de antes.
  Future<void> guardarTema({required bool escuro}) async {
    temaEscuro = escuro;
    File('${_arquivo.path}.parte')
      ..writeAsStringSync(jsonEncode({'tema_escuro': escuro}), flush: true)
      ..renameSync(_arquivo.path);
  }
}
