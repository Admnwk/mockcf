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

function endereco(caminho: string, consulta: Consulta): string {
  const p = new URLSearchParams();
  for (const [nome, valor] of Object.entries(consulta)) {
    if (valor !== null && valor !== undefined && valor !== "" && valor !== false) p.set(nome, String(valor));
  }
  const texto = p.toString();
  return `/api/v1${caminho}${texto ? `?${texto}` : ""}`;
}

export async function pedir<T>(
  metodo: "GET" | "POST" | "PUT" | "DELETE",
  caminho: string,
  opcoes: { consulta?: Consulta; corpo?: unknown; sinal?: AbortSignal } = {},
): Promise<T> {
  let resposta: Response;
  try {
    resposta = await fetch(endereco(caminho, opcoes.consulta ?? {}), {
      method: metodo,
      headers: opcoes.corpo === undefined ? {} : { "content-type": "application/json" },
      body: opcoes.corpo === undefined ? undefined : JSON.stringify(opcoes.corpo),
      signal: opcoes.sinal,
    });
  } catch (e) {
    if (foiCancelado(e)) throw e;
    throw new ErroApi("sem_conexao", "Sem resposta do programa. Veja se ele ainda está aberto.");
  }
  if (resposta.status === 204) return undefined as T;
  const corpo: unknown = await resposta.json().catch((e: unknown) => {
    if (foiCancelado(e)) throw e;
    throw new ErroApi("resposta_ilegivel", "O programa respondeu algo que esta tela não entende.");
  });
  if (resposta.ok) return corpo as T;
  const erro = (corpo as Partial<Esquemas["Envelope"]>).erro;
  if (!erro) throw new ErroApi("resposta_ilegivel", "O programa respondeu algo que esta tela não entende.");
  throw new ErroApi(erro.codigo, erro.mensagem, erro.campo ?? null, erro.id);
}
