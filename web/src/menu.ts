import {
  matContacts,
  matLabel,
  matPalette,
  matPeople,
  matSettings,
  matSpaceDashboard,
  matTune,
} from "@quasar/extras/material-icons";

export interface ItemMenu {
  rotulo: string;
  icone: string;
  para: string;
}
export interface GrupoMenu {
  id: string;
  rotulo: string;
  icone: string;
  filhos: ItemMenu[];
}
export interface SecaoMenu {
  rotulo: string;
  itens: ItemMenu[];
  grupos: GrupoMenu[];
}

/** O menu inteiro. Tela nova entra aqui e em `rotas.ts`. */
export const MENU: SecaoMenu[] = [
  {
    rotulo: "Cadastro",
    itens: [],
    grupos: [
      {
        id: "cadastro",
        rotulo: "Cadastro",
        icone: matContacts,
        filhos: [
          { rotulo: "Contatos", icone: matPeople, para: "/contatos" },
          { rotulo: "Categorias", icone: matLabel, para: "/categorias" },
        ],
      },
    ],
  },
  {
    rotulo: "Sistema",
    itens: [{ rotulo: "Resumo", icone: matSpaceDashboard, para: "/resumo" }],
    grupos: [
      {
        id: "sistema",
        rotulo: "Sistema",
        icone: matSettings,
        filhos: [
          { rotulo: "Parâmetros", icone: matTune, para: "/parametros" },
          { rotulo: "Aparência", icone: matPalette, para: "/parametros?guia=Aparência" },
        ],
      },
    ],
  },
];
