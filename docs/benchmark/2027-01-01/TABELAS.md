# Todas as tabelas

Saída de `mockcf-medida tabela`, um grupo de testes por vez. O texto está em [BENCHMARK.pt-BR.md](../../BENCHMARK.pt-BR.md).

## Linux, regras

Linux (Ubuntu 26.04), AMD EPYC 7763 64-Core Processor, 4 núcleos, 16 GB.

| teste | medida | Rust | Blood | resultado |
|---|---|---:|---:|---|
| regra limpar | cada chamada (ns) | 197 (196 a 201) | 401 (396 a 404) | **Rust**, 2,04x |
| regra chave_busca | cada chamada (ns) | 469 (464 a 479) | 737 (726 a 768) | **Rust**, 1,57x |
| regra nome | cada chamada (ns) | 110 (109 a 113) | 169 (168 a 172) | **Rust**, 1,54x |
| regra telefone | cada chamada (ns) | 758 (752 a 766) | 1266 (1255 a 1285) | **Rust**, 1,67x |
| regra cep | cada chamada (ns) | 486 (483 a 489) | 797 (787 a 849) | **Rust**, 1,64x |
| regra recortar | cada chamada (ns) | 1,45 (1,45 a 1,47) | 0,964 (0,962 a 1,01) | **Blood**, 1,50x |

## Linux, http

Linux (Ubuntu 26.04), AMD EPYC 9V45 96-Core Processor, 4 núcleos, 16 GB.

| teste | medida | Rust | Blood | resultado |
|---|---|---:|---:|---|
| saúde [50000] | p50 (ms) | 0,027 (0,027 a 0,030) | 0,023 (0,023 a 0,025) | **Blood**, 1,16x |
| saúde [50000] | p95 (ms) | 0,030 (0,028 a 0,164) | 0,025 (0,024 a 0,027) | **Blood**, 1,23x |
| saúde [50000] | p99 (ms) | 0,037 (0,035 a 0,286) | 0,033 (0,031 a 0,036) | **Blood**, 1,13x |
| dicionário [50000] | p50 (ms) | 0,033 (0,032 a 0,035) | 0,026 (0,026 a 0,028) | **Blood**, 1,24x |
| dicionário [50000] | p95 (ms) | 0,037 (0,034 a 0,044) | 0,028 (0,027 a 0,029) | **Blood**, 1,31x |
| dicionário [50000] | p99 (ms) | 0,044 (0,041 a 0,051) | 0,036 (0,033 a 0,040) | **Blood**, 1,23x |
| saúde [50000], 15 pessoas sem pausa | p50 (ms) | 0,098 (0,096 a 0,102) | 0,147 (0,145 a 0,152) | **Rust**, 1,50x |
| saúde [50000], 15 pessoas sem pausa | p95 (ms) | 0,188 (0,185 a 0,198) | 0,290 (0,285 a 0,298) | **Rust**, 1,54x |
| saúde [50000], 15 pessoas sem pausa | p99 (ms) | 0,455 (0,342 a 0,502) | 0,308 (0,301 a 0,315) | **Blood**, 1,48x |
| saúde [50000], 15 pessoas sem pausa | pedidos por segundo | 136233 (131645 a 139166) | 94300 (91841 a 96009) | **Rust**, 1,44x |
| saúde [50000], 15 pessoas sem pausa | processador por pedido (ms) | 0,017 (0,016 a 0,017) | 0,011 (0,010 a 0,011) | **Blood**, 1,58x |
| dicionário [50000], 15 pessoas sem pausa | p50 (ms) | 0,135 (0,133 a 0,141) | 0,191 (0,189 a 0,194) | **Rust**, 1,42x |
| dicionário [50000], 15 pessoas sem pausa | p95 (ms) | 0,223 (0,220 a 0,234) | 0,374 (0,371 a 0,383) | **Rust**, 1,68x |
| dicionário [50000], 15 pessoas sem pausa | p99 (ms) | 0,408 (0,345 a 0,505) | 0,399 (0,394 a 0,427) | empate |
| dicionário [50000], 15 pessoas sem pausa | pedidos por segundo | 105219 (101482 a 106336) | 73054 (70816 a 73931) | **Rust**, 1,44x |
| dicionário [50000], 15 pessoas sem pausa | processador por pedido (ms) | 0,027 (0,026 a 0,028) | 0,014 (0,014 a 0,014) | **Blood**, 1,95x |

## Linux, leitura

Linux (Ubuntu 26.04), AMD EPYC 9V45 96-Core Processor, 4 núcleos, 16 GB.

