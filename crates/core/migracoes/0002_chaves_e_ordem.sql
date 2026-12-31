-- A `chave` de quem foi excluido: a repeticao atrasada do pedido de criacao nao traz o registro de volta.
CREATE TABLE chaves_excluidas (
    cadastro TEXT NOT NULL CHECK (cadastro IN ('contatos', 'categorias')),
    chave    TEXT NOT NULL,
    PRIMARY KEY (cadastro, chave)
) STRICT;

-- A lista de uma categoria ja' sai na ordem, sem ordenar tudo a cada pagina.
DROP INDEX contatos_categoria;
CREATE INDEX contatos_categoria ON contatos (categoria_id, nome_busca, id);

-- O texto de procurar ficava com um espaco a mais quando havia um acento solto ao lado dele. As tres trocas juntam qualquer
-- quantidade de espacos num so'. Duas categorias que so' se distinguiam por isso ficam como estao: o nome nao pode repetir.
UPDATE contatos SET nome_busca = trim(replace(replace(replace(nome_busca, ' ', ' |'), '| ', ''), ' |', ' '))
WHERE (instr(nome_busca, '  ') > 0 OR nome_busca <> trim(nome_busca)) AND instr(nome_busca, '|') = 0;
UPDATE contatos SET cidade_busca = trim(replace(replace(replace(cidade_busca, ' ', ' |'), '| ', ''), ' |', ' '))
WHERE (instr(cidade_busca, '  ') > 0 OR cidade_busca <> trim(cidade_busca)) AND instr(cidade_busca, '|') = 0;
UPDATE OR IGNORE categorias SET nome_busca = trim(replace(replace(replace(nome_busca, ' ', ' |'), '| ', ''), ' |', ' '))
WHERE (instr(nome_busca, '  ') > 0 OR nome_busca <> trim(nome_busca)) AND instr(nome_busca, '|') = 0;
