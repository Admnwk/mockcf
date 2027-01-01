import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { baixar, ErroApi, ESPERA_DO_ARQUIVO_MS, ESPERA_MS, foiCancelado, pedir } from "../src/api/cliente";

/** Como o `fetch` de verdade: só sai da espera se alguém desistir. */
function mudo(_: unknown, opcoes?: RequestInit): Promise<Response> {
  return new Promise((_, recusar) => {
    const sinal = opcoes?.signal;
    sinal?.addEventListener("abort", () => recusar(sinal.reason as Error));
  });
}

async function erroDe(pedido: Promise<unknown>): Promise<unknown> {
  return pedido.then(
    () => null,
    (e: unknown) => e,
  );
}

beforeEach(() => {
  vi.useFakeTimers();
});
afterEach(() => {
  vi.useRealTimers();
  vi.unstubAllGlobals();
});

describe("programa que não responde", () => {
  it.each([
    ["GET", "Tente de novo"],
    ["PUT", "não dá para saber se gravou"],
    ["DELETE", "não dá para saber se gravou"],
  ] as const)("%s desiste depois da espera e diz o que fazer", async (metodo, recado) => {
    vi.stubGlobal("fetch", mudo);
    const erro = erroDe(pedir(metodo, "/contatos/1"));
    let saiu = false;
    void erro.then(() => (saiu = true));
    await vi.advanceTimersByTimeAsync(ESPERA_MS - 1);
    expect(saiu).toBe(false);
    await vi.advanceTimersByTimeAsync(1);
    const e = await erro;
    expect(e).toBeInstanceOf(ErroApi);
    expect((e as ErroApi).codigo).toBe("sem_resposta");
    expect((e as ErroApi).texto).toContain(recado);
  });

  it("resposta que para no meio também", async () => {
    vi.stubGlobal("fetch", (_: unknown, opcoes?: RequestInit) =>
      Promise.resolve({ status: 200, ok: true, json: () => mudo(_, opcoes) } as unknown as Response),
    );
    const erro = erroDe(pedir("GET", "/contatos"));
    await vi.advanceTimersByTimeAsync(ESPERA_MS);
    expect(await erro).toMatchObject({ codigo: "sem_resposta" });
  });

  it("o arquivo espera mais, e também desiste", async () => {
    vi.stubGlobal("fetch", mudo);
    const erro = erroDe(baixar("/relatorios/contatos"));
    let saiu = false;
    void erro.then(() => (saiu = true));
    await vi.advanceTimersByTimeAsync(ESPERA_DO_ARQUIVO_MS - 1);
    expect(saiu).toBe(false);
    await vi.advanceTimersByTimeAsync(1);
    expect(await erro).toMatchObject({ codigo: "sem_resposta" });
  });

  it("quem desiste é a tela: continua sendo cancelamento, e não falha", async () => {
    vi.stubGlobal("fetch", mudo);
    const controle = new AbortController();
    const erro = erroDe(pedir("GET", "/contatos", { sinal: controle.signal }));
    controle.abort();
    expect(foiCancelado(await erro)).toBe(true);
    expect(vi.getTimerCount()).toBe(0);
  });

  it("a resposta que chega solta o relógio", async () => {
    vi.stubGlobal("fetch", () => Promise.resolve(Response.json({ id: 1 })));
    expect(await pedir("GET", "/contatos/1")).toEqual({ id: 1 });
    expect(vi.getTimerCount()).toBe(0);
  });
});