| teste | medida | Rust | Blood | resultado |
|---|---|---:|---:|---|
| abrir o programa [1000] | até a 1ª resposta (ms) | 27,0 (26,2 a 27,7) | 2,91 (2,85 a 3,03) | **Blood**, 9,27x |
| parado [1000] | memória (MB) | 12,7 (12,6 a 12,8) | 9,16 (9,02 a 9,19) | **Blood**, 1,38x |
| primeira página [1000] | p50 (ms) | 0,277 (0,267 a 0,298) | 0,349 (0,339 a 0,364) | **Rust**, 1,26x |
| primeira página [1000] | p95 (ms) | 0,317 (0,306 a 0,329) | 0,368 (0,358 a 0,387) | **Rust**, 1,16x |
| primeira página [1000] | p99 (ms) | 0,333 (0,324 a 0,349) | 0,383 (0,372 a 0,411) | **Rust**, 1,15x |
| última página [1000] | p50 (ms) | 0,376 (0,355 a 0,396) | 0,839 (0,819 a 0,856) | **Rust**, 2,23x |
| última página [1000] | p95 (ms) | 0,428 (0,412 a 0,444) | 0,871 (0,852 a 1,97) | **Rust**, 2,04x |
| última página [1000] | p99 (ms) | 0,463 (0,437 a 0,473) | 0,902 (0,868 a 2,42) | **Rust**, 1,95x |
| busca por nome [1000] | p50 (ms) | 0,372 (0,359 a 0,382) | 0,483 (0,470 a 0,512) | **Rust**, 1,30x |
| busca por nome [1000] | p95 (ms) | 0,428 (0,411 a 0,450) | 0,503 (0,489 a 1,20) | **Rust**, 1,17x |
| busca por nome [1000] | p99 (ms) | 0,454 (0,429 a 1,44) | 0,520 (0,504 a 1,49) | **Rust**, 1,15x |
| busca por telefone [1000] | p50 (ms) | 0,501 (0,486 a 0,516) | 0,584 (0,565 a 0,603) | **Rust**, 1,17x |
| busca por telefone [1000] | p95 (ms) | 0,539 (0,519 a 0,768) | 0,609 (0,582 a 0,646) | **Rust**, 1,13x |
| busca por telefone [1000] | p99 (ms) | 0,570 (0,549 a 1,80) | 0,639 (0,590 a 0,667) | empate |
| busca sem resultado [1000] | p50 (ms) | 0,395 (0,385 a 0,414) | 0,451 (0,434 a 0,465) | **Rust**, 1,14x |
| busca sem resultado [1000] | p95 (ms) | 0,429 (0,421 a 0,447) | 0,471 (0,451 a 0,484) | empate |
| busca sem resultado [1000] | p99 (ms) | 0,456 (0,437 a 0,474) | 0,488 (0,458 a 0,503) | empate |
| uma ficha [1000] | p50 (ms) | 0,096 (0,092 a 0,100) | 0,035 (0,033 a 0,038) | **Blood**, 2,77x |
| uma ficha [1000] | p95 (ms) | 0,113 (0,110 a 0,119) | 0,037 (0,035 a 0,045) | **Blood**, 3,02x |
| uma ficha [1000] | p99 (ms) | 0,124 (0,120 a 0,129) | 0,048 (0,043 a 0,055) | **Blood**, 2,59x |
| vizinhos da ficha [1000] | p50 (ms) | 1,17 (1,09 a 1,20) | 0,519 (0,507 a 0,544) | **Blood**, 2,25x |
| vizinhos da ficha [1000] | p95 (ms) | 1,23 (1,17 a 1,29) | 0,540 (0,525 a 0,558) | **Blood**, 2,28x |
| vizinhos da ficha [1000] | p99 (ms) | 1,27 (1,20 a 1,50) | 0,558 (0,538 a 0,574) | **Blood**, 2,28x |
| resumo [1000] | p50 (ms) | 0,125 (0,122 a 0,130) | 0,077 (0,072 a 0,079) | **Blood**, 1,63x |
| resumo [1000] | p95 (ms) | 0,141 (0,137 a 0,150) | 0,092 (0,081 a 0,094) | **Blood**, 1,54x |
| resumo [1000] | p99 (ms) | 0,151 (0,145 a 0,167) | 0,097 (0,087 a 0,098) | **Blood**, 1,56x |
| lendo [1000] | memória no pico (MB) | 14,4 (14,2 a 15,0) | 10,9 (10,9 a 11,0) | **Blood**, 1,32x |
| abrir o programa [50000] | até a 1ª resposta (ms) | 27,0 (26,6 a 28,0) | 12,5 (11,8 a 12,9) | **Blood**, 2,17x |
| parado [50000] | memória (MB) | 12,7 (12,6 a 12,8) | 9,14 (9,02 a 9,21) | **Blood**, 1,39x |
| primeira página [50000] | p50 (ms) | 0,540 (0,528 a 0,566) | 12,5 (12,0 a 13,1) | **Rust**, 23,0x |
| primeira página [50000] | p95 (ms) | 0,590 (0,568 a 0,673) | 13,3 (12,8 a 13,6) | **Rust**, 22,6x |
| primeira página [50000] | p99 (ms) | 0,613 (0,578 a 2,09) | 13,8 (13,5 a 20,8) | **Rust**, 22,6x |
| última página [50000] | p50 (ms) | 32,2 (31,5 a 33,3) | 73,9 (69,8 a 77,0) | **Rust**, 2,29x |
| última página [50000] | p95 (ms) | 33,7 (33,0 a 35,0) | 77,9 (71,9 a 83,8) | **Rust**, 2,31x |
| última página [50000] | p99 (ms) | 36,9 (33,5 a 49,5) |  | sem veredito, de 10 rodadas: Blood 0 |
| busca por nome [50000] | p50 (ms) | 5,59 (5,41 a 7,56) | 20,5 (19,8 a 20,8) | **Rust**, 3,67x |
| busca por nome [50000] | p95 (ms) | 5,79 (5,59 a 7,79) | 21,2 (20,5 a 21,6) | **Rust**, 3,67x |
| busca por nome [50000] | p99 (ms) | 5,95 (5,71 a 10,3) | 22,5 (20,9 a 28,0) | **Rust**, 3,78x |
| busca por telefone [50000] | p50 (ms) | 41,2 (40,3 a 49,4) | 26,8 (26,1 a 27,7) | **Blood**, 1,54x |
| busca por telefone [50000] | p95 (ms) | 43,3 (41,4 a 53,0) | 27,9 (26,8 a 28,8) | **Blood**, 1,55x |
| busca por telefone [50000] | p99 (ms) | 44,3 (42,5 a 62,8) | 28,9 (28,1 a 38,5) | **Blood**, 1,53x |
| busca sem resultado [50000] | p50 (ms) | 36,9 (35,9 a 40,9) | 20,2 (19,7 a 20,8) | **Blood**, 1,82x |
| busca sem resultado [50000] | p95 (ms) | 38,3 (37,0 a 42,4) | 21,3 (20,8 a 21,8) | **Blood**, 1,80x |
| busca sem resultado [50000] | p99 (ms) | 39,4 (38,0 a 58,8) | 25,5 (21,3 a 31,8) | **Blood**, 1,54x |
| uma ficha [50000] | p50 (ms) | 0,095 (0,091 a 0,101) | 0,036 (0,033 a 0,038) | **Blood**, 2,68x |
| uma ficha [50000] | p95 (ms) | 0,111 (0,106 a 0,118) | 0,039 (0,035 a 0,046) | **Blood**, 2,86x |
| uma ficha [50000] | p99 (ms) | 0,122 (0,118 a 0,129) | 0,050 (0,042 a 0,054) | **Blood**, 2,44x |
| vizinhos da ficha [50000] | p50 (ms) | 47,3 (45,2 a 51,1) | 34,9 (31,2 a 36,2) | **Blood**, 1,36x |
| vizinhos da ficha [50000] | p95 (ms) | 49,2 (47,3 a 53,5) | 37,4 (32,3 a 43,9) | **Blood**, 1,32x |
| vizinhos da ficha [50000] | p99 (ms) | 50,5 (48,5 a 70,9) | 40,9 (35,2 a 57,7) | sem veredito, de 10 rodadas: Rust 9 |
| resumo [50000] | p50 (ms) | 2,30 (2,23 a 2,43) | 1,81 (1,78 a 1,89) | **Blood**, 1,27x |
| resumo [50000] | p95 (ms) | 2,40 (2,28 a 2,62) | 1,87 (1,81 a 1,94) | **Blood**, 1,28x |
| resumo [50000] | p99 (ms) | 2,46 (2,33 a 3,48) | 1,89 (1,82 a 1,97) | **Blood**, 1,30x |
| lendo [50000] | memória no pico (MB) | 28,8 (28,7 a 36,0) | 65,8 (65,8 a 65,9) | **Rust**, 2,29x |

