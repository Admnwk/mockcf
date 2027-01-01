import { Dark } from "quasar";
import { computed, reactive, ref } from "vue";
import { pedir, textoDoErro, type Cadastro, type Parametro } from "@/api/cliente";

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

/** As cores que uma etiqueta pode ter, na ordem de mostrar. A primeira é a de quem não escolheu. */
export const cores = computed(() => dados.cadastros.flatMap((c) => c.campos.filter((x) => x.tipo === "cor").flatMap((x) => x.opcoes)));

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

/** Vale só a leitura mais nova, e nenhuma desfaz a gravação que veio depois dela. */
let vez = 0;

/** Por que a última releitura não veio. Vazio: os parâmetros estão em dia. */
export const falhaDosParametros = ref("");

/** Outra aba, ou outro programa no mesmo banco, pode ter mudado os parâmetros: cada tela que abre os lê de novo. */
export async function relerParametros(): Promise<void> {
  const minha = ++vez;
  try {
    const lista = await pedir<Parametro[]>("GET", "/parametros");
    if (minha === vez) trocarParametros(lista);
  } catch (e) {
    // seguem valendo os de antes. Quem os mostra é a tela de Parâmetros, e é ela que diz que não vieram
    if (minha === vez) falhaDosParametros.value = textoDoErro(e);
  }
}

export function trocarParametros(lista: Parametro[]): void {
  vez++;
  falhaDosParametros.value = "";
  dados.parametros = lista;
  aplicarTema();
}

const escolhido = ref(guardado(CHAVE_TEMA));
export const tema = computed<"claro" | "escuro">(() => {
  const t = escolhido.value ?? valor("tema_padrao");
  return t === "claro" ? "claro" : "escuro";
});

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
