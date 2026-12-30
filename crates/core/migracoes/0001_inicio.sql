-- `nome_busca` e `cidade_busca` guardam o texto sem acento e em minusculas: servem para procurar, ordenar e impedir nome
-- repetido. Quem preenche e' o programa, sempre junto com o campo original.
-- `chave` e' o identificador que a tela sorteia ao abrir a ficha nova: repetir o pedido nao grava de novo.
-- `rev` sobe a cada alteracao: quem grava em cima de uma versao antiga e' recusado.
CREATE TABLE categorias (
    id         INTEGER PRIMARY KEY AUTOINCREMENT,
    nome       TEXT    NOT NULL CHECK (length(nome) BETWEEN 2 AND 60),
    nome_busca TEXT    NOT NULL UNIQUE,
    cor        TEXT    NOT NULL CHECK (cor IN ('acento', 'marca', 'ok', 'alerta', 'ruim')),
    ativa      INTEGER NOT NULL CHECK (ativa IN (0, 1)),
    chave      TEXT    UNIQUE,
    rev        INTEGER NOT NULL DEFAULT 1
) STRICT;

CREATE TABLE contatos (
    id           INTEGER PRIMARY KEY AUTOINCREMENT,
    nome         TEXT    NOT NULL CHECK (length(nome) BETWEEN 2 AND 120),
    nome_busca   TEXT    NOT NULL,
    telefone     TEXT    NOT NULL CHECK (length(telefone) IN (0, 10, 11)),
    cep          TEXT    NOT NULL CHECK (length(cep) IN (0, 8)),
    logradouro   TEXT    NOT NULL,
    bairro       TEXT    NOT NULL,
    cidade       TEXT    NOT NULL,
    cidade_busca TEXT    NOT NULL,
    uf           TEXT    NOT NULL CHECK (length(uf) IN (0, 2)),
    categoria_id INTEGER REFERENCES categorias (id) ON DELETE RESTRICT,
    ativo        INTEGER NOT NULL CHECK (ativo IN (0, 1)),
    chave        TEXT    UNIQUE,
    rev          INTEGER NOT NULL DEFAULT 1
) STRICT;
CREATE INDEX contatos_ordem ON contatos (nome_busca, id);
CREATE INDEX contatos_categoria ON contatos (categoria_id);

CREATE TABLE ceps (
    cep        TEXT PRIMARY KEY CHECK (length(cep) = 8),
    logradouro TEXT NOT NULL,
    bairro     TEXT NOT NULL,
    cidade     TEXT NOT NULL,
    uf         TEXT NOT NULL CHECK (length(uf) = 2)
) STRICT;

CREATE TABLE parametros (
    chave TEXT PRIMARY KEY,
    valor TEXT    NOT NULL,
    rev   INTEGER NOT NULL DEFAULT 1
) STRICT;

-- Marca que os dados de exemplo ja' entraram: quem apagar tudo nao os ve voltar.
CREATE TABLE sementes (
    nome TEXT PRIMARY KEY
) STRICT;
