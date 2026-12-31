// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

import 'package:flutter/services.dart';
import 'package:material_ui/material_ui.dart';

/// As cores, num lugar só. São as mesmas de `web/src/css/temas.css`, e um teste confere. Três papéis que não se misturam:
/// `marca` é quem é (o selo e a seleção do menu), `acento` é o que se toca, e `ok`, `alerta` e `ruim` são estado.
class Cores extends ThemeExtension<Cores> {
  const Cores(this.brilho, this.valores);

  final Brightness brilho;

  /// O nome no arquivo de temas e a cor em `0xAARRGGBB`.
  final Map<String, int> valores;

  static Cores de(BuildContext contexto) =>
      Theme.of(contexto).extension<Cores>()!;

  Color get fundo => _cor('fundo');
  Color get fundoTela => _cor('fundo-tela');
  Color get superficie => _cor('superficie');
  Color get superficie2 => _cor('superficie-2');
  Color get borda => _cor('borda');
  Color get bordaCampo => _cor('borda-campo');
  Color get texto => _cor('texto');
  Color get textoFraco => _cor('texto-fraco');
  Color get marca => _cor('marca');
  Color get sobreMarca => _cor('sobre-marca');
  Color get acento => _cor('acento');
  Color get sobreAcento => _cor('sobre-acento');
  Color get acentoTexto => _cor('acento-texto');
  Color get acentoFundo => _cor('acento-fundo');
  Color get marcaTexto => _cor('marca-texto');
  Color get marcaFundo => _cor('marca-fundo');
  Color get ok => _cor('ok');
  Color get okTexto => _cor('ok-texto');
  Color get okFundo => _cor('ok-fundo');
  Color get alertaTexto => _cor('alerta-texto');
  Color get alertaFundo => _cor('alerta-fundo');
  Color get ruim => _cor('ruim');
  Color get ruimTexto => _cor('ruim-texto');
  Color get ruimFundo => _cor('ruim-fundo');

  Color _cor(String nome) => Color(valores[nome]!);

  /// O texto e o fundo de uma etiqueta. A cor guardada é um papel: quem decide o tom é o tema.
  (Color, Color) etiqueta(String papel) => switch (papel) {
    'marca' => (marcaTexto, marcaFundo),
    'ok' => (okTexto, okFundo),
    'alerta' => (alertaTexto, alertaFundo),
    'ruim' => (ruimTexto, ruimFundo),
    _ => (acentoTexto, acentoFundo),
  };

  @override
  Cores copyWith() => this;

  @override
  Cores lerp(Cores? outra, double t) => t < 0.5 || outra == null ? this : outra;
}

const escuro = Cores(Brightness.dark, {
  'fundo': 0xff000000,
  'fundo-tela': 0xff0b0b0d,
  'superficie': 0xff101012,
  'superficie-2': 0xff1a1a1e,
  'borda': 0x1affffff,
  'borda-campo': 0x61ffffff,
  'texto': 0xfff5f5f5,
  'texto-fraco': 0xffa3a3a7,
  'marca': 0xfff6821f,
  'sobre-marca': 0xff1d1206,
  'acento': 0xff0d6fdc,
  'sobre-acento': 0xffffffff,
  'acento-texto': 0xff66a9f5,
  'acento-fundo': 0x290d74e7,
  'marca-texto': 0xffff9a4d,
  'marca-fundo': 0x24f6821f,
  'ok': 0xff15803d,
  'ok-texto': 0xff4ade80,
  'ok-fundo': 0x2122c55e,
  'alerta-texto': 0xfffbbf24,
  'alerta-fundo': 0x21f59e0b,
  'ruim': 0xffc62828,
  'ruim-texto': 0xfff87171,
  'ruim-fundo': 0x21ef4444,
});

const claro = Cores(Brightness.light, {
  'fundo': 0xffffffff,
  'fundo-tela': 0xfff7f7f8,
  'superficie': 0xffffffff,
  'superficie-2': 0xffefeff1,
  'borda': 0xffe4e4e7,
  'borda-campo': 0xff85858b,
  'texto': 0xff1d1d1f,
  'texto-fraco': 0xff5f5f64,
  'marca': 0xfff6821f,
  'sobre-marca': 0xff1d1206,
  'acento': 0xff0b62c4,
  'sobre-acento': 0xffffffff,
  'acento-texto': 0xff0b62c4,
  'acento-fundo': 0x170b62c4,
  'marca-texto': 0xffa84a00,
  'marca-fundo': 0x21f6821f,
  'ok': 0xff15803d,
  'ok-texto': 0xff166534,
  'ok-fundo': 0x1a15803d,
  'alerta-texto': 0xff92400e,
  'alerta-fundo': 0x1ab45309,
  'ruim': 0xffb91c1c,
  'ruim-texto': 0xffb91c1c,
  'ruim-fundo': 0x17b91c1c,
});

