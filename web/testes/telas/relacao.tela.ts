import { expect, test } from "./mundo";

test("escrever o nome inteiro e sair escolhe a categoria", async ({ tela, programa }) => {
  const c = await programa.contato("Zz Combo", { categoria_id: 1 });
  await tela.ficha(c.id);
  await tela.campo("categoria_id").fill("fornecedor");
  await tela.pg.locator(".q-menu", { hasText: "Fornecedor" }).waitFor();
  await tela.pg.keyboard.press("Tab");
  await expect(tela.campo("categoria_id")).toHaveValue("Fornecedor");
  await tela.salvar.click();
  await expect(tela.recado("Salvo.")).toBeVisible();
  expect(await programa.ler(c.id)).toMatchObject({ categoria_nome: "Fornecedor" });
});

test("Ctrl+S com o nome ainda no combo grava o que a tela mostra", async ({ tela, programa }) => {
  const c = await programa.contato("Zz Combo", { categoria_id: 1 });
  await tela.ficha(c.id);
  await tela.campo("categoria_id").fill("Fornecedor");
  await tela.pg.locator(".q-menu", { hasText: "Fornecedor" }).waitFor();
  await tela.pg.keyboard.press("Control+s");
  await expect(tela.recado("Salvo.")).toBeVisible();
  expect(await programa.ler(c.id)).toMatchObject({ categoria_nome: "Fornecedor" });
});

test("texto que não é nenhuma volta ao que estava escolhido", async ({ tela, programa }) => {
  const c = await programa.contato("Zz Combo", { categoria_id: 1 });
  await tela.ficha(c.id);
  const antes = await tela.campo("categoria_id").inputValue();
  await tela.campo("categoria_id").fill("Forn");
  await tela.pg.locator(".q-menu", { hasText: "Fornecedor" }).waitFor();
  await tela.pg.keyboard.press("Tab");
  await expect(tela.campo("categoria_id")).toHaveValue(antes);
  await expect(tela.recado('não achei "Forn"')).toBeVisible();
  await expect(tela.salvar).toBeDisabled();
  // apagar o nome inteiro é tirar a categoria
  await tela.campo("categoria_id").fill("");
  await tela.pg.keyboard.press("Tab");
  await tela.salvar.click();
  await expect(tela.recado("Salvo.")).toBeVisible();
  expect(await programa.ler(c.id)).toMatchObject({ categoria_id: null });
});

test("sair antes de as opções chegarem ainda acha a escrita", async ({ tela, programa }) => {
  const c = await programa.contato("Zz Combo", { categoria_id: 1 });
  await tela.ficha(c.id);
  const opcoes = await tela.segurar("GET", "**/api/v1/categorias?**");
  await tela.campo("categoria_id").click();
  await tela.campo("categoria_id").fill("fornecedor");
  await tela.pg.keyboard.press("Control+s");
  await tela.pg.waitForTimeout(200);
  expect((await programa.ler(c.id)).rev).toBe(c.rev);
  opcoes.soltar();
  await expect(tela.recado("Salvo.")).toBeVisible();
  expect(await programa.ler(c.id)).toMatchObject({ categoria_nome: "Fornecedor" });
  await expect(tela.campo("categoria_id")).toHaveValue("Fornecedor");
});

test("Ctrl+S com um nome que não existe no combo não salva calado", async ({ tela, programa }) => {
  const c = await programa.contato("Zz Combo", { categoria_id: 1 });
  await tela.ficha(c.id);
  await tela.campo("bairro").fill("Centro");
  await tela.campo("categoria_id").fill("Zz Ninguém");
  await tela.pg.keyboard.press("Control+s");
  await expect(tela.recado("Ainda não salvei")).toBeVisible();
  expect((await programa.ler(c.id)).rev).toBe(c.rev);
  await expect(tela.campo("bairro")).toHaveValue("Centro");
});

test("clicar numa opção escolhe a clicada, e não a escrita", async ({ tela, programa }) => {
  const c = await programa.contato("Zz Combo", { categoria_id: 1 });
  await programa.certo("POST", "/categorias", { nome: "Fornecedor Dois", cor: "ok", ativa: true });
  await tela.ficha(c.id);
  await tela.campo("categoria_id").fill("Fornecedor");
  await tela.pg.locator(".q-menu .q-item", { hasText: "Fornecedor Dois" }).click();
  await expect(tela.campo("categoria_id")).toHaveValue("Fornecedor Dois");
  await tela.salvar.click();
  await expect(tela.recado("Salvo.")).toBeVisible();
  expect(await programa.ler(c.id)).toMatchObject({ categoria_nome: "Fornecedor Dois" });
});

test("categoria nova pelo combo, com a resposta perdida, é uma só", async ({ tela, programa }) => {
  await tela.ficha("novo");
  await tela.perderResposta("POST", "**/api/v1/categorias");
  await tela.campo("categoria_id").fill("Zz Pelo Combo");
  await tela.pg.getByText('+ Criar "Zz Pelo Combo"').click();
  await tela.botao("Criar").click();
  await expect(tela.dialogo).toContainText("Sem resposta do programa");
  await tela.botao("Criar").click();
  await expect(tela.dialogo).toHaveCount(0);
  await expect(tela.campo("categoria_id")).toHaveValue("Zz Pelo Combo");
  expect(await programa.achar("zz pelo combo", "categorias")).toHaveLength(1);
});

test("a categoria desativada continua no filtro, e sai da ficha", async ({ tela, programa }) => {
  const [parceiro] = await programa.achar("parceiro", "categorias");
  const { id, nome, cor, rev } = parceiro!;
  await programa.certo("PUT", `/categorias/${id}`, { nome, cor, ativa: false, rev });
  await tela.ir("/contatos");
  await tela.pg.locator(".filtro input").fill("Parceiro");
  const opcao = tela.pg.locator(".q-menu .q-item", { hasText: "Parceiro" });
  await expect(opcao).toContainText("desativada");
  await opcao.click();
  await expect(tela.pg).toHaveURL(new RegExp(`categoria_id=${id}`));
  await expect(tela.nomes.first()).toBeVisible();
  await tela.ficha("novo");
  await tela.campo("categoria_id").fill("Parceiro");
  await expect(tela.pg.locator(".q-menu")).toContainText("Nada com esse nome.");
});