## Linux, entrada

Linux (Ubuntu 26.04), AMD EPYC 9V74 80-Core Processor, 4 núcleos, 16 GB.

| teste | medida | Rust | Blood | resultado |
|---|---|---:|---:|---|
| criar, uma pessoa [50000] | p50 (ms) | 0,588 (0,567 a 0,686) | 0,438 (0,404 a 0,647) | **Blood**, 1,34x |
| criar, uma pessoa [50000] | p95 (ms) | 0,773 (0,662 a 1,35) | 0,671 (0,518 a 17,9) | empate |
| criar, uma pessoa [50000] | p99 (ms) | 7,08 (1,20 a 18,7) | 8,04 (1,38 a 108) | empate |
| alterar, uma pessoa [50000] | p50 (ms) | 0,458 (0,431 a 0,556) | 0,388 (0,360 a 0,460) | **Blood**, 1,18x |
| alterar, uma pessoa [50000] | p95 (ms) | 0,581 (0,557 a 0,945) | 0,484 (0,425 a 1,41) | empate |
| alterar, uma pessoa [50000] | p99 (ms) | 1,61 (0,866 a 6,32) | 1,66 (0,604 a 14,2) | não vale: Rust contra ele mesmo deu 5,39x |
| entrar com 2000 contatos [50000], 8 pessoas | total (s) | 1,27 (1,17 a 2,00) | 1,10 (0,897 a 3,14) | empate |
| depois da entrada [50000] | banco no disco (MB) | 14,3 (14,3 a 14,3) | 11,0 (11,0 a 11,1) | **Blood**, 1,30x |

## Linux, pessoas

Linux (Ubuntu 26.04), AMD EPYC 9V74 80-Core Processor, 4 núcleos, 16 GB.

