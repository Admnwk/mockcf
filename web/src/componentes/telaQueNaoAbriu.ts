import { Notify } from "quasar";
import type { RouteLocationNormalized } from "vue-router";
import { pedir } from "@/api/cliente";
import { rotas } from "@/rotas";

let fechar: (() => void) | null = null;

/**
 * Cada tela é um arquivo que só chega quando ela abre. Com o programa fechado, ou trocado por outra versão, ele não vem: sem
 * este recado o clique não faria nada.
 */
export async function telaNaoAbriu(erro: unknown, para: RouteLocationNormalized): Promise<void> {
  console.error(erro);
  await oferecer(rotas.resolve(para.fullPath).href);
}

async function oferecer(endereco: string): Promise<void> {
  // recarregar com o programa fechado trocaria esta página pela de erro do navegador: primeiro, ver se ele responde
  const vivo = await responde();
  fechar?.();
  fechar = Notify.create({
    type: "negative",
    timeout: 0,
    message: vivo
      ? "Esta tela não abriu: o programa mudou desde que a página foi carregada."
      : "Esta tela não abriu: sem resposta do programa. Veja se ele ainda está aberto.",
    actions: [
      { label: "Fechar", color: "white" },
      {
        label: vivo ? "Recarregar" : "Tentar de novo",
        color: "white",
        handler: () => void (vivo ? window.location.assign(endereco) : recarregar(endereco)),
      },
    ],
  });
}

async function recarregar(endereco: string): Promise<void> {
  if (await responde()) window.location.assign(endereco);
  else await oferecer(endereco);
}

function responde(): Promise<boolean> {
  return pedir("GET", "/saude").then(
    () => true,
    () => false,
  );
}
