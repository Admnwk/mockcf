import { readFileSync } from "node:fs";
import { expect, test } from "./mundo";

test.describe("páginas", () => {
  test("dois cliques rápidos em Próxima andam duas", async ({ tela }) => {
    await tela.ir("/contatos");
    const leitura = await tela.segurar("GET", "**/api/v1/contatos?**");
    await tela.botao("Próxima página").click();
    await tela.botao("Próxima página").click();
    leitura.soltar();
    await expect(tela.pg.locator(".rodape nav")).toContainText("3 / 3");
  });

  test("Anterior com a próxima a caminho volta para a que está na tela", async ({ tela }) => {
    await tela.ir("/contatos");
    const leitura = await tela.segurar("GET", "**/api/v1/contatos?**");
    await tela.pg.keyboard.press("PageDown");
    await expect.poll(leitura.quantos).toBe(1);
    await tela.pg.keyboard.press("PageUp");
    leitura.soltar();
    await expect(tela.pg).not.toHaveURL(/pagina=2/);
    await expect(tela.pg.locator(".rodape nav")).toContainText("1 / 3");
  });

  test("a página que não veio se pede de novo pelo mesmo botão", async ({ tela }) => {
    await tela.ir("/contatos");
    await tela.pg.context().setOffline(true);
    await tela.botao("Próxima página").click();
    await expect(tela.faixa).toContainText("Sem resposta do programa");
    await tela.pg.context().setOffline(false);
    await tela.botao("Próxima página").click();
    await expect(tela.pg.locator(".rodape nav")).toContainText("2 / 3");
  });
});

test.describe("busca", () => {
  test("Enter sem esperar nunca abre a linha da busca anterior", async ({ tela }) => {
    await tela.ir("/contatos");
    const leitura = await tela.segurar("GET", "**/api/v1/contatos?**");
    await tela.busca.click();
    await tela.pg.keyboard.type("zeca");
    await tela.pg.keyboard.press("Enter");
    await tela.pg.keyboard.press("Enter");
    leitura.soltar();
    await expect(tela.nomes).toHaveText(["Zeca Cambuci"]);
    await expect(tela.nomes.first()).toBeFocused();
    await expect(tela.pg).toHaveURL(/\/contatos\?q=zeca$/);
    await tela.pg.keyboard.press("Enter");
    await expect(tela.campo("nome")).toHaveValue("Zeca Cambuci");
  });

  test("a seta também espera, e voltar a digitar fica na busca", async ({ tela }) => {
    await tela.ir("/contatos");
    await tela.busca.click();
    await tela.pg.keyboard.type("zeca");
    await tela.pg.keyboard.press("ArrowDown");
    await expect(tela.nomes.first()).toBeFocused();
    await expect(tela.nomes).toHaveText(["Zeca Cambuci"]);
    await tela.busca.fill("");
    await expect(tela.nomes).toHaveCount(20);
    const leitura = await tela.segurar("GET", "**/api/v1/contatos?**");
    await tela.busca.click();
    await tela.pg.keyboard.type("ze");
    await tela.pg.keyboard.press("Enter");
    await tela.pg.keyboard.type("ca");
    leitura.soltar();
    await expect(tela.nomes).toHaveText(["Zeca Cambuci"]);
    await expect(tela.busca).toBeFocused();
  });

  test("trocar um filtro, ou de página, não perde o texto recém-digitado", async ({ tela }) => {
    await tela.ir("/contatos");
    await tela.busca.click();
    await tela.pg.keyboard.type("zeca");
    await tela.pg.getByRole("switch", { name: "Só ativos" }).click();
    await expect(tela.pg).toHaveURL(/q=zeca/);
    await expect(tela.pg).toHaveURL(/so_ativos=true/);
    await tela.ir("/contatos");
    await tela.busca.click();
    await tela.pg.keyboard.type("zeca");
    await tela.botao("Próxima página").click();
    await expect(tela.nomes).toHaveText(["Zeca Cambuci"]);
    await expect(tela.busca).toHaveValue("zeca");
  });

  test("a busca que falha não deixa as linhas da anterior", async ({ tela }) => {
    await tela.ir("/contatos");
    await tela.pg.context().setOffline(true);
    await tela.busca.fill("zeca");
    await expect(tela.faixa).toContainText("Sem resposta do programa");
    await expect(tela.nomes).toHaveCount(0);
    // e os atalhos continuam
    await tela.busca.blur();
    await tela.pg.keyboard.press("/");
    await expect(tela.busca).toBeFocused();
    await tela.pg.context().setOffline(false);
    await tela.botao("Tentar de novo").click();
    await expect(tela.nomes).toHaveText(["Zeca Cambuci"]);
  });

  test("número também acha pelo nome", async ({ tela, programa }) => {
    await programa.contato("Zz Loja 24 Horas");
    await tela.ir("/contatos");
    await tela.busca.fill("24");
    await expect(tela.pg.locator(".grade")).toContainText("Zz Loja 24 Horas");
  });

  test("o filtro de uma categoria que não existe avisa uma vez", async ({ tela }) => {
    await tela.ir("/contatos?categoria_id=9999");
    await expect(tela.recado("do filtro")).toHaveCount(1);
    const pedidos = await tela.segurar("GET", "**/api/v1/categorias/9999");
    pedidos.soltar();
    for (const letra of ["a", "ab", "abc"]) {
      await tela.busca.fill(letra);
      await expect(tela.pg).toHaveURL(new RegExp(`q=${letra}$|q=${letra}&`));
    }
    await expect.poll(pedidos.quantos).toBe(3);
    await tela.pg.waitForTimeout(200);
    // o Quasar soma os recados iguais num só, com a conta ao lado
    await expect(tela.pg.locator(".q-notification__badge")).toHaveCount(0);
    await expect(tela.recado("do filtro")).toHaveCount(1);
  });
});

