import type { Campo, Cor, Registro } from "@/api/cliente";
import { cores, mascaraTelefone } from "@/estado";
import { formatarCep, formatarTelefone, parDaRelacao } from "@/regras";

/** O valor como a pessoa lê. O que não tem texto vira vazio. */
export function emTexto(campo: Campo, r: Registro): string {
  const v = campo.tipo === "relacao" ? r[parDaRelacao(campo.nome, "nome")] : r[campo.nome];
  if (v === null || v === undefined) return "";
  const s = String(v);
  if (campo.tipo === "telefone") return mascaraTelefone.value ? formatarTelefone(s) : s;
  if (campo.tipo === "cep") return formatarCep(s);
  if (campo.tipo === "cor") return campo.opcoes.find((o) => o.valor === s)?.rotulo ?? s;
  return s;
}

/** A cor da etiqueta quando o valor se mostra como uma. */
export function corDaEtiqueta(campo: Campo, r: Registro): Cor | null {
  const v = campo.tipo === "relacao" ? r[parDaRelacao(campo.nome, "cor")] : campo.tipo === "cor" ? r[campo.nome] : null;
  return cores.value.some((o) => o.valor === v) ? (v as Cor) : null;
}