/// As barras do aparelho (a hora e os botões de voltar) acompanham o tema do aplicativo, não o do sistema.
SystemUiOverlayStyle barrasDoSistema(Cores c) {
  final icones = c.brilho == Brightness.dark
      ? Brightness.light
      : Brightness.dark;
  return SystemUiOverlayStyle(
    statusBarColor: Colors.transparent,
    statusBarIconBrightness: icones,
    systemNavigationBarColor: Colors.transparent,
    systemNavigationBarIconBrightness: icones,
    systemNavigationBarContrastEnforced: false,
  );
}

ThemeData temaDe(Cores c) {
  final canto = BorderRadius.circular(8);
  OutlineInputBorder contorno(Color cor, [double largura = 1]) =>
      OutlineInputBorder(
        borderRadius: canto,
        borderSide: BorderSide(color: cor, width: largura),
      );
  final forma = RoundedRectangleBorder(borderRadius: canto);
  final base = ThemeData(
    brightness: c.brilho,
    colorScheme: ColorScheme(
      brightness: c.brilho,
      primary: c.acento,
      onPrimary: c.sobreAcento,
      secondary: c.acento,
      onSecondary: c.sobreAcento,
      secondaryContainer: c.superficie2,
      onSecondaryContainer: c.texto,
      error: c.ruimTexto,
      onError: c.superficie,
      surface: c.superficie,
      onSurface: c.texto,
      onSurfaceVariant: c.textoFraco,
      surfaceContainerLowest: c.fundo,
      surfaceContainerLow: c.superficie,
      surfaceContainer: c.superficie,
      surfaceContainerHigh: c.superficie,
      surfaceContainerHighest: c.superficie2,
      surfaceTint: Colors.transparent,
      outline: c.bordaCampo,
      outlineVariant: c.borda,
      inverseSurface: c.texto,
      onInverseSurface: c.fundoTela,
    ),
    extensions: [c],
  );
  return base.copyWith(
    scaffoldBackgroundColor: c.fundoTela,
    dividerTheme: DividerThemeData(color: c.borda, space: 1, thickness: 1),
    appBarTheme: AppBarThemeData(
      backgroundColor: c.fundo,
      foregroundColor: c.texto,
      elevation: 0,
      scrolledUnderElevation: 0,
      shape: Border(bottom: BorderSide(color: c.borda)),
      systemOverlayStyle: barrasDoSistema(c),
    ),
    inputDecorationTheme: InputDecorationThemeData(
      border: contorno(c.bordaCampo),
      enabledBorder: contorno(c.bordaCampo),
      disabledBorder: contorno(c.borda),
      focusedBorder: contorno(c.acentoTexto, 2),
      errorBorder: contorno(c.ruimTexto),
      focusedErrorBorder: contorno(c.ruimTexto, 2),
      labelStyle: TextStyle(color: c.textoFraco),
      hintStyle: TextStyle(color: c.textoFraco),
      helperMaxLines: 3,
      errorMaxLines: 3,
    ),
    textSelectionTheme: TextSelectionThemeData(
      cursorColor: c.acentoTexto,
      selectionHandleColor: c.acentoTexto,
      selectionColor: c.acentoTexto.withValues(alpha: 0.35),
    ),
    filledButtonTheme: FilledButtonThemeData(
      style: FilledButton.styleFrom(
        shape: forma,
        minimumSize: const Size(48, 48),
      ),
    ),
    outlinedButtonTheme: OutlinedButtonThemeData(
      style: OutlinedButton.styleFrom(
        shape: forma,
        minimumSize: const Size(48, 48),
        foregroundColor: c.texto,
        side: BorderSide(color: c.bordaCampo),
      ),
    ),
    textButtonTheme: TextButtonThemeData(
      style: TextButton.styleFrom(
        shape: forma,
        minimumSize: const Size(48, 48),
        foregroundColor: c.acentoTexto,
      ),
    ),
    floatingActionButtonTheme: FloatingActionButtonThemeData(
      backgroundColor: c.acento,
      foregroundColor: c.sobreAcento,
    ),
    chipTheme: base.chipTheme.copyWith(
      backgroundColor: c.superficie,
      selectedColor: c.acentoFundo,
      side: BorderSide(color: c.bordaCampo),
      shape: forma,
      labelStyle: TextStyle(color: c.texto),
      checkmarkColor: c.acentoTexto,
    ),
    dialogTheme: DialogThemeData(
      backgroundColor: c.superficie,
      shape: RoundedRectangleBorder(
        borderRadius: BorderRadius.circular(12),
        side: BorderSide(color: c.borda),
      ),
    ),
    bottomSheetTheme: BottomSheetThemeData(
      backgroundColor: c.superficie,
      modalBackgroundColor: c.superficie,
    ),
    drawerTheme: DrawerThemeData(
      backgroundColor: c.fundo,
      shape: const RoundedRectangleBorder(),
      width: 280,
    ),
    popupMenuTheme: PopupMenuThemeData(
      color: c.superficie,
      shape: RoundedRectangleBorder(
        borderRadius: canto,
        side: BorderSide(color: c.borda),
      ),
    ),
    snackBarTheme: const SnackBarThemeData(behavior: SnackBarBehavior.floating),
  );
}
