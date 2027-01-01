import type { components } from "./tipos";

type Esquemas = components["schemas"];
export type Cadastro = Esquemas["Cadastro"];
export type Campo = Esquemas["Campo"];
export type Cep = Esquemas["Cep"];
export type Cor = Esquemas["Cor"];
export type Parametro = Esquemas["Parametro"];
export type Mudanca = Esquemas["Mudanca"];
export type Resumo = Esquemas["Resumo"];
export type Saude = Esquemas["Saude"];
export type Vizinhos = Esquemas["Vizinhos"];
export type Categoria = Esquemas["Categoria"];

/** Um registro de qualquer cadastro. Os campos vêm descritos no dicionário. */
export type Registro = { id: number; rev: number; nome: string } & Record<string, unknown>;
export type Lista = { itens: Registro[]; total: number; pagina: number; por_pagina: number; paginas: number };

export type Consulta = Record<string, string | number | boolean | null | undefined>;

/** Recusa ou falha, já com o texto que pode ir para a tela. */
export class ErroApi extends Error {
  constructor(
    readonly codigo: string,
    mensagem: string,
    readonly campo: string | null = null,
    readonly id: string | null = null,
  ) {
    super(mensagem);
    this.name = "ErroApi";
  }

  /** O texto para a pessoa. O número do pedido só acompanha a falha do servidor, que é a que tem o que procurar. */
  get texto(): string {
    return this.codigo === "erro_interno" && this.id ? `${this.message} (nº ${this.id})` : this.message;
  }
}

export function textoDoErro(e: unknown): string {
  return e instanceof ErroApi ? e.texto : "Algo deu errado nesta tela. Recarregue e tente de novo.";
}

export function foiCancelado(e: unknown): boolean {
  return e instanceof DOMException && e.name === "AbortError";
}

/** A chave do pedido já criou um registro que não é o desta tela: criar outro é decisão da pessoa, com chave nova. */
export function chaveGasta(codigo: string): boolean {
  return codigo === "chave_usada" || codigo === "chave_excluida";
}

function endereco(caminho: string, consulta: Consulta): string {
  const p = new URLSearchParams();
  for (const [nome, valor] of Object.entries(consulta)) {
    if (valor !== null && valor !== undefined && valor !== "" && valor !== false) p.set(nome, String(valor));
  }
  const texto = p.toString();
  return `/api/v1${caminho}${texto ? `?${texto}` : ""}`;
}

/** Quanto a tela espera a resposta. O pedido mais lento leva poucos segundos: passou disto, o programa travou. */
export const ESPERA_MS = 20_000;
/** O relatório de um cadastro enorme leva mais, e espera a vez de quem pediu antes. */
export const ESPERA_DO_ARQUIVO_MS = 120_000;

type Metodo = "GET" | "POST" | "PUT" | "DELETE";
type Opcoes = { consulta?: Consulta; corpo?: unknown; sinal?: AbortSignal };

export function pedir<T>(metodo: Metodo, caminho: string, opcoes: Opcoes = {}): Promise<T> {
  return esperar(metodo, caminho, opcoes, ESPERA_MS, (r) => r.json() as Promise<T>);
}

/** Um arquivo inteiro, como o relatório em PDF. */
export function baixar(caminho: string, opcoes: Opcoes = {}): Promise<Blob> {
  return esperar("GET", caminho, opcoes, ESPERA_DO_ARQUIVO_MS, (r) => r.blob());
}

type Leitor<T> = (resposta: Response) => Promise<T>;

async function esperar<T>(metodo: Metodo, caminho: string, opcoes: Opcoes, ms: number, ler: Leitor<T>): Promise<T> {
  const demora = new AbortController();
  const relogio = setTimeout(() => demora.abort(), ms);
  const sinal = opcoes.sinal ? AbortSignal.any([opcoes.sinal, demora.signal]) : demora.signal;
  try {
    return await enviar(metodo, caminho, opcoes, sinal, ler);
  } catch (e) {
    if (!foiCancelado(e) || opcoes.sinal?.aborted) throw e;
    throw new ErroApi(
      "sem_resposta",
      metodo === "GET"
        ? "O programa demorou demais para responder. Tente de novo."
        : "O programa não respondeu, e não dá para saber se gravou. Faça de novo: repetir não duplica nada.",
    );
  } finally {
    clearTimeout(relogio);
  }
}

async function enviar<T>(metodo: Metodo, caminho: string, opcoes: Opcoes, sinal: AbortSignal, ler: Leitor<T>): Promise<T> {
  let resposta: Response;
  try {
    resposta = await fetch(endereco(caminho, opcoes.consulta ?? {}), {
      method: metodo,
      headers: opcoes.corpo === undefined ? {} : { "content-type": "application/json" },
      body: opcoes.corpo === undefined ? undefined : JSON.stringify(opcoes.corpo),
      signal: sinal,
    });
  } catch (e) {
    if (foiCancelado(e)) throw e;
    throw new ErroApi("sem_conexao", "Sem resposta do programa. Veja se ele ainda está aberto.");
  }
  if (resposta.status === 204) return undefined as T;
  const ilegivel = (e: unknown): never => {
    if (foiCancelado(e)) throw e;
    throw new ErroApi("resposta_ilegivel", "O programa respondeu algo que esta tela não entende.");
  };
  if (resposta.ok) return ler(resposta).catch(ilegivel);
  const corpo: unknown = await resposta.json().catch(ilegivel);
  const erro = (corpo as Partial<Esquemas["Envelope"]>).erro;
  if (!erro) throw new ErroApi("resposta_ilegivel", "O programa respondeu algo que esta tela não entende.");
  throw new ErroApi(erro.codigo, erro.mensagem, erro.campo ?? null, erro.id);
}

/** Exclui e devolve o recado. Quem já não existe está excluído: a primeira resposta se perdeu, ou outra pessoa excluiu antes. */
export async function excluirRegistro(cadastro: string, r: Registro): Promise<string> {
  try {
    await pedir("DELETE", `/${cadastro}/${r.id}`, { consulta: { rev: r.rev } });
    return `Excluído: ${r.nome}.`;
  } catch (e) {
    if (e instanceof ErroApi && e.codigo === "nao_encontrado") return `Já estava excluído: ${r.nome}.`;
    throw e;
  }
}
