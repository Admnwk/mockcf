import { Dialog, Notify } from "quasar";

/** Pergunta antes do que não tem volta. O foco nasce em "Cancelar". */
export function confirmar(titulo: string, mensagem: string, acao: string): Promise<boolean> {
  return new Promise((resolver) => {
    Dialog.create({
      title: titulo,
      message: mensagem,
      focus: "cancel",
      cancel: { label: "Cancelar", flat: true, color: undefined },
      ok: { label: acao, color: "negative", unelevated: true },
    })
      .onOk(() => resolver(true))
      .onCancel(() => resolver(false));
  });
}

/** Sair no meio de uma gravação deixaria a pessoa sem saber se salvou. */
export function aindaSalvando(fazendo = "salvando"): false {
  Notify.create({ message: `Ainda ${fazendo}. Espere terminar para sair.` });
  return false;
}

/** Salvar só espera um diálogo: a lista de opções ainda se fechando não pode engolir o Ctrl+S. */
export function haDialogo(): boolean {
  return document.querySelector(".q-dialog") !== null;
}

/** Há um diálogo, uma lista ou a gaveta do menu aberta por cima? Os atalhos da tela esperam. */
export function algoPorCima(): boolean {
  return document.querySelector(".q-dialog, .q-menu, .menu.aberto") !== null;
}