| teste | medida | Rust | Blood | resultado |
|---|---|---:|---:|---|
| uso real, 1 pessoa [50000] | p50 (ms) | 1,90 (1,82 a 2,12) | 22,6 (22,0 a 23,2) | **Rust**, 11,9x |
| uso real, 1 pessoa [50000] | p95 (ms) | 69,1 (68,5 a 70,9) | 53,8 (50,9 a 69,0) | **Blood**, 1,28x |
| uso real, 1 pessoa [50000] | processador por pedido (ms) | 8,75 (7,92 a 9,58) | 20,9 (20,0 a 21,8) | **Rust**, 2,39x |
| uso real, 5 pessoas [50000] | p50 (ms) | 1,78 (1,70 a 1,86) | 22,1 (21,4 a 22,9) | **Rust**, 12,4x |
| uso real, 5 pessoas [50000] | p95 (ms) | 70,0 (68,9 a 70,5) | 56,1 (52,0 a 89,4) | empate |
| uso real, 5 pessoas [50000] | p99 (ms) | 74,1 (72,4 a 78,4) | 74,9 (65,4 a 270) | empate |
| uso real, 5 pessoas [50000] | processador por pedido (ms) | 7,71 (7,50 a 7,83) | 17,0 (15,9 a 17,4) | **Rust**, 2,20x |
| uso real, 15 pessoas [50000] | p50 (ms) | 1,68 (1,59 a 1,90) | 59,9 (49,9 a 65,4) | **Rust**, 35,6x |
| uso real, 15 pessoas [50000] | p95 (ms) | 71,4 (70,8 a 73,7) | 151 (137 a 305) | **Rust**, 2,12x |
| uso real, 15 pessoas [50000] | p99 (ms) | 79,7 (75,9 a 178) | 187 (154 a 513) | **Rust**, 2,35x |
| uso real, 15 pessoas [50000] | processador por pedido (ms) | 8,34 (7,85 a 8,58) | 15,7 (15,0 a 16,0) | **Rust**, 1,89x |
| uso real, 50 pessoas [50000] | p50 (ms) | 7,51 (4,15 a 9,24) | 600 (567 a 629) | **Rust**, 79,9x |
| uso real, 50 pessoas [50000] | p95 (ms) | 120 (112 a 187) | 1418 (1301 a 1455) | **Rust**, 11,8x |
| uso real, 50 pessoas [50000] | p99 (ms) | 187 (150 a 254) | 1517 (1394 a 1619) | **Rust**, 8,11x |
| uso real, 50 pessoas [50000] | processador por pedido (ms) | 11,6 (11,4 a 12,0) | 18,1 (17,6 a 18,4) | **Rust**, 1,55x |
| no limite, 1 pessoa [50000] | p50 (ms) | 1,57 (1,54 a 1,64) | 20,8 (20,1 a 21,1) | **Rust**, 13,2x |
| no limite, 1 pessoa [50000] | p95 (ms) | 69,5 (68,8 a 70,5) | 49,8 (48,0 a 55,3) | **Blood**, 1,40x |
| no limite, 1 pessoa [50000] | p99 (ms) | 71,0 (70,3 a 73,0) | 53,3 (52,1 a 58,2) | **Blood**, 1,33x |
| no limite, 1 pessoa [50000] | pedidos por segundo | 108 (101 a 111) | 57,5 (54,4 a 59,0) | **Rust**, 1,88x |
| no limite, 1 pessoa [50000] | processador por pedido (ms) | 9,10 (8,53 a 9,28) | 17,2 (16,8 a 17,9) | **Rust**, 1,89x |
| no limite, 5 pessoas [50000] | p50 (ms) | 4,66 (4,36 a 5,32) | 79,3 (77,7 a 81,1) | **Rust**, 17,0x |
| no limite, 5 pessoas [50000] | p95 (ms) | 114 (113 a 118) | 173 (165 a 183) | **Rust**, 1,52x |
| no limite, 5 pessoas [50000] | p99 (ms) | 121 (119 a 131) | 224 (206 a 288) | **Rust**, 1,85x |
| no limite, 5 pessoas [50000] | pedidos por segundo | 286 (254 a 294) | 57,3 (54,4 a 58,8) | **Rust**, 4,99x |
| no limite, 5 pessoas [50000] | processador por pedido (ms) | 13,3 (13,2 a 14,4) | 17,4 (16,7 a 17,7) | **Rust**, 1,30x |
| no limite, 15 pessoas [50000] | p50 (ms) | 50,7 (49,2 a 55,9) | 227 (220 a 239) | **Rust**, 4,48x |
| no limite, 15 pessoas [50000] | p95 (ms) | 154 (146 a 162) | 415 (399 a 437) | **Rust**, 2,69x |
| no limite, 15 pessoas [50000] | p99 (ms) | 208 (192 a 403) | 532 (486 a 557) | **Rust**, 2,55x |
| no limite, 15 pessoas [50000] | pedidos por segundo | 229 (213 a 238) | 61,2 (60,0 a 63,2) | **Rust**, 3,74x |
| no limite, 15 pessoas [50000] | processador por pedido (ms) | 16,7 (16,3 a 16,9) | 15,9 (15,6 a 16,4) | empate |
| no limite, 50 pessoas [50000] | p50 (ms) | 198 (191 a 205) | 883 (831 a 926) | **Rust**, 4,46x |
| no limite, 50 pessoas [50000] | p95 (ms) | 401 (373 a 425) | 1054 (973 a 1180) | **Rust**, 2,63x |
| no limite, 50 pessoas [50000] | p99 (ms) | 487 (448 a 521) | 1722 (1575 a 1785) | **Rust**, 3,54x |
| no limite, 50 pessoas [50000] | pedidos por segundo | 256 (246 a 261) | 56,1 (53,0 a 60,2) | **Rust**, 4,57x |
| no limite, 50 pessoas [50000] | processador por pedido (ms) | 15,1 (14,8 a 15,4) | 17,7 (16,5 a 18,3) | **Rust**, 1,17x |
| com gente usando [50000] | memória no pico (MB) | 48,5 (48,3 a 48,9) | 55,4 (55,0 a 55,5) | **Rust**, 1,14x |
| depois do uso [50000] | memória (MB) | 47,2 (42,0 a 47,7) | 55,4 (55,0 a 55,5) | **Rust**, 1,18x |
| uso real, 15 pessoas, um núcleo [50000] | p50 (ms) | 2,19 (2,07 a 2,33) | 59,6 (48,6 a 66,1) | **Rust**, 27,2x |
| uso real, 15 pessoas, um núcleo [50000] | p95 (ms) | 88,1 (86,4 a 93,9) | 151 (130 a 168) | **Rust**, 1,72x |
| uso real, 15 pessoas, um núcleo [50000] | p99 (ms) | 183 (143 a 220) | 171 (149 a 203) | empate |
| uso real, 15 pessoas, um núcleo [50000] | processador por pedido (ms) | 7,67 (7,58 a 7,77) | 15,7 (15,1 a 16,2) | **Rust**, 2,04x |
| no limite, 15 pessoas, um núcleo [50000] | p50 (ms) | 99,4 (91,9 a 109) | 233 (217 a 241) | **Rust**, 2,34x |
| no limite, 15 pessoas, um núcleo [50000] | p95 (ms) | 347 (337 a 395) | 416 (398 a 501) | **Rust**, 1,20x |
| no limite, 15 pessoas, um núcleo [50000] | p99 (ms) | 456 (413 a 566) | 524 (483 a 697) | **Rust**, 1,15x |
| no limite, 15 pessoas, um núcleo [50000] | pedidos por segundo | 110 (106 a 115) | 62,1 (54,8 a 65,6) | **Rust**, 1,77x |
| no limite, 15 pessoas, um núcleo [50000] | processador por pedido (ms) | 9,10 (8,71 a 9,38) | 15,9 (15,2 a 16,1) | **Rust**, 1,74x |

