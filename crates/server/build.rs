// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! A tela entra no executavel na compilacao. Sem este aviso, montar a tela depois de compilar nao recompilaria nada.

fn main() {
    println!("cargo:rerun-if-changed=../../web/dist");
}
