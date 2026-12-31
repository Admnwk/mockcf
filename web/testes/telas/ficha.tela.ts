import { expect, test } from "./mundo";

test.describe("gravar", () => {
  test("clique duplo no Salvar cria um só", async ({ tela, programa }) => {
    await tela.ficha("novo");
    await tela.campo("nome").fill("Zz Duplo");
    await tela.salvar.dblclick();
    await expect(tela.recado("Salvo.")).toBeVisible();
    expect(await programa.achar("zz duplo")).toHaveLength(1);
  });

  test("a resposta do cadastro se perde: salvar de novo não faz outro", async ({ tela, programa }) => {
    await tela.ficha("novo");
    await tela.perderResposta("POST", "**/api/v1/contatos");
    await tela.campo("nome").fill("Zz Perdida");
    await tela.salvar.click();
    await expect(tela.faixa).toContainText("Sem resposta do programa");
    await tela.salvar.click();
    await expect(tela.recado("Salvo.")).toBeVisible();
    expect(await programa.achar("zz perdida")).toHaveLength(1);
  });

  test("a resposta da alteração se perde: salvar de novo não acusa outra pessoa", async ({ tela, programa }) => {
    const c = await programa.contato("Zz Altera");
    await tela.ficha(c.id);
    await tela.perderResposta("PUT", `**/api/v1/contatos/${c.id}`);
    await tela.campo("bairro").fill("Centro Novo");
    await tela.salvar.click();
    await expect(tela.faixa).toContainText("Sem resposta do programa");
    await tela.salvar.click();
    await expect(tela.recado("Salvo.")).toBeVisible();
    await expect(tela.faixa).toHaveCount(0);
  });

  test("a resposta da exclusão se perde: excluir de novo não é erro", async ({ tela, programa }) => {
    const c = await programa.contato("Zz Some");
    await tela.ficha(c.id);
    await tela.perderResposta("DELETE", "**/api/v1/contatos/*");
    await tela.botao("Excluir").click();
    await tela.excluir();
    await expect(tela.faixa).toBeVisible();
    await tela.botao("Excluir").click();
    await tela.excluir();
    await expect(tela.recado("Já estava excluído: Zz Some.")).toBeVisible();
    await expect(tela.pg).toHaveURL(/\/contatos\?/);
  });

  test("sair no meio da exclusão diz que está excluindo", async ({ tela, programa }) => {
    const c = await programa.contato("Zz Demora");
    await tela.ficha(c.id);
    const exclusao = await tela.segurar("DELETE", "**/api/v1/contatos/*");
    await tela.botao("Excluir").click();
    await tela.excluir();
    await tela.pg.keyboard.press("Escape");
    await expect(tela.recado("Ainda excluindo. Espere terminar para sair.")).toBeVisible();
    exclusao.soltar();
    await expect(tela.recado("Excluído: Zz Demora.")).toBeVisible();
    await expect(tela.pg).toHaveURL(/\/contatos\?/);
  });

  test("o cadastro cuja resposta se perdeu, e que já excluíram, não volta sozinho", async ({ tela, programa }) => {
    await tela.ficha("novo");
    await tela.perderResposta("POST", "**/api/v1/contatos");
    await tela.campo("nome").fill("Zz Voltou");
    await tela.salvar.click();
    await expect(tela.faixa).toBeVisible();
    const [criado] = await programa.achar("zz voltou");
    await programa.excluir(criado!);
    await tela.salvar.click();
    await tela.botao("Salvar como outro cadastro").waitFor();
    expect(await programa.achar("zz voltou")).toHaveLength(0);
    await tela.botao("Salvar como outro cadastro").click();
    await expect(tela.recado("Salvo.")).toBeVisible();
    expect(await programa.achar("zz voltou")).toHaveLength(1);
  });

  test("a mesma ficha em duas abas: a segunda é avisada, e o digitado fica", async ({ tela, outra, programa }) => {
    const c = await programa.contato("Zz Duas Abas");
    const b = await outra();
    await tela.ficha(c.id);
    await b.ficha(c.id);
    await tela.campo("bairro").fill("da A");
    await tela.salvar.click();
    await expect(tela.recado("Salvo.")).toBeVisible();
    await b.campo("cidade").fill("da B");
    await b.salvar.click();
    await expect(b.faixa).toContainText("Outra pessoa alterou");
    await expect(b.campo("cidade")).toHaveValue("da B");
    expect(await programa.ler(c.id)).toMatchObject({ bairro: "da A", cidade: "" });
  });

  test("Ctrl+S sem mudar nada não grava", async ({ tela, programa }) => {
    const c = await programa.contato("Zz Nada Mudou");
    await tela.ficha(c.id);
    const gravacoes = await tela.segurar("PUT", "**/api/v1/contatos/*");
    await tela.campo("nome").focus();
    await tela.pg.keyboard.press("Control+s");
    await tela.pg.waitForTimeout(300);
    expect(gravacoes.quantos()).toBe(0);
    // e a pessoa continua no campo em que estava
    await expect(tela.campo("nome")).toBeFocused();
  });

  test("o programa cai com a ficha aberta e volta", async ({ tela, programa }) => {
    const c = await programa.contato("Zz Queda");
    await tela.ficha(c.id);
    await tela.pg.context().setOffline(true);
    await tela.campo("bairro").fill("durante a queda");
    await tela.salvar.click();
    await expect(tela.faixa).toContainText("Sem resposta do programa");
    await tela.pg.context().setOffline(false);
    await tela.salvar.click();
    await expect(tela.recado("Salvo.")).toBeVisible();
    expect(await programa.ler(c.id)).toMatchObject({ bairro: "durante a queda" });
  });

  test("o programa que não responde não prende a ficha", async ({ tela, programa }) => {
    const c = await programa.contato("Zz Mudo");
    await tela.pg.clock.install();
    await tela.ficha(c.id);
    await tela.segurar("PUT", "**/api/v1/contatos/*");
    await tela.campo("bairro").fill("x");
    await tela.salvar.click();
    await tela.pg.clock.fastForward(21_000);
    await expect(tela.faixa).toContainText("não dá para saber se gravou");
    await tela.pg.keyboard.press("Escape");
    await tela.pg.clock.fastForward(1_000);
    await expect(tela.dialogo).toContainText("Descartar as alterações?");
  });
});

