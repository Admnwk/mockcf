// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// As jornadas no aparelho de verdade, com a biblioteca que vai no pacote:
//   flutter test integration_test --device-id APARELHO

import 'package:flutter_rust_bridge/flutter_rust_bridge_for_generated.dart'
    show ExternalLibrary;
import 'package:flutter_test/flutter_test.dart';
import 'package:integration_test/integration_test.dart';
import 'package:mockcf/ponte/frb_generated.dart';

import '../test/jornadas.dart';

void main() {
  IntegrationTestWidgetsFlutterBinding.ensureInitialized();
  setUpAll(
    () => RustLib.init(
      externalLibrary: ExternalLibrary.open('libmockcf_ponte.so'),
    ),
  );
  jornadas();
}