## Windows, regras

Windows Server 2025 Datacenter, AMD EPYC 7763 64-Core Processor, 4 núcleos, 16 GB.

| teste | medida | Rust | Blood | resultado |
|---|---|---:|---:|---|
| regra limpar | cada chamada (ns) | 258 (250 a 286) | 413 (408 a 419) | **Rust**, 1,60x |
| regra chave_busca | cada chamada (ns) | 620 (608 a 669) | 756 (745 a 766) | **Rust**, 1,22x |
| regra nome | cada chamada (ns) | 218 (216 a 230) | 183 (182 a 185) | **Blood**, 1,20x |
| regra telefone | cada chamada (ns) | 1151 (1141 a 1252) | 1344 (1336 a 1353) | **Rust**, 1,17x |
| regra cep | cada chamada (ns) | 742 (732 a 803) | 821 (814 a 843) | **Rust**, 1,11x |
| regra recortar | cada chamada (ns) | 1,46 (1,46 a 1,49) | 0,975 (0,970 a 1,02) | **Blood**, 1,50x |

## Windows, http

Windows Server 2025 Datacenter, INTEL(R) XEON(R) PLATINUM 8573C, 4 núcleos, 16 GB.

| teste | medida | Rust | Blood | resultado |
|---|---|---:|---:|---|
| saúde [50000] | p50 (ms) | 0,062 (0,060 a 0,067) | 0,047 (0,045 a 0,053) | **Blood**, 1,34x |
| saúde [50000] | p95 (ms) | 0,084 (0,066 a 0,108) | 0,061 (0,056 a 0,076) | **Blood**, 1,37x |
| saúde [50000] | p99 (ms) | 0,108 (0,093 a 0,151) | 0,081 (0,069 a 0,101) | **Blood**, 1,34x |
| dicionário [50000] | p50 (ms) | 0,074 (0,070 a 0,080) | 0,052 (0,051 a 0,055) | **Blood**, 1,41x |
| dicionário [50000] | p95 (ms) | 0,094 (0,088 a 0,140) | 0,068 (0,062 a 0,085) | **Blood**, 1,39x |
| dicionário [50000] | p99 (ms) | 0,126 (0,106 a 0,169) | 0,082 (0,076 a 0,117) | **Blood**, 1,54x |
| saúde [50000], 15 pessoas sem pausa | p50 (ms) | 0,224 (0,218 a 0,232) | 0,301 (0,299 a 0,305) | **Rust**, 1,34x |
| saúde [50000], 15 pessoas sem pausa | p95 (ms) | 0,402 (0,393 a 0,417) | 0,369 (0,366 a 0,495) | empate |
| saúde [50000], 15 pessoas sem pausa | p99 (ms) | 0,503 (0,487 a 0,520) | 0,433 (0,419 a 0,639) | **Blood**, 1,16x |
| saúde [50000], 15 pessoas sem pausa | pedidos por segundo | 41302 (40214 a 42375) | 47570 (44587 a 47941) | **Blood**, 1,15x |
| saúde [50000], 15 pessoas sem pausa | processador por pedido (ms) | 0,068 (0,065 a 0,071) | 0,021 (0,020 a 0,022) | **Blood**, 3,26x |
| dicionário [50000], 15 pessoas sem pausa | p50 (ms) | 0,242 (0,230 a 0,248) | 0,383 (0,377 a 0,411) | **Rust**, 1,58x |
| dicionário [50000], 15 pessoas sem pausa | p95 (ms) | 0,416 (0,406 a 0,429) | 0,440 (0,434 a 0,927) | empate |
| dicionário [50000], 15 pessoas sem pausa | p99 (ms) | 0,526 (0,513 a 0,536) | 0,521 (0,503 a 2,00) | empate |
| dicionário [50000], 15 pessoas sem pausa | pedidos por segundo | 36207 (35357 a 36695) | 38229 (29667 a 38545) | empate |
| dicionário [50000], 15 pessoas sem pausa | processador por pedido (ms) | 0,079 (0,077 a 0,083) | 0,026 (0,026 a 0,030) | **Blood**, 3,06x |

## Windows, leitura

Windows Server 2025 Datacenter, INTEL(R) XEON(R) PLATINUM 8573C, 4 núcleos, 16 GB.

