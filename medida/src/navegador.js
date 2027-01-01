// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// O que roda dentro da pagina que o medidor monta. `PEDIDO` vem antes, escrito por ele.

const { modulo, regras, voltas, aquecer } = PEDIDO;
const SEPARADOR = 0xff;

/** Um texto atras do outro, com um byte que texto nenhum tem entre eles. */
function juntar(textos) {
  return Uint8Array.from(textos.flatMap((t, i) => [...(i ? [SEPARADOR] : []), ...new TextEncoder().encode(t)]));
}

/** A regra de numero `regra`, pronta para rodar. Os dois modulos so' diferem em quem guarda os casos. */
function preparar(e, regra, textos) {
  const casos = juntar(textos);
  const espaco = Math.max(casos.length, 1);
  const onde = (e.entrada ? e.entrada(casos.length) : e.blood_alloc(espaco, 16)) >>> 0;
  if (!onde) throw new Error("sem memoria");
  new Uint8Array(e.memory.buffer, onde, casos.length).set(casos);
  const medir = e.entrada ? (v) => e.medir(regra, v) : (v) => e.medir(regra, onde, casos.length, v);
  return (v) => {
    const soma = BigInt.asUintN(64, medir(v));
    if (!soma) throw new Error(`a regra ${regra} nao rodou`);
    return soma;
  };
}

function cronometrar(e, [nome, textos], regra) {
  const medir = preparar(e, regra, textos);
  // o navegador comeca com uma versao rapida de montar e a troca pela boa enquanto o codigo roda, entre uma chamada e outra
  const poucas = Math.ceil(voltas / 500);
  for (const ate = performance.now() + aquecer; performance.now() < ate; ) medir(poucas);
  const inicio = performance.now();
  const soma = medir(voltas);
  const gasto = performance.now() - inicio;
  return `${nome} ${voltas * (textos.length || 1000)} ${Math.round(gasto * 1e6)} ${soma}`;
}

const saida = document.getElementById("saida");
try {
  const pronto = new WebAssembly.Module(Uint8Array.from(atob(modulo), (c) => c.charCodeAt(0)));
  if (WebAssembly.Module.imports(pronto).length) throw new Error("o modulo pede funcao de fora");
  if (WebAssembly.Module.customSections(pronto, "name").length) throw new Error("o modulo traz o nome das funcoes, que so' ocupa espaco");
  const e = new WebAssembly.Instance(pronto).exports;
  e.__wasm_call_ctors?.();
  saida.textContent = regras.map((r, i) => cronometrar(e, r, i)).join("\n");
} catch (erro) {
  saida.textContent = `ERRO ${erro}`;
}