test.describe("ficha que outra pessoa excluiu", () => {
  test("o digitado se salva como novo, uma vez só", async ({ tela, programa }) => {
    const c = await programa.contato("Zz Excluída");
    await tela.ficha(c.id);
    await tela.campo("logradouro").fill("Endereço que deu trabalho");
    await programa.excluir(c);
    await tela.salvar.click();
    await tela.botao("Salvar como novo").waitFor();
    await expect(tela.campo("logradouro")).toHaveValue("Endereço que deu trabalho");
    // nem a resposta perdida faz dois
    await tela.perderResposta("POST", "**/api/v1/contatos");
    await tela.botao("Salvar como novo").click();
    await expect(tela.faixa).toContainText("Sem resposta do programa");
    await tela.salvar.click();
    await tela.botao("Salvar como novo").click();
    await expect(tela.recado("Salvo.")).toBeVisible();
    const achados = await programa.achar("zz excluida");
    expect(achados).toHaveLength(1);
    expect(achados[0]).toMatchObject({ logradouro: "Endereço que deu trabalho" });
    // e a tela passa a ser a ficha do novo
    await expect(tela.pg).toHaveURL(new RegExp(`/contatos/${achados[0]!.id}$`));
    await expect(tela.salvar).toBeDisabled();
  });

  test("voltar à lista pergunta antes de jogar fora", async ({ tela, programa }) => {
    const c = await programa.contato("Zz Excluída");
    await tela.ficha(c.id);
    await tela.campo("bairro").fill("mudei");
    await programa.excluir(c);
    await tela.salvar.click();
    await tela.botao("Voltar à lista").click();
    await expect(tela.dialogo).toContainText("Descartar as alterações?");
    await tela.dialogo.getByRole("button", { name: "Cancelar" }).click();
    await expect(tela.campo("bairro")).toHaveValue("mudei");
  });
});