| teste | medida | Rust | Blood | resultado |
|---|---|---:|---:|---|
| abrir o programa [1000] | até a 1ª resposta (ms) | 50,9 (46,2 a 429) | 20,5 (17,4 a 25,9) | **Blood**, 2,48x |
| parado [1000] | memória (MB) | 10,2 (10,2 a 10,3) | 9,28 (9,27 a 9,30) | **Blood**, 1,10x |
| primeira página [1000] | p50 (ms) | 0,579 (0,563 a 0,646) | 2,15 (2,12 a 2,18) | **Rust**, 3,72x |
| primeira página [1000] | p95 (ms) | 0,666 (0,646 a 1,74) | 2,41 (2,34 a 2,90) | **Rust**, 3,62x |
| primeira página [1000] | p99 (ms) | 0,721 (0,681 a 2,45) | 2,61 (2,47 a 3,54) | **Rust**, 3,62x |
| última página [1000] | p50 (ms) | 0,768 (0,759 a 0,854) | 2,99 (2,96 a 3,02) | **Rust**, 3,89x |
| última página [1000] | p95 (ms) | 0,905 (0,841 a 2,06) | 3,29 (3,19 a 3,75) | **Rust**, 3,64x |
| última página [1000] | p99 (ms) | 0,985 (0,887 a 2,63) | 3,61 (3,45 a 4,74) | **Rust**, 3,67x |
| busca por nome [1000] | p50 (ms) | 0,750 (0,739 a 0,788) | 2,38 (2,37 a 2,45) | **Rust**, 3,17x |
| busca por nome [1000] | p95 (ms) | 0,859 (0,822 a 1,03) | 2,62 (2,58 a 2,91) | **Rust**, 3,05x |
| busca por nome [1000] | p99 (ms) | 0,922 (0,865 a 1,20) | 2,94 (2,75 a 3,36) | **Rust**, 3,19x |
| busca por telefone [1000] | p50 (ms) | 0,940 (0,918 a 0,980) | 1,83 (1,81 a 1,86) | **Rust**, 1,95x |
| busca por telefone [1000] | p95 (ms) | 1,09 (0,996 a 1,37) | 2,06 (2,00 a 2,45) | **Rust**, 1,90x |
| busca por telefone [1000] | p99 (ms) | 1,19 (1,06 a 1,61) | 2,26 (2,12 a 3,20) | **Rust**, 1,89x |
| busca sem resultado [1000] | p50 (ms) | 0,789 (0,784 a 0,819) | 1,56 (1,54 a 1,58) | **Rust**, 1,97x |
| busca sem resultado [1000] | p95 (ms) | 0,882 (0,869 a 1,09) | 1,78 (1,72 a 2,07) | **Rust**, 2,02x |
| busca sem resultado [1000] | p99 (ms) | 0,949 (0,911 a 1,33) | 1,93 (1,78 a 2,88) | **Rust**, 2,04x |
| uma ficha [1000] | p50 (ms) | 0,228 (0,207 a 0,234) | 0,562 (0,554 a 0,591) | **Rust**, 2,47x |
| uma ficha [1000] | p95 (ms) | 0,284 (0,267 a 0,319) | 0,655 (0,635 a 0,819) | **Rust**, 2,31x |
| uma ficha [1000] | p99 (ms) | 0,315 (0,308 a 0,380) | 0,817 (0,728 a 1,17) | **Rust**, 2,60x |
| vizinhos da ficha [1000] | p50 (ms) | 2,10 (2,09 a 2,17) | 1,87 (1,84 a 2,00) | **Blood**, 1,12x |
| vizinhos da ficha [1000] | p95 (ms) | 2,28 (2,18 a 3,93) | 2,06 (1,99 a 2,48) | **Blood**, 1,11x |
| vizinhos da ficha [1000] | p99 (ms) | 2,43 (2,31 a 6,67) | 2,27 (2,06 a 2,95) | empate |
| resumo [1000] | p50 (ms) | 0,313 (0,301 a 0,329) | 0,446 (0,438 a 0,486) | **Rust**, 1,42x |
| resumo [1000] | p95 (ms) | 0,383 (0,370 a 0,691) | 0,573 (0,526 a 0,693) | **Rust**, 1,49x |
| resumo [1000] | p99 (ms) | 0,421 (0,397 a 0,876) | 0,677 (0,647 a 0,800) | **Rust**, 1,61x |
| lendo [1000] | memória no pico (MB) | 11,8 (11,7 a 12,7) | 12,3 (12,1 a 12,3) | empate |
| abrir o programa [50000] | até a 1ª resposta (ms) | 48,4 (46,5 a 56,1) | 117 (114 a 151) | **Rust**, 2,41x |
| parado [50000] | memória (MB) | 10,2 (10,1 a 10,2) | 9,30 (9,28 a 9,33) | empate |
| primeira página [50000] | p50 (ms) | 0,983 (0,977 a 0,999) | 22,7 (22,6 a 23,1) | **Rust**, 23,1x |
| primeira página [50000] | p95 (ms) | 1,15 (1,08 a 1,23) | 24,0 (23,2 a 27,1) | **Rust**, 21,0x |
| primeira página [50000] | p99 (ms) | 1,28 (1,15 a 1,50) | 29,2 (24,2 a 32,3) | **Rust**, 22,8x |
| última página [50000] | p50 (ms) | 90,2 (89,2 a 90,8) | 117 (114 a 120) | **Rust**, 1,30x |
| última página [50000] | p95 (ms) | 96,9 (93,6 a 102) | 125 (119 a 128) | **Rust**, 1,29x |
| busca por nome [50000] | p50 (ms) | 10,7 (10,7 a 10,7) | 35,4 (35,3 a 35,8) | **Rust**, 3,31x |
| busca por nome [50000] | p95 (ms) | 11,5 (11,3 a 12,0) | 37,1 (36,2 a 38,6) | **Rust**, 3,24x |
| busca por nome [50000] | p99 (ms) | 13,2 (12,0 a 14,2) | 42,4 (38,6 a 44,5) | **Rust**, 3,22x |
| busca por telefone [50000] | p50 (ms) | 105 (104 a 105) | 45,9 (45,6 a 46,6) | **Blood**, 2,28x |
| busca por telefone [50000] | p95 (ms) | 110 (107 a 112) | 49,3 (48,2 a 55,0) | **Blood**, 2,23x |
| busca sem resultado [50000] | p50 (ms) | 98,6 (97,5 a 99,3) | 34,1 (34,0 a 34,9) | **Blood**, 2,89x |
| busca sem resultado [50000] | p95 (ms) | 103 (101 a 132) | 36,9 (35,5 a 42,0) | **Blood**, 2,80x |
| uma ficha [50000] | p50 (ms) | 0,240 (0,236 a 0,291) | 0,556 (0,545 a 0,574) | **Rust**, 2,32x |
| uma ficha [50000] | p95 (ms) | 0,299 (0,283 a 0,354) | 0,651 (0,614 a 0,750) | **Rust**, 2,18x |
| uma ficha [50000] | p99 (ms) | 0,331 (0,318 a 0,384) | 0,723 (0,643 a 1,09) | **Rust**, 2,19x |
| vizinhos da ficha [50000] | p50 (ms) | 75,1 (74,4 a 76,2) | 69,4 (66,8 a 72,8) | empate |
| vizinhos da ficha [50000] | p95 (ms) | 80,6 (76,6 a 83,3) | 75,9 (71,3 a 98,4) | empate |
| resumo [50000] | p50 (ms) | 5,55 (5,51 a 5,58) | 3,73 (3,71 a 3,78) | **Blood**, 1,49x |
| resumo [50000] | p95 (ms) | 5,95 (5,78 a 6,71) | 4,00 (3,90 a 4,79) | **Blood**, 1,49x |
| resumo [50000] | p99 (ms) | 6,67 (6,17 a 7,93) | 4,49 (4,10 a 5,72) | **Blood**, 1,49x |
| lendo [50000] | memória no pico (MB) | 21,8 (21,7 a 24,4) | 109 (108 a 110) | **Rust**, 4,98x |
| busca por telefone [50000] | p99 (ms) |  | 52,7 (49,7 a 65,9) | sem veredito, de 10 rodadas: Rust 0, Rust de novo 0 |
| busca sem resultado [50000] | p99 (ms) |  | 42,1 (38,4 a 49,0) | sem veredito, de 10 rodadas: Rust 0, Rust de novo 0 |

