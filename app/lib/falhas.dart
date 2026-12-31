// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

import 'package:flutter/foundation.dart';

import 'ponte/api.dart';
import 'registro.dart';

/// O texto que pode ir para a tela. O detalhe vai para o registro do aparelho, nunca para a pessoa.
String textoDoErro(Object erro) {
  if (erro is Falha) {
    if (erro.detalhe case final detalhe?) debugPrint('mockcf: $detalhe');
    return erro.mensagem;
  }
  debugPrint('mockcf: $erro');
  return 'Algo deu errado nesta tela. Tente de novo.';
}

/// A chave do pedido já criou um registro que não é o desta tela: criar outro é decisão da pessoa, com chave nova.
bool chaveGasta(String codigo) =>
    codigo == 'chave_usada' || codigo == 'chave_excluida';

/// Exclui e devolve o recado. Quem já não existe está excluído: a primeira resposta se perdeu.
Future<String> excluirRegistro(
  Nucleo nucleo,
  String cadastro,
  Registro r,
) async {
  try {
    await nucleo.excluir(cadastro: cadastro, id: r.id, rev: r.rev);
    return 'Excluído: ${r.nome}.';
  } catch (e) {
    if (codigoDoErro(e) != 'nao_encontrado') rethrow;
    return 'Já estava excluído: ${r.nome}.';
  }
}

/// O código estável da recusa. Vazio: não veio do núcleo.
String codigoDoErro(Object erro) => erro is Falha ? erro.codigo : '';
