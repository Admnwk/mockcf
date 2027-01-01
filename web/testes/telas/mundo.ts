import { spawn, type ChildProcess } from "node:child_process";
import { existsSync, mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { test as base, expect, type Locator, type Page, type Route } from "@playwright/test";

export { expect };

const RAIZ = fileURLToPath(new URL("../../../", import.meta.url));
/** O servidor a provar. O de depuração lê a tela de `web/dist`: basta montar a tela de novo, sem compilar. */
const PROGRAMA = process.env.MOCKCF_EXE ?? join(RAIZ, "target/debug", process.platform === "win32" ? "mockcf.exe" : "mockcf");

export type Registro = { id: number; rev: number; nome: string } & Record<string, unknown>;
type Lista = { itens: Registro[]; total: number };

export const VAZIO = {
  telefone: "",
  cep: "",
  logradouro: "",
  bairro: "",
  cidade: "",
  uf: "",
  categoria_id: null as number | null,
  ativo: true,
};

function apagar(pasta: string): void {
  rmSync(pasta, { recursive: true, force: true, maxRetries: 10, retryDelay: 100 });
}

/** Um servidor de verdade, com banco novo. A API dele serve de "outra pessoa" e de prova do que ficou gravado. */
export class Programa {
  private constructor(
    readonly endereco: string,
    private readonly processo: ChildProcess,
    private readonly pasta: string,
  ) {}

  static async abrir(): Promise<Programa> {
    if (!existsSync(PROGRAMA)) throw new Error(`falta o servidor: rode \`cargo build -p mockcf\` (${PROGRAMA})`);
    const pasta = mkdtempSync(join(tmpdir(), "mockcf_tela_"));
    const processo = spawn(PROGRAMA, ["--sem-janela", "--porta", "0", "--dados", pasta], { stdio: ["ignore", "pipe", "pipe"] });
    const endereco = await new Promise<string>((achou, falhou) => {
      let dito = "";
      const ler = (parte: Buffer): void => {
        dito += parte.toString();
        const m = /http:\/\/127\.0\.0\.1:\d+/.exec(dito);
        if (m) achou(m[0]);
      };
      processo.stdout.on("data", ler);
      processo.stderr.on("data", ler);
      processo.once("error", falhou);
      processo.once("exit", (codigo) => falhou(new Error(`o servidor saiu com ${codigo}: ${dito}`)));
    }).catch((e: unknown) => {
      processo.kill();
      apagar(pasta);
      throw e;
    });
    return new Programa(endereco, processo, pasta);
  }

  async fechar(): Promise<void> {
    const saiu = new Promise((pronto) => this.processo.once("exit", pronto));
    this.processo.kill();
    await saiu;
    apagar(this.pasta);
  }

  /** O pedido cru: devolve o status e o corpo. */
  async pedir(metodo: string, rota: string, corpo?: unknown): Promise<{ status: number; corpo: unknown }> {
    const r = await fetch(`${this.endereco}/api/v1${rota}`, {
      method: metodo,
      headers: corpo === undefined ? {} : { "content-type": "application/json" },
      body: corpo === undefined ? undefined : JSON.stringify(corpo),
    });
    return { status: r.status, corpo: r.status === 204 ? null : await r.json() };
  }

  async certo<T>(metodo: string, rota: string, corpo?: unknown): Promise<T> {
    const r = await this.pedir(metodo, rota, corpo);
    if (r.status >= 300) throw new Error(`${metodo} ${rota}: ${r.status} ${JSON.stringify(r.corpo)}`);
    return r.corpo as T;
  }

  contato(nome: string, mais: Partial<typeof VAZIO> = {}): Promise<Registro> {
    return this.certo("POST", "/contatos", { ...VAZIO, nome, ...mais });
  }

  ler(id: number): Promise<Registro> {
    return this.certo("GET", `/contatos/${id}`);
  }

  async alterar(c: Registro, muda: Partial<typeof VAZIO>): Promise<void> {
    await this.certo("PUT", `/contatos/${c.id}`, { ...VAZIO, nome: c.nome, ...muda, rev: c.rev });
  }

  async excluir(c: Registro): Promise<void> {
    await this.certo("DELETE", `/contatos/${c.id}?rev=${c.rev}`);
  }

  async achar(q: string, cadastro = "contatos"): Promise<Registro[]> {
    return (await this.certo<Lista>("GET", `/${cadastro}?por_pagina=50&q=${encodeURIComponent(q)}`)).itens;
  }

  async parametro(chave: string, valor?: string): Promise<string> {
    const lista = await this.certo<{ chave: string; valor: string; rev: number }[]>("GET", "/parametros");
    const p = lista.find((x) => x.chave === chave);
    if (!p) throw new Error(`parâmetro ${chave}?`);
    if (valor !== undefined) await this.certo("PUT", "/parametros", [{ chave, valor, rev: p.rev }]);
    return p.valor;
  }
}

/** A tela, com os gestos que se repetem. */
export class Tela {
  constructor(
    readonly pg: Page,
    readonly programa: Programa,
  ) {}

  async ir(rota: string): Promise<this> {
    await this.pg.goto(`${this.programa.endereco}/app${rota}`);
    await this.pg.locator(".pagina").first().waitFor();
    await expect(this.pg.getByText("Carregando…")).toHaveCount(0);
    return this;
  }

  /** A ficha aberta e lida. */
  async ficha(id: number | "novo"): Promise<this> {
    await this.ir(`/contatos/${id}`);
    await this.campo("nome").waitFor();
    return this;
  }

  campo(nome: string): Locator {
    return this.pg.locator(`[data-campo="${nome}"] input`).first();
  }

  botao(nome: string): Locator {
    return this.pg.getByRole("button", { name: nome, exact: true });
  }

  get salvar(): Locator {
    return this.botao("Salvar");
  }

  get dialogo(): Locator {
    return this.pg.locator(".q-dialog");
  }

  get faixa(): Locator {
    return this.pg.locator(".aviso");
  }

  recado(texto: string | RegExp): Locator {
    return this.pg.locator(".q-notification", { hasText: texto });
  }

  get busca(): Locator {
    return this.pg.locator(".ferramentas .busca input");
  }

  get nomes(): Locator {
    return this.pg.locator(".grade a.nome");
  }

  async excluir(): Promise<void> {
    await this.dialogo.getByRole("button", { name: "Excluir", exact: true }).click();
    await expect(this.dialogo).toHaveCount(0);
  }

  /** Cola como a pessoa cola: pela área de transferência. */
  async colar(campo: Locator, texto: string): Promise<void> {
    await this.pg.context().grantPermissions(["clipboard-read", "clipboard-write"]);
    await campo.click();
    await this.pg.evaluate((t) => navigator.clipboard.writeText(t), texto);
    await this.pg.keyboard.press("Control+v");
  }

  /** O servidor faz o pedido e a resposta se perde no caminho, uma vez. */
  async perderResposta(metodo: string, endereco: string): Promise<void> {
    let falta = true;
    await this.pg.route(endereco, async (r: Route) => {
      if (r.request().method() !== metodo || !falta) return r.fallback();
      falta = false;
      await r.fetch();
      await r.abort();
    });
  }

  /** Segura os pedidos até a pessoa soltar. */
  async segurar(metodo: string, endereco: string): Promise<{ soltar: () => void; quantos: () => number }> {
    let soltar = (): void => {};
    let quantos = 0;
    const solto = new Promise<void>((pronto) => (soltar = pronto));
    await this.pg.route(endereco, async (r: Route) => {
      if (r.request().method() !== metodo) return r.fallback();
      quantos++;
      await solto;
      await r.fallback();
    });
    return { soltar, quantos: () => quantos };
  }

  /** Está inteiro dentro da janela? */
  async aVista(l: Locator): Promise<void> {
    await expect(l).toBeInViewport({ ratio: 1 });
  }
}

/** `tela` já vem com o servidor dela. `outra` abre a segunda aba, como outra pessoa. Erro de JavaScript em qualquer aba reprova. */
export const test = base.extend<{ programa: Programa; tela: Tela; outra: () => Promise<Tela> }>({
  programa: async ({}, usar) => {
    const p = await Programa.abrir();
    await usar(p);
    await p.fechar();
  },
  tela: async ({ page, programa }, usar) => {
    const erros: string[] = [];
    page.on("pageerror", (e) => erros.push(String(e)));
    await usar(new Tela(page, programa));
    expect(erros).toEqual([]);
  },
  outra: async ({ context, programa }, usar) => {
    await usar(async () => new Tela(await context.newPage(), programa));
  },
});