## Windows, entrada

Windows Server 2025 Datacenter, INTEL(R) XEON(R) PLATINUM 8573C, 4 núcleos, 16 GB.

| teste | medida | Rust | Blood | resultado |
|---|---|---:|---:|---|
| criar, uma pessoa [50000] | p50 (ms) | 3,65 (3,58 a 3,87) | 3,22 (3,17 a 3,52) | **Blood**, 1,13x |
| criar, uma pessoa [50000] | p95 (ms) | 5,30 (5,16 a 6,25) | 4,78 (4,56 a 6,02) | **Blood**, 1,11x |
| criar, uma pessoa [50000] | p99 (ms) | 13,9 (10,0 a 24,0) | 7,25 (5,56 a 29,8) | **Blood**, 1,92x |
| alterar, uma pessoa [50000] | p50 (ms) | 3,57 (3,53 a 3,64) | 3,21 (3,11 a 3,49) | **Blood**, 1,11x |
| alterar, uma pessoa [50000] | p95 (ms) | 5,03 (4,57 a 5,78) | 4,50 (4,34 a 5,89) | **Blood**, 1,12x |
| alterar, uma pessoa [50000] | p99 (ms) | 7,11 (6,46 a 24,4) | 6,80 (5,43 a 14,9) | empate |
| entrar com 2000 contatos [50000], 8 pessoas | total (s) | 8,25 (8,03 a 8,99) | 7,25 (7,14 a 7,98) | **Blood**, 1,14x |
| depois da entrada [50000] | banco no disco (MB) | 14,3 (14,3 a 14,4) | 11,0 (11,0 a 11,0) | **Blood**, 1,30x |

## Windows, pessoas

Windows Server 2025 Datacenter, INTEL(R) XEON(R) PLATINUM 8573C, 4 núcleos, 16 GB.