test.describe("relatório", () => {
  test("baixa o PDF do filtro, com o texto que a lista ainda não mostra", async ({ tela }) => {
    await tela.ir("/contatos");
    await tela.pg.getByRole("switch", { name: "Só ativos" }).click();
    await expect(tela.pg).toHaveURL(/so_ativos=true/);
    const pedido = tela.pg.waitForRequest("**/api/v1/relatorios/contatos?**");
    const arquivo = tela.pg.waitForEvent("download");
    await tela.busca.fill("zeca");
    await tela.botao("Relatório").click();
    const consulta = new URL((await pedido).url()).searchParams;
    expect(Object.fromEntries(consulta)).toEqual({ q: "zeca", so_ativos: "true" });
    const baixado = await arquivo;
    const nome = baixado.suggestedFilename();
    expect(nome).toMatch(/^contatos \d{4}-\d\d-\d\d \d\d-\d\d-\d\d\.pdf$/);
    const inicio = readFileSync(await baixado.path()).subarray(0, 5).toString();
    expect(inicio).toBe("%PDF-");
    await expect(tela.recado(`Relatório gerado: ${nome}`)).toBeVisible();
  });

  test("o que falha se diz, e dá para tentar de novo", async ({ tela }) => {
    await tela.ir("/contatos");
    await tela.pg.context().setOffline(true);
    await tela.botao("Relatório").click();
    await expect(tela.recado("O relatório não saiu. Sem resposta do programa")).toBeVisible();
    await tela.pg.context().setOffline(false);
    const arquivo = tela.pg.waitForEvent("download");
    await tela.botao("Relatório").click();
    await arquivo;
  });

  test("só os contatos têm relatório", async ({ tela }) => {
    await tela.ir("/categorias");
    await expect(tela.botao("Relatório")).toHaveCount(0);
  });
});

test.describe("linhas", () => {
  test("digitar o nome com espaço chega ao sobrenome", async ({ tela, programa }) => {
    for (const nome of ["Zz Ana Alfa", "Zz Ana Maria"]) await programa.contato(nome);
    await tela.ir("/contatos?q=zz+ana");
    await tela.nomes.first().focus();
    await tela.pg.keyboard.type("zz ana m");
    await expect(tela.pg.locator(".grade tr.sel")).toContainText("Zz Ana Maria");
  });

  test("a exclusão que demora não se repete", async ({ tela, programa }) => {
    await programa.contato("Zz Lento");
    await tela.ir("/contatos?q=zz+lento");
    const exclusao = await tela.segurar("DELETE", "**/api/v1/contatos/*");
    await tela.nomes.first().focus();
    await tela.pg.keyboard.press("Delete");
    await tela.excluir();
    await tela.nomes.first().focus();
    await tela.pg.keyboard.press("Delete");
    await tela.pg.waitForTimeout(200);
    await expect(tela.dialogo).toHaveCount(0);
    exclusao.soltar();
    await expect(tela.recado("Excluído: Zz Lento.")).toBeVisible();
    await expect(tela.pg.getByText("Nada neste filtro.")).toBeVisible();
    expect(exclusao.quantos()).toBe(1);
  });

  test("Delete e Enter no susto não excluem", async ({ tela, programa }) => {
    const c = await programa.contato("Zz Susto");
    await tela.ir("/contatos?q=zz+susto");
    await tela.nomes.first().focus();
    await tela.pg.keyboard.press("Delete");
    await expect(tela.dialogo.getByRole("button", { name: "Cancelar" })).toBeFocused();
    await tela.pg.keyboard.press("Enter");
    await expect(tela.dialogo).toHaveCount(0);
    expect((await programa.pedir("GET", `/contatos/${c.id}`)).status).toBe(200);
  });
});

test.describe("tela baixa", () => {
  test.use({ viewport: { width: 1024, height: 480 } });

  test("a página que não veio avisa à vista de quem está no rodapé", async ({ tela }) => {
    await tela.ir("/contatos");
    await tela.botao("Próxima página").scrollIntoViewIfNeeded();
    await tela.pg.context().setOffline(true);
    await tela.botao("Próxima página").click();
    await tela.faixa.waitFor();
    await tela.aVista(tela.faixa);
  });
});
