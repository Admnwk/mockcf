import { readdirSync, readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import {
  andar,
  cepInteiro,
  encaixarEndereco,
  faixa,
  filtroNaConsulta,
  formatarCep,
  formatarTelefone,
  lerFiltro,
  limpo,
  linhaQueComeca,
  parDaRelacao,
  passou,
  chaveBusca,
  telefoneInteiro,
} from "../src/regras";

describe("textos", () => {
  it("põe a máscara só no que está completo", () => {
    expect(formatarTelefone("11900000001")).toBe("(11) 90000-0001");
    expect(formatarTelefone("1132510001")).toBe("(11) 3251-0001");
    expect(formatarTelefone("119")).toBe("119");
    expect(formatarCep("13015000")).toBe("13015-000");
    expect(formatarCep("130")).toBe("130");
  });

  it("não adivinha telefone nem CEP no meio de outro texto", () => {
    expect(telefoneInteiro("(11) 90000-0001")).toBe("11900000001");
    expect(telefoneInteiro("11 9999-9999 ramal 2")).toBeNull();
    expect(telefoneInteiro("9999-9999")).toBeNull();
    expect(telefoneInteiro("+55 (11) 90000-0001")).toBe("11900000001");
    expect(telefoneInteiro("551132510001")).toBe("1132510001");
    expect(telefoneInteiro("55900000001")).toBe("55900000001");
    expect(telefoneInteiro("1000000000")).toBeNull();
    expect(telefoneInteiro("0119000000")).toBeNull();
    expect(cepInteiro("13015-000")).toBe("13015000");
    expect(cepInteiro("13.015-000")).toBe("13015000");
    expect(cepInteiro("13015-000a")).toBeNull();
  });

  it("procura sem ligar para acento", () => {
    const nomes = ["Abel", "Érico", "Úrsula"];
    expect(linhaQueComeca(nomes, "u")).toBe(2);
    expect(linhaQueComeca(nomes, "ER")).toBe(1);
    expect(linhaQueComeca(nomes, "z")).toBe(-1);
    expect(linhaQueComeca(nomes, " ")).toBe(-1);
    // no meio do nome o espaço vale: sem ele ninguém chega ao sobrenome
    expect(linhaQueComeca(["Ana Alfa", "Ana Maria"], "ana ")).toBe(0);
    expect(linhaQueComeca(["Ana Alfa", "Ana Maria"], "ana m")).toBe(1);
    expect(chaveBusca(" ÇÃO ")).toBe("cao");
  });

  // o mesmo arquivo que o núcleo e as outras implementações conferem
  it.each([
    ["limpar", limpo],
    ["chave_busca", chaveBusca],
    ["telefone", telefoneInteiro],
    ["cep", cepInteiro],
  ] as const)("%s responde como o contrato", (regra, aqui) => {
    const contrato = new URL("../../contrato/regras.json", import.meta.url);
    const casos = (JSON.parse(readFileSync(contrato, "utf8")) as Record<string, [string, unknown][]>)[regra] ?? [];
    expect(casos.length).toBeGreaterThan(3);
    // o telefone e o CEP vazios valem no programa; na tela, vazio é "ainda não há um inteiro", como a recusa
    const inteiro = regra === "telefone" || regra === "cep";
    for (const [entrada, saida] of casos) {
      const certo = inteiro && (typeof saida !== "string" || saida === "") ? null : saida;
      expect(aqui(entrada), JSON.stringify(entrada)).toBe(certo);
    }
  });

  it("limpa o que vem na colagem", () => {
    expect(limpo("Ana\ufeffMaria")).toBe("AnaMaria");
    expect(limpo("Ande\u0301")).toBe("And\u00e9");
  });

  it("o limite conta o texto limpo, e o recado diz os dois números", () => {
    expect(passou(" SP ", 2)).toBe("");
    expect(passou("x".repeat(500), null)).toBe("");
    // um emoji é uma letra só
    expect(passou("😀😀", 2)).toBe("");
    expect(passou("Ana Maria", 3)).toBe("Este campo pode ter até 3 letras, e aqui há 9.");
  });

  it("acha o par de uma relação", () => {
    expect(parDaRelacao("categoria_id", "nome")).toBe("categoria_nome");
  });
});

describe("endereço do CEP", () => {
  const campinas = { logradouro: "Rua General Osório", bairro: "Centro", cidade: "Campinas", uf: "SP" };
  const vazia = { nome: "Zz", logradouro: "", bairro: "", cidade: "", uf: "" };

  it("enche a ficha vazia", () => {
    expect(encaixarEndereco(vazia, {}, campinas)).toEqual({ muda: campinas, ficou: false });
  });

  it("não escreve por cima do que a pessoa digitou, e diz que ficou", () => {
    const { muda, ficou } = encaixarEndereco({ ...vazia, logradouro: "Rua Osório, 123, apto 4" }, {}, campinas);
    expect(muda).toEqual({ bairro: "Centro", cidade: "Campinas", uf: "SP" });
    expect(ficou).toBe(true);
  });

  it("troca o que o CEP anterior pôs, menos o que foi completado depois", () => {
    const curitiba = { logradouro: "Rua XV de Novembro", bairro: "Centro", cidade: "Curitiba", uf: "PR" };
    const ficha = { ...vazia, ...campinas, logradouro: "Rua General Osório, 123" };
    const { muda, ficou } = encaixarEndereco(ficha, campinas, curitiba);
    expect(muda).toEqual({ bairro: "Centro", cidade: "Curitiba", uf: "PR" });
    expect(ficou).toBe(true);
  });

  it("igual ao achado, ou o que a tabela não sabe, não é diferença", () => {
    const ficha = { ...vazia, ...campinas };
    expect(encaixarEndereco(ficha, {}, campinas)).toEqual({ muda: {}, ficou: false });
    expect(encaixarEndereco(ficha, {}, { ...campinas, logradouro: "" })).toEqual({ muda: {}, ficou: false });
  });

  it("só mexe em campo que a ficha tem", () => {
    expect(encaixarEndereco({ nome: "", cidade: "" }, {}, campinas)).toEqual({ muda: { cidade: "Campinas" }, ficou: false });
  });
});

describe("filtro no endereço", () => {
  it("vai e volta igual", () => {
    const f = { q: "ana", soAtivos: true, campos: { categoria_id: 3 } };
    const consulta = filtroNaConsulta(f);
    const query = Object.fromEntries(Object.entries(consulta).map(([k, v]) => [k, String(v)]));
    expect(lerFiltro(query, ["categoria_id"])).toEqual(f);
  });

  it("ignora o que não serve", () => {
    const f = lerFiltro({ q: ["a", "b"], categoria_id: "abc", so_ativos: "1", outro: "2" }, ["categoria_id"]);
    expect(f).toEqual({ q: "", soAtivos: false, campos: {} });
  });
});

describe("lista", () => {
  it("a linha escolhida não sai da lista", () => {
    expect(andar(0, -1, 3)).toBe(0);
    expect(andar(2, 1, 3)).toBe(2);
    expect(andar(0, 1, 3)).toBe(1);
    expect(andar(5, 0, 0)).toBe(-1);
  });

  it("diz a faixa que está na tela", () => {
    expect(faixa(1, 20, 20)).toEqual({ de: 1, ate: 20 });
    expect(faixa(3, 20, 5)).toEqual({ de: 41, ate: 45 });
    expect(faixa(1, 20, 0)).toEqual({ de: 0, ate: 0 });
  });
});

it("cor só se escreve em temas.css", () => {
  const pasta = new URL("../src/", import.meta.url);
  const comCor = readdirSync(pasta, { recursive: true, encoding: "utf8" })
    .filter((a) => /\.(vue|css|ts)$/.test(a) && !/temas\.css$|tipos\.ts$/.test(a))
    .filter((a) => /#[0-9a-f]{3,8}\b(?=[;\s"'])/i.test(readFileSync(new URL(a.replaceAll("\\", "/"), pasta), "utf8")));
  expect(comCor).toEqual([]);
});

// o estilo de uma tela só chega quando ela abre: classe usada por outra sai sem estilo até lá
it("classe usada por mais de uma tela mora em css/", () => {
  const pasta = new URL("../src/", import.meta.url);
  const telas = readdirSync(pasta, { recursive: true, encoding: "utf8" })
    .filter((a) => a.endsWith(".vue"))
    .map((a) => {
      const [tela = "", estilo = ""] = readFileSync(new URL(a.replaceAll("\\", "/"), pasta), "utf8").split("<style>");
      const usa = [...tela.matchAll(/ class="([^"]+)"/g)].flatMap((m) => (m[1] ?? "").split(/\s+/));
      // só a classe que abre o seletor: é ela que a tela cria
      return { a, usa: new Set(usa), cria: [...estilo.matchAll(/^\.([a-z-]+)[^{]*\{/gm)].map((m) => m[1] ?? "") };
    });
  const comum = readFileSync(new URL("css/tela.css", pasta), "utf8");
  const soltas = telas.flatMap((t) =>
    telas
      .filter((u) => u !== t)
      .flatMap((u) => t.cria.filter((c) => u.usa.has(c) && !comum.includes(`.${c} `)).map((c) => `${c}: ${t.a} e ${u.a}`)),
  );
  expect(soltas).toEqual([]);
});