test.describe("sair", () => {
  test("voltar no navegador com a ficha mudada pergunta", async ({ tela, programa }) => {
    await programa.contato("Zz Voltar");
    await tela.ir("/contatos?q=zz+voltar");
    await tela.nomes.first().click();
    await tela.campo("bairro").fill("mudei");
    await tela.pg.goBack();
    await expect(tela.dialogo).toBeVisible();
    await tela.dialogo.getByRole("button", { name: "Cancelar" }).click();
    await expect(tela.pg).toHaveURL(/\/contatos\/\d+/);
    await expect(tela.campo("bairro")).toHaveValue("mudei");
  });

  test("F5 com a ficha mudada pergunta", async ({ tela }) => {
    await tela.ficha("novo");
    const perguntas: string[] = [];
    tela.pg.on("dialog", (d) => {
      perguntas.push(d.type());
      void d.accept();
    });
    await tela.campo("nome").click();
    await tela.pg.keyboard.type("Zz F5");
    await tela.pg.reload();
    expect(perguntas).toEqual(["beforeunload"]);
  });

  for (const campo of ["categoria_id", "nome"]) {
    test(`Esc em ${campo} volta para a lista`, async ({ tela }) => {
      await tela.ficha(1);
      await tela.campo(campo).focus();
      await tela.pg.keyboard.press("Escape");
      await expect(tela.pg).toHaveURL(/\/contatos\?/);
    });
  }

  test("Esc na cor da categoria volta para a lista", async ({ tela }) => {
    await tela.ir("/categorias/1");
    await tela.pg.locator('[data-campo="cor"] [role=combobox]').focus();
    await tela.pg.keyboard.press("Escape");
    await expect(tela.pg).toHaveURL(/\/categorias\?/);
  });

  test("Esc com as opções abertas só fecha as opções", async ({ tela }) => {
    await tela.ficha(1);
    await tela.campo("categoria_id").click();
    await tela.pg.locator(".q-menu").waitFor();
    await tela.pg.keyboard.press("Escape");
    await expect(tela.pg.locator(".q-menu")).toHaveCount(0);
    await expect(tela.pg).toHaveURL(/\/contatos\/1$/);
  });
});

test.describe("endereço pelo CEP", () => {
  test("a resposta que demora não escreve por cima do digitado", async ({ tela }) => {
    await tela.ficha("novo");
    const cep = await tela.segurar("GET", "**/ceps/**");
    await tela.campo("cep").fill("13015000");
    await tela.campo("logradouro").fill("Rua que eu digitei, 10");
    cep.soltar();
    await expect(tela.campo("cidade")).toHaveValue("Campinas");
    await expect(tela.campo("logradouro")).toHaveValue("Rua que eu digitei, 10");
  });

  test("outro CEP oferece o endereço, sem trocar o que estava", async ({ tela, programa }) => {
    const c = await programa.contato("Zz Oferta", { cep: "20040020", logradouro: "Rua Osório, 123", cidade: "Niterói", uf: "RJ" });
    await tela.ficha(c.id);
    const cep = await tela.segurar("GET", "**/ceps/**");
    cep.soltar();
    // só a pontuação mudou: nada a procurar
    await tela.campo("cep").fill("20040020");
    await tela.campo("cep").fill("13015-000");
    await tela.botao("Usar o endereço do CEP").waitFor();
    expect(cep.quantos()).toBe(1);
    await expect(tela.campo("logradouro")).toHaveValue("Rua Osório, 123");
    await tela.botao("Usar o endereço do CEP").click();
    await expect(tela.campo("logradouro")).toHaveValue("Rua General Osório");
    await expect(tela.campo("uf")).toHaveValue("SP");
    // o que veio do CEP, o CEP seguinte troca
    await tela.campo("cep").fill("80010-000");
    await expect(tela.campo("cidade")).toHaveValue("Curitiba");
  });

  test("salvar logo depois do CEP espera o endereço", async ({ tela, programa }) => {
    await tela.ficha("novo");
    const cep = await tela.segurar("GET", "**/ceps/**");
    await tela.campo("nome").fill("Zz Rápido");
    await tela.campo("cep").fill("13015000");
    await tela.pg.keyboard.press("Control+s");
    await tela.pg.waitForTimeout(200);
    expect(await programa.achar("zz rapido")).toHaveLength(0);
    cep.soltar();
    await expect(tela.recado("Salvo.")).toBeVisible();
    expect((await programa.achar("zz rapido"))[0]).toMatchObject({ logradouro: "Rua General Osório" });
  });

  test("com outro endereço a caminho, a pessoa decide antes de gravar", async ({ tela, programa }) => {
    const c = await programa.contato("Zz Decide", { cep: "20040020", logradouro: "Rua Osório, 123" });
    await tela.ficha(c.id);
    const cep = await tela.segurar("GET", "**/ceps/**");
    await tela.campo("cep").fill("13015-000");
    await tela.pg.keyboard.press("Control+s");
    cep.soltar();
    await expect(tela.recado("o endereço do CEP é outro")).toBeVisible();
    expect((await programa.ler(c.id)).rev).toBe(c.rev);
    await tela.pg.keyboard.press("Control+s");
    await expect(tela.recado("Salvo.")).toBeVisible();
    expect(await programa.ler(c.id)).toMatchObject({ cep: "13015000", logradouro: "Rua Osório, 123" });
  });
});