| teste | medida | Rust | Blood | resultado |
|---|---|---:|---:|---|
| uso real, 1 pessoa [50000] | p50 (ms) | 4,93 (4,82 a 5,59) | 30,3 (30,0 a 31,8) | **Rust**, 6,14x |
| uso real, 1 pessoa [50000] | p95 (ms) | 92,9 (91,2 a 94,8) | 83,3 (79,9 a 100) | **Blood**, 1,12x |
| uso real, 1 pessoa [50000] | processador por pedido (ms) | 12,6 (10,2 a 14,3) | 32,0 (29,8 a 33,5) | **Rust**, 2,54x |
| uso real, 5 pessoas [50000] | p50 (ms) | 3,59 (3,37 a 4,25) | 30,9 (29,4 a 41,6) | **Rust**, 8,62x |
| uso real, 5 pessoas [50000] | p95 (ms) | 93,7 (92,4 a 100) | 96,4 (83,2 a 128) | empate |
| uso real, 5 pessoas [50000] | p99 (ms) | 97,2 (94,3 a 122) | 121 (111 a 144) | sem veredito, de 10 rodadas: Blood 9 |
| uso real, 5 pessoas [50000] | processador por pedido (ms) | 10,9 (9,80 a 13,1) | 24,1 (23,2 a 28,7) | **Rust**, 2,20x |
| uso real, 15 pessoas [50000] | p50 (ms) | 4,17 (3,94 a 4,28) | 141 (135 a 181) | **Rust**, 33,8x |
| uso real, 15 pessoas [50000] | p95 (ms) | 104 (101 a 109) | 294 (283 a 525) | **Rust**, 2,84x |
| uso real, 15 pessoas [50000] | p99 (ms) | 122 (117 a 130) | 324 (312 a 576) | **Rust**, 2,65x |
| uso real, 15 pessoas [50000] | processador por pedido (ms) | 12,4 (11,8 a 13,3) | 22,2 (22,0 a 23,7) | **Rust**, 1,79x |
| uso real, 50 pessoas [50000] | p50 (ms) | 42,5 (40,3 a 58,2) | 1073 (1051 a 1123) | **Rust**, 25,2x |
| uso real, 50 pessoas [50000] | p95 (ms) | 218 (204 a 240) | 1295 (1263 a 1388) | **Rust**, 5,95x |
| uso real, 50 pessoas [50000] | p99 (ms) | 292 (261 a 318) | 1326 (1298 a 1450) | **Rust**, 4,54x |
| uso real, 50 pessoas [50000] | processador por pedido (ms) | 18,7 (18,4 a 19,2) | 24,5 (23,9 a 24,9) | **Rust**, 1,31x |
| no limite, 1 pessoa [50000] | p50 (ms) | 3,79 (3,65 a 4,00) | 26,4 (26,0 a 27,5) | **Rust**, 6,96x |
| no limite, 1 pessoa [50000] | p95 (ms) | 91,2 (90,1 a 91,8) | 79,9 (77,8 a 82,1) | **Blood**, 1,14x |
| no limite, 1 pessoa [50000] | p99 (ms) | 94,6 (92,9 a 106) | 82,8 (79,4 a 88,1) | **Blood**, 1,14x |
| no limite, 1 pessoa [50000] | pedidos por segundo | 77,5 (75,4 a 78,6) | 41,2 (39,2 a 41,6) | **Rust**, 1,88x |
| no limite, 1 pessoa [50000] | processador por pedido (ms) | 12,5 (12,3 a 12,8) | 23,8 (23,2 a 25,0) | **Rust**, 1,91x |
| no limite, 5 pessoas [50000] | p50 (ms) | 9,60 (9,00 a 9,89) | 111 (108 a 124) | **Rust**, 11,6x |
| no limite, 5 pessoas [50000] | p95 (ms) | 170 (166 a 171) | 206 (191 a 224) | **Rust**, 1,21x |
| no limite, 5 pessoas [50000] | p99 (ms) | 186 (180 a 190) | 226 (215 a 264) | **Rust**, 1,22x |
| no limite, 5 pessoas [50000] | pedidos por segundo | 162 (158 a 164) | 42,1 (40,8 a 43,0) | **Rust**, 3,84x |
| no limite, 5 pessoas [50000] | processador por pedido (ms) | 23,0 (22,6 a 23,9) | 23,4 (23,0 a 24,4) | empate |
| no limite, 15 pessoas [50000] | p50 (ms) | 67,7 (66,4 a 74,9) | 336 (316 a 349) | **Rust**, 4,96x |
| no limite, 15 pessoas [50000] | p95 (ms) | 216 (209 a 227) | 473 (434 a 490) | **Rust**, 2,19x |
| no limite, 15 pessoas [50000] | p99 (ms) | 277 (252 a 308) | 510 (460 a 523) | **Rust**, 1,84x |
| no limite, 15 pessoas [50000] | pedidos por segundo | 169 (166 a 172) | 44,2 (42,4 a 44,8) | **Rust**, 3,82x |
| no limite, 15 pessoas [50000] | processador por pedido (ms) | 21,7 (21,4 a 22,5) | 22,2 (21,8 a 23,0) | empate |
| no limite, 50 pessoas [50000] | p50 (ms) | 268 (250 a 279) | 1228 (1158 a 1737) | **Rust**, 4,59x |
| no limite, 50 pessoas [50000] | p95 (ms) | 474 (453 a 493) | 1448 (1366 a 2098) | **Rust**, 3,05x |
| no limite, 50 pessoas [50000] | p99 (ms) | 553 (534 a 674) | 1487 (1393 a 2268) | **Rust**, 2,69x |
| no limite, 50 pessoas [50000] | pedidos por segundo | 194 (189 a 199) | 40,3 (27,2 a 42,0) | **Rust**, 4,82x |
| no limite, 50 pessoas [50000] | processador por pedido (ms) | 19,0 (18,4 a 19,3) | 24,5 (23,4 a 27,3) | **Rust**, 1,29x |
| com gente usando [50000] | memória no pico (MB) | 47,3 (46,5 a 48,8) | 48,7 (47,7 a 49,3) | empate |
| depois do uso [50000] | memória (MB) | 38,9 (32,4 a 46,8) | 28,5 (22,6 a 29,9) | **Blood**, 1,37x |
| uso real, 15 pessoas, um núcleo [50000] | p50 (ms) | 10,6 (7,78 a 15,4) | 146 (126 a 204) | **Rust**, 13,7x |
| uso real, 15 pessoas, um núcleo [50000] | p95 (ms) | 176 (147 a 296) | 306 (257 a 508) | não vale: Rust contra ele mesmo deu 1,12x |
| uso real, 15 pessoas, um núcleo [50000] | p99 (ms) | 312 (248 a 483) | 356 (325 a 533) | empate |
| uso real, 15 pessoas, um núcleo [50000] | processador por pedido (ms) | 10,4 (10,0 a 15,5) | 22,6 (21,9 a 24,0) | **Rust**, 2,16x |
| no limite, 15 pessoas, um núcleo [50000] | p50 (ms) | 159 (150 a 187) | 347 (334 a 505) | **Rust**, 2,18x |
| no limite, 15 pessoas, um núcleo [50000] | p95 (ms) | 599 (508 a 716) | 489 (463 a 793) | **Blood**, 1,23x |
| no limite, 15 pessoas, um núcleo [50000] | p99 (ms) | 809 (633 a 1000) | 530 (493 a 852) | **Blood**, 1,53x |
| no limite, 15 pessoas, um núcleo [50000] | pedidos por segundo | 68,0 (60,0 a 74,8) | 42,9 (28,0 a 44,6) | **Rust**, 1,59x |
| no limite, 15 pessoas, um núcleo [50000] | processador por pedido (ms) | 14,5 (13,2 a 16,3) | 22,9 (22,2 a 25,9) | **Rust**, 1,59x |
