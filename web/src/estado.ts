import { Dark } from "quasar";
import { computed, reactive, readonly, ref } from "vue";
import { pedir, type Cadastro, type Parametro } from "@/api/cliente";

const CHAVE_TEMA = "mockcf.tema";

const dados = reactive({ cadastros: [] as Cadastro[], parametros: [] as Parametro[] });
const carga = ref<Promise<void> | null>(null);

export const parametros = computed<readonly Parametro[]>(() => dados.parametros);
export const empresa = computed(() => valor("empresa_nome"));
export const mascaraTelefone = computed(() => valor("mascara_telefone") === "sim");
export const porPagina = computed(() => Number(valor("por_pagina")));

function valor(chave: string): string {
  return dados.parametros.find((p) => p.chave === chave)?.valor ?? "";
}

export function cadastro(nome: string): Cadastro | undefined {
  return dados.cadastros.find((c) => c.nome === nome);
}

/** Lê uma vez o que toda tela usa. Se falhar, a próxima chamada tenta de novo. */
export function carregar(): Promise<void> {
  carga.value ??= Promise.all([pedir<Cadastro[]>("GET", "/dicionario"), pedir<Parametro[]>("GET", "/parametros")])
    .then(([cadastros, lista]) => {
      dados.cadastros = cadastros;
      trocarParametros(lista);
    })
    .catch((e: unknown) => {
      carga.value = null;
      throw e;
    });
  return carga.value;
}

export function trocarParametros(lista: Parametro[]): void {
  dados.parametros = lista;
  aplicarTema();
}

const escolhido = ref(guardado(CHAVE_TEMA));
export const tema = computed<"claro" | "escuro">(() => {
  const t = escolhido.value ?? valor("tema_padrao");
  return t === "claro" ? "claro" : "escuro";
});
export const temaEscolhido = readonly(escolhido);

function aplicarTema(): void {
  document.documentElement.dataset.tema = tema.value;
  Dark.set(tema.value === "escuro");
}

export function alternarTema(): void {
  escolhido.value = tema.value === "claro" ? "escuro" : "claro";
  guardar(CHAVE_TEMA, escolhido.value);
  aplicarTema();
}

/** O navegador pode negar o armazenamento; a tela funciona igual, só não lembra a escolha. */
export function guardado(chave: string): string | null {
  try {
    return localStorage.getItem(chave);
  } catch {
    return null;
  }
}

export function guardar(chave: string, v: string): void {
  try {
    localStorage.setItem(chave, v);
  } catch {
    console.warn("o navegador não deixou guardar a preferência");
  }
}
