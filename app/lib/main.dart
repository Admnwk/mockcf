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
  await RustLib.init(
    externalLibrary: ExternalLibrary.open('libmockcf_ponte.so'),
  );
  final pasta = await const MethodChannel('mockcf')
      .invokeMethod<String>('pasta');
  return (await Directory(pasta!).create(recursive: true)).path;
}

void main() {
  WidgetsFlutterBinding.ensureInitialized();
  // o que nenhuma tela tratou ainda aparece para a pessoa, em vez de sumir no registro
  PlatformDispatcher.instance.onError = (erro, pilha) {
    debugPrintStack(stackTrace: pilha);
    recados.currentState?.showSnackBar(
      SnackBar(content: Text(textoDoErro(erro))),
    );
    return true;
  };
  runApp(const Aplicativo(pasta: preparar));
}
