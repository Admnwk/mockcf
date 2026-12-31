import { afterEach, expect, it, vi } from "vitest";
import type { Parametro } from "../src/api/cliente";

vi.mock("quasar", () => ({ Dark: { set: () => {} } }));

function lista(valor: string): Parametro[] {
  return [{ chave: "empresa_nome", valor } as Parametro];
}

/** Cada pedido fica à espera de quem o responda. */
function fila(): ((valor: string) => void)[] {
  const pedidos: ((valor: string) => void)[] = [];
  vi.stubGlobal("fetch", () => new Promise((pronto) => pedidos.push((v) => pronto(Response.json(lista(v))))));
  vi.stubGlobal("document", { documentElement: { dataset: {} } });
  return pedidos;
}

afterEach(() => vi.unstubAllGlobals());

it("de duas releituras vale a mais nova, chegue em que ordem chegar", async () => {
  const { empresa, relerParametros } = await import("../src/estado");
  for (const ordem of [
    [0, 1],
    [1, 0],
  ]) {
    const pedidos = fila();
    const duas = [relerParametros(), relerParametros()];
    for (const i of ordem) pedidos[i]?.(["velho", "novo"][i] ?? "");
    await Promise.all(duas);
    expect(empresa.value).toBe("novo");
  }
});

it("a releitura pedida antes de uma gravação não a desfaz", async () => {
  const { empresa, relerParametros, trocarParametros } = await import("../src/estado");
  const pedidos = fila();
  const leitura = relerParametros();
  trocarParametros(lista("gravado"));
  pedidos[0]?.("velho");
  await leitura;
  expect(empresa.value).toBe("gravado");
});