test.describe("texto colado", () => {
  test("nome longo demais fica inteiro, com o aviso, e não se grava cortado", async ({ tela, programa }) => {
    await tela.ficha("novo");
    await tela.colar(tela.campo("nome"), `Zz${"a".repeat(198)}`);
    await expect(tela.pg.locator('[data-campo="nome"]')).toContainText("até 120 letras, e aqui há 200");
    expect(await tela.campo("nome").inputValue()).toHaveLength(200);
    await tela.salvar.click();
    await expect(tela.pg.locator('[data-campo="nome"]')).toContainText("O nome pode ter até 120 letras.");
    expect(await programa.achar("zzaaa")).toHaveLength(0);
  });

  test("espaço em volta da UF sai sozinho", async ({ tela, programa }) => {
    await tela.ficha("novo");
    await tela.campo("nome").fill("Zz Uf");
    await tela.colar(tela.campo("uf"), " SP ");
    await expect(tela.pg.locator('[data-campo="uf"]')).not.toContainText("letras");
    await tela.campo("nome").focus();
    await expect(tela.campo("uf")).toHaveValue("SP");
    await tela.salvar.click();
    await expect(tela.recado("Salvo.")).toBeVisible();
    expect((await programa.achar("zz uf"))[0]).toMatchObject({ uf: "SP" });
  });

  test("telefone como o celular copia", async ({ tela, programa }) => {
    await tela.ficha("novo");
    await tela.campo("nome").fill("Zz Mais55");
    await tela.colar(tela.campo("telefone"), "+55 (11) 90000-0001");
    await tela.salvar.click();
    await expect(tela.recado("Salvo.")).toBeVisible();
    expect((await programa.achar("zz mais55"))[0]).toMatchObject({ telefone: "11900000001" });
  });

  test("nome só de invisíveis é recusado no campo", async ({ tela }) => {
    await tela.ficha("novo");
    await tela.campo("nome").fill("\u200b\u3164\u200b");
    await tela.salvar.click();
    await expect(tela.pg.locator('[data-campo="nome"]')).toContainText("pelo menos 2 letras");
    await expect(tela.campo("nome")).toBeFocused();
  });
});

test.describe("tela baixa", () => {
  test.use({ viewport: { width: 1024, height: 480 } });

  test("o conflito aparece com a ficha rolada", async ({ tela, programa }) => {
    const c = await programa.contato("Zz Rolada");
    await tela.ficha(c.id);
    await tela.campo("bairro").fill("x");
    await programa.alterar(c, { cidade: "de fora" });
    await tela.salvar.scrollIntoViewIfNeeded();
    await tela.salvar.click();
    await tela.faixa.waitFor();
    await tela.aVista(tela.faixa);
  });
});
