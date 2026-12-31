// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

import 'dart:io';
import 'dart:ui';

import 'package:flutter/services.dart';
import 'package:flutter_rust_bridge/flutter_rust_bridge_for_generated.dart'
    show ExternalLibrary;
import 'package:material_ui/material_ui.dart';

import 'aplicativo.dart';
import 'falhas.dart';
import 'ponte/frb_generated.dart';

/// Abre a biblioteca do núcleo e pergunta ao sistema qual é a pasta reservada a este aplicativo.
Future<String> preparar() async {
  // "Tentar de novo" passa aqui outra vez, e a biblioteca só abre uma
  if (!RustLib.instance.initialized) {
    await RustLib.init(
      externalLibrary: ExternalLibrary.open('libmockcf_ponte.so'),
    );
  }
  final pasta = await const MethodChannel('mockcf')
      .invokeMethod<String>('pasta');
  return (await Directory(pasta!).create(recursive: true)).path;
}

/// O que nenhuma tela tratou ainda aparece para a pessoa, em vez de sumir no registro.
bool aoFalhar(Object erro, StackTrace pilha) {
  // antes de saber se há tela: é ele que escreve o erro no registro
  final texto = textoDoErro(erro);
  debugPrintStack(stackTrace: pilha);
  recados.currentState?.showSnackBar(SnackBar(content: Text(texto)));
  return true;
}

/// O que falha de uma vez, num toque ou ao desenhar, chega por outro caminho.
void aoFalharNaTela(FlutterErrorDetails d) {
  FlutterError.presentError(d);
  if (d.silent) return;
  // pode ter sido no meio de um desenho, quando a tela ainda não aceita um recado
  WidgetsBinding.instance
    ..addPostFrameCallback((_) {
      recados.currentState
        ?..hideCurrentSnackBar()
        ..showSnackBar(SnackBar(content: Text(textoDoErro(d.exception))));
    })
    ..scheduleFrame();
}

void main() {
  WidgetsFlutterBinding.ensureInitialized();
  PlatformDispatcher.instance.onError = aoFalhar;
  FlutterError.onError = aoFalharNaTela;
  runApp(const Aplicativo(pasta: preparar));
}
