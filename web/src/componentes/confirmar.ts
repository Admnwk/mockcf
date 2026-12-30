import { Dialog } from "quasar";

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

/** Salvar só espera um diálogo: a lista de opções ainda se fechando não pode engolir o Ctrl+S. */
export function haDialogo(): boolean {
  return document.querySelector(".q-dialog") !== null;
}

/** Há um diálogo ou uma lista aberta por cima? Os atalhos da tela esperam. */
export function algoPorCima(): boolean {
  return document.querySelector(".q-dialog, .q-menu") !== null;
}
