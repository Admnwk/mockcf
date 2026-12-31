// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

import 'package:flutter/foundation.dart';

import 'ponte/api.dart';

/// O texto que pode ir para a tela. O detalhe vai para o registro do aparelho, nunca para a pessoa.
String textoDoErro(Object erro) {
  if (erro is Falha) {
    if (erro.detalhe case final detalhe?) debugPrint('mockcf: $detalhe');
    return erro.mensagem;
  }
  debugPrint('mockcf: $erro');
  return 'Algo deu errado nesta tela. Tente de novo.';
}

/// O código estável da recusa. Vazio: não veio do núcleo.
String codigoDoErro(Object erro) => erro is Falha ? erro.codigo : '';
