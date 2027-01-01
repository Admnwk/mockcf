// Regras puras da tela: sem rede e sem componente. Testadas em `testes/regras.test.ts`.
import type { LocationQuery, LocationQueryRaw } from "vue-router";

export function soDigitos(s: string): string {
  return s.replace(/\D/g, "");
}

export function formatarTelefone(digitos: string): string {
  const d = soDigitos(digitos);
  if (d.length !== 10 && d.length !== 11) return digitos;
  const meio = d.length - 4;
  return `(${d.slice(0, 2)}) ${d.slice(2, meio)}-${d.slice(meio)}`;
}

export function formatarCep(digitos: string): string {
  const d = soDigitos(digitos);
  return d.length === 8 ? `${d.slice(0, 5)}-${d.slice(5)}` : digitos;
}

const INVISIVEL =
  /[\u00ad\u034f\u061c\u115f\u1160\u180e\u200b\u200e\u200f\u202a-\u202e\u2060-\u206f\u2800\u3164\ufeff\uffa0\ufff9-\ufffb]/g;
/** O que junta emoji ou separa letras. Solta: sem letra antes para juntar. */
const JUNCAO = /[\u200c\u200d\ufe00-\ufe0f\u{e0000}-\u{e0fff}]/gu;
const JUNCAO_SOLTA = /(^|\s)[\u200c\u200d\ufe00-\ufe0f\u{e0000}-\u{e0fff}]+/gu;

/** O texto como o programa o grava: sem invisível, sem espaço nas pontas nem repetido. Os casos são os de `contrato/regras.json`. */
export function limpo(s: string): string {
  const visivel = s.replace(INVISIVEL, "").normalize("NFC").replace(/\p{Cc}/gu, " ");
  return visivel.replace(JUNCAO_SOLTA, "$1").replace(/\s+/g, " ").trim();
}

/** Os dígitos, se o texto só tem número e pontuação de telefone ou CEP. O invisível que veio na colagem não conta. */
function soNumero(s: string): string {
  const visivel = limpo(s).replace(JUNCAO, "");
  return /^[\d ()\-.+/]+$/.test(visivel) ? soDigitos(visivel) : "";
}

/** Os dígitos, se o texto é um telefone inteiro. Com qualquer outra coisa junto ("ramal 2"), não adivinha: `null`. */
export function telefoneInteiro(s: string): string | null {
  // o celular copia com o código do Brasil: o 55 sai quando sobram DDD e número
  const d = soNumero(s).replace(/^55(?=\d{10,11}$)/, "");
  return /^[1-9]{2}\d{8,9}$/.test(d) ? d : null;
}

/** Os 8 dígitos, se o texto é um CEP inteiro e nada mais. */
export function cepInteiro(s: string): string | null {
  const d = soNumero(s);
  return d.length === 8 ? d : null;
}

/** O recado de quem passou do limite do campo. Cortar calado o que foi colado perderia o fim sem ninguém ver. */
export function passou(s: string, maximo: number | null | undefined): string {
  const letras = [...limpo(s)].length;
  return maximo && letras > maximo ? `Este campo pode ter até ${maximo} letras, e aqui há ${letras}.` : "";
}

/** No que deu o nome escrito num campo de relação. `superado`: a pessoa fez outra coisa no campo antes da resposta. */
export type Acerto = "achado" | "nao_achado" | "superado";

const PARTES_DO_ENDERECO = ["logradouro", "bairro", "cidade", "uf"] as const;
export type Endereco = Record<(typeof PARTES_DO_ENDERECO)[number], string>;

/**
 * O que o endereço achado pelo CEP escreve na ficha: só o campo vazio, ou o que ainda tem o que o CEP anterior pôs. O que a
 * pessoa digitou fica, e `ficou` diz que ele difere do achado.
 */
export function encaixarEndereco(
  ficha: Readonly<Record<string, unknown>>,
  posto: Partial<Endereco>,
  achado: Endereco,
): { muda: Partial<Endereco>; ficou: boolean } {
  const muda: Partial<Endereco> = {};
  let ficou = false;
  for (const nome of PARTES_DO_ENDERECO) {
    const atual = ficha[nome];
    if (typeof atual !== "string") continue;
    if (atual.trim() === "" || atual === posto[nome]) muda[nome] = achado[nome];
    else if (achado[nome] && atual !== achado[nome]) ficou = true;
  }
  return { muda, ficou };
}

/** O texto como o programa o compara: limpo, sem acento e em minúsculas. */
export function chaveBusca(s: string): string {
  const letras = limpo(s).normalize("NFD").replace(/\p{M}/gu, "").replace(JUNCAO, "").toLowerCase();
  return letras.replace(/\s+/g, " ").trim();
}

/** O que a pessoa está vendo na lista. Mora no endereço: recarregar ou voltar não perde nada. */
export interface Filtro {
  q: string;
  soAtivos: boolean;
  /** Filtros do dicionário, como `categoria_id`. */
  campos: Record<string, number>;
}

function numero(v: unknown): number | null {
  const n = typeof v === "string" && /^\d{1,15}$/.test(v) ? Number(v) : 0;
  return n > 0 ? n : null;
}

export function lerFiltro(query: LocationQuery, campos: readonly string[]): Filtro {
  const f: Filtro = { q: typeof query.q === "string" ? query.q : "", soAtivos: query.so_ativos === "true", campos: {} };
  for (const c of campos) {
    const n = numero(query[c]);
    if (n !== null) f.campos[c] = n;
  }
  return f;
}

export function lerNumero(query: LocationQuery, nome: string): number | null {
  return numero(query[nome]);
}

export function filtroNaConsulta(f: Filtro): LocationQueryRaw {
  const r: LocationQueryRaw = { ...f.campos };
  if (f.q.trim()) r.q = f.q.trim();
  if (f.soAtivos) r.so_ativos = "true";
  return r;
}

/** A linha que fica escolhida ao andar `passo` linhas, sem sair da lista. `-1`: lista vazia. */
export function andar(atual: number, passo: number, total: number): number {
  return total === 0 ? -1 : Math.min(total - 1, Math.max(0, atual + passo));
}

/** A primeira linha cujo nome começa com o que foi digitado, sem ligar para acento nem para espaço nas pontas. `-1`: nenhuma. */
export function linhaQueComeca(nomes: readonly string[], digitado: string): number {
  const alvo = chaveBusca(digitado);
  return alvo ? nomes.findIndex((n) => chaveBusca(n).startsWith(alvo)) : -1;
}

export function faixa(pagina: number, porPagina: number, itens: number): { de: number; ate: number } {
  return itens === 0 ? { de: 0, ate: 0 } : { de: (pagina - 1) * porPagina + 1, ate: (pagina - 1) * porPagina + itens };
}

/** O nome que acompanha o id de uma relação: `categoria_id` vem com `categoria_nome` e `categoria_cor`. */
export function parDaRelacao(campo: string, sufixo: "nome" | "cor"): string {
  return campo.replace(/_id$/, `_${sufixo}`);
}
