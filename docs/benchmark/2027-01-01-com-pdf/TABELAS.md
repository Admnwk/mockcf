# Todas as tabelas

Saída de `mockcf-medida tabela`, um grupo de testes por vez. O texto está em [BENCHMARK.pt-BR.md](../../BENCHMARK.pt-BR.md).

## Linux, regras

Linux (Ubuntu 26.04), AMD EPYC 9V45 96-Core Processor, 4 núcleos, 16 GB.

| teste | medida | Rust | Blood | resultado |
|---|---|---:|---:|---|
| regra limpar | cada chamada (ns) | 100,0 (99,2 a 106) | 195 (192 a 207) | **Rust**, 1,95x |
| regra chave_busca | cada chamada (ns) | 235 (228 a 263) | 361 (356 a 370) | **Rust**, 1,54x |
| regra nome | cada chamada (ns) | 60,4 (58,8 a 85,5) | 86,2 (83,7 a 91,8) | **Rust**, 1,43x |
| regra telefone | cada chamada (ns) | 388 (382 a 422) | 700 (687 a 706) | **Rust**, 1,80x |
| regra cep | cada chamada (ns) | 252 (245 a 266) | 426 (421 a 468) | **Rust**, 1,69x |
| regra recortar | cada chamada (ns) | 1,02 (1,01 a 1,07) | 0,599 (0,597 a 0,624) | **Blood**, 1,70x |

## Linux, http

Linux (Ubuntu 26.04), AMD EPYC 7763 64-Core Processor, 4 núcleos, 16 GB.

| teste | medida | Rust | Blood | resultado |
|---|---|---:|---:|---|
| saúde [50000] | p50 (ms) | 0,057 (0,056 a 0,072) | 0,046 (0,045 a 0,047) | **Blood**, 1,24x |
| saúde [50000] | p95 (ms) | 0,075 (0,069 a 0,092) | 0,058 (0,055 a 0,065) | **Blood**, 1,30x |
| saúde [50000] | p99 (ms) | 0,086 (0,074 a 0,103) | 0,071 (0,062 a 0,126) | **Blood**, 1,22x |
| dicionário [50000] | p50 (ms) | 0,071 (0,069 a 0,086) | 0,054 (0,053 a 0,068) | **Blood**, 1,30x |
| dicionário [50000] | p95 (ms) | 0,091 (0,083 a 0,108) | 0,068 (0,064 a 0,088) | **Blood**, 1,34x |
| dicionário [50000] | p99 (ms) | 0,102 (0,089 a 0,117) | 0,078 (0,071 a 0,094) | empate |
| saúde [50000], 15 pessoas sem pausa | p50 (ms) | 0,214 (0,209 a 0,216) | 0,333 (0,327 a 0,338) | **Rust**, 1,56x |
| saúde [50000], 15 pessoas sem pausa | p95 (ms) | 0,392 (0,378 a 0,407) | 0,646 (0,634 a 0,661) | **Rust**, 1,65x |
| saúde [50000], 15 pessoas sem pausa | p99 (ms) | 0,988 (0,954 a 1,06) | 0,707 (0,698 a 0,713) | **Blood**, 1,40x |
| saúde [50000], 15 pessoas sem pausa | pedidos por segundo | 63741 (62639 a 65509) | 42081 (41378 a 42719) | **Rust**, 1,51x |
| saúde [50000], 15 pessoas sem pausa | processador por pedido (ms) | 0,042 (0,041 a 0,042) | 0,024 (0,023 a 0,024) | **Blood**, 1,76x |
| dicionário [50000], 15 pessoas sem pausa | p50 (ms) | 0,295 (0,290 a 0,300) | 0,456 (0,450 a 0,477) | **Rust**, 1,54x |
| dicionário [50000], 15 pessoas sem pausa | p95 (ms) | 0,489 (0,476 a 0,532) | 0,878 (0,847 a 0,907) | **Rust**, 1,79x |
| dicionário [50000], 15 pessoas sem pausa | p99 (ms) | 0,940 (0,844 a 1,20) | 0,990 (0,976 a 1,14) | empate |
| dicionário [50000], 15 pessoas sem pausa | pedidos por segundo | 48607 (46572 a 49775) | 30715 (29286 a 31359) | **Rust**, 1,58x |
| dicionário [50000], 15 pessoas sem pausa | processador por pedido (ms) | 0,061 (0,060 a 0,061) | 0,033 (0,032 a 0,034) | **Blood**, 1,86x |

## Linux, leitura

Linux (Ubuntu 26.04), AMD EPYC 7763 64-Core Processor, 4 núcleos, 16 GB.

| teste | medida | Rust | Blood | resultado |
|---|---|---:|---:|---|
| abrir o programa [1000] | até a 1ª resposta (ms) | 42,4 (42,0 a 45,2) | 4,44 (4,34 a 4,61) | **Blood**, 9,53x |
| parado [1000] | memória (MB) | 13,6 (13,3 a 13,7) | 10,5 (10,5 a 10,6) | **Blood**, 1,29x |
| primeira página [1000] | p50 (ms) | 0,547 (0,538 a 0,554) | 0,751 (0,738 a 0,771) | **Rust**, 1,37x |
| primeira página [1000] | p95 (ms) | 0,584 (0,576 a 0,594) | 0,778 (0,764 a 0,803) | **Rust**, 1,33x |
| primeira página [1000] | p99 (ms) | 0,597 (0,588 a 0,616) | 0,833 (0,783 a 0,861) | **Rust**, 1,39x |
| última página [1000] | p50 (ms) | 0,773 (0,767 a 0,782) | 1,62 (1,60 a 1,65) | **Rust**, 2,10x |
| última página [1000] | p95 (ms) | 0,810 (0,801 a 0,820) | 1,68 (1,65 a 1,70) | **Rust**, 2,07x |
| última página [1000] | p99 (ms) | 0,832 (0,816 a 0,902) | 1,73 (1,70 a 2,06) | **Rust**, 2,08x |
| busca por nome [1000] | p50 (ms) | 0,738 (0,736 a 0,743) | 0,974 (0,962 a 1,01) | **Rust**, 1,32x |
| busca por nome [1000] | p95 (ms) | 0,779 (0,774 a 1,42) | 1,01 (0,989 a 1,04) | **Rust**, 1,29x |
| busca por nome [1000] | p99 (ms) | 0,801 (0,792 a 1,88) | 1,08 (1,01 a 1,25) | **Rust**, 1,34x |
| busca por telefone [1000] | p50 (ms) | 0,999 (0,992 a 1,03) | 1,14 (1,12 a 1,17) | **Rust**, 1,14x |
| busca por telefone [1000] | p95 (ms) | 1,04 (1,02 a 1,34) | 1,17 (1,14 a 1,21) | **Rust**, 1,13x |
| busca por telefone [1000] | p99 (ms) | 1,07 (1,04 a 1,98) | 1,24 (1,17 a 1,79) | **Rust**, 1,16x |
| busca sem resultado [1000] | p50 (ms) | 0,788 (0,782 a 0,821) | 0,900 (0,887 a 0,944) | **Rust**, 1,14x |
| busca sem resultado [1000] | p95 (ms) | 0,823 (0,810 a 1,03) | 0,917 (0,910 a 0,964) | **Rust**, 1,11x |
| busca sem resultado [1000] | p99 (ms) | 0,856 (0,825 a 1,68) | 0,964 (0,923 a 1,03) | **Rust**, 1,13x |
| uma ficha [1000] | p50 (ms) | 0,202 (0,197 a 0,217) | 0,090 (0,084 a 0,100) | **Blood**, 2,25x |
| uma ficha [1000] | p95 (ms) | 0,229 (0,226 a 0,249) | 0,112 (0,102 a 0,124) | **Blood**, 2,05x |
| uma ficha [1000] | p99 (ms) | 0,238 (0,232 a 0,269) | 0,127 (0,105 a 0,131) | **Blood**, 1,88x |
| vizinhos da ficha [1000] | p50 (ms) | 2,20 (2,10 a 2,28) | 1,07 (1,05 a 1,09) | **Blood**, 2,06x |
| vizinhos da ficha [1000] | p95 (ms) | 2,29 (2,27 a 3,22) | 1,10 (1,08 a 1,12) | **Blood**, 2,08x |
| vizinhos da ficha [1000] | p99 (ms) | 2,36 (2,33 a 3,27) | 1,15 (1,12 a 1,19) | **Blood**, 2,05x |
| resumo [1000] | p50 (ms) | 0,250 (0,248 a 0,254) | 0,168 (0,160 a 0,178) | **Blood**, 1,48x |
| resumo [1000] | p95 (ms) | 0,278 (0,276 a 0,302) | 0,195 (0,180 a 0,214) | **Blood**, 1,42x |
| resumo [1000] | p99 (ms) | 0,290 (0,285 a 0,319) | 0,210 (0,191 a 0,228) | **Blood**, 1,38x |
| lendo [1000] | memória no pico (MB) | 15,7 (15,5 a 16,7) | 12,4 (12,3 a 12,5) | **Blood**, 1,26x |
| abrir o programa [50000] | até a 1ª resposta (ms) | 42,3 (42,0 a 43,1) | 22,4 (22,1 a 28,5) | **Blood**, 1,89x |
| parado [50000] | memória (MB) | 13,6 (13,6 a 13,7) | 10,5 (10,4 a 10,6) | **Blood**, 1,30x |
| primeira página [50000] | p50 (ms) | 1,13 (1,12 a 1,17) | 26,1 (25,9 a 27,8) | **Rust**, 23,1x |
| primeira página [50000] | p95 (ms) | 1,19 (1,15 a 1,65) | 26,6 (26,4 a 28,3) | **Rust**, 22,4x |
| primeira página [50000] | p99 (ms) | 1,27 (1,20 a 2,11) | 27,7 (26,6 a 29,4) | **Rust**, 21,7x |
| última página [50000] | p50 (ms) | 51,3 (51,2 a 51,6) | 110 (108 a 112) | **Rust**, 2,14x |
| última página [50000] | p95 (ms) | 52,0 (51,9 a 52,8) | 115 (112 a 117) | **Rust**, 2,22x |
| busca por nome [50000] | p50 (ms) | 10,1 (10,0 a 10,2) | 38,9 (38,5 a 39,8) | **Rust**, 3,87x |
| busca por nome [50000] | p95 (ms) | 10,3 (10,1 a 10,6) | 39,7 (39,2 a 41,3) | **Rust**, 3,85x |
| busca por nome [50000] | p99 (ms) | 10,5 (10,3 a 14,1) | 41,7 (39,6 a 44,0) | **Rust**, 3,96x |
| busca por telefone [50000] | p50 (ms) | 70,0 (69,9 a 70,4) | 50,4 (49,9 a 51,7) | **Blood**, 1,39x |
| busca por telefone [50000] | p95 (ms) | 71,1 (70,4 a 72,4) | 51,8 (50,6 a 54,1) | **Blood**, 1,37x |
| busca sem resultado [50000] | p50 (ms) | 60,5 (60,1 a 60,9) | 38,0 (37,5 a 39,3) | **Blood**, 1,59x |
| busca sem resultado [50000] | p95 (ms) | 61,2 (60,8 a 61,8) | 38,5 (38,1 a 40,1) | **Blood**, 1,59x |
| uma ficha [50000] | p50 (ms) | 0,203 (0,200 a 0,204) | 0,084 (0,083 a 0,103) | **Blood**, 2,41x |
| uma ficha [50000] | p95 (ms) | 0,229 (0,227 a 0,232) | 0,105 (0,099 a 0,128) | **Blood**, 2,18x |
| uma ficha [50000] | p99 (ms) | 0,240 (0,236 a 0,244) | 0,112 (0,104 a 0,140) | **Blood**, 2,14x |
| vizinhos da ficha [50000] | p50 (ms) | 89,9 (89,5 a 91,4) | 58,8 (58,3 a 61,8) | **Blood**, 1,53x |
| vizinhos da ficha [50000] | p95 (ms) | 93,2 (91,2 a 94,1) | 61,4 (60,1 a 65,9) | **Blood**, 1,52x |
| resumo [50000] | p50 (ms) | 4,25 (4,23 a 4,31) | 3,08 (3,06 a 3,10) | **Blood**, 1,38x |
| resumo [50000] | p95 (ms) | 4,41 (4,33 a 5,61) | 3,17 (3,14 a 3,24) | **Blood**, 1,39x |
| resumo [50000] | p99 (ms) | 4,51 (4,43 a 6,46) | 3,39 (3,20 a 5,27) | **Blood**, 1,33x |
| lendo [50000] | memória no pico (MB) | 29,8 (29,7 a 29,9) | 67,2 (67,2 a 67,3) | **Rust**, 2,26x |
| busca sem resultado [50000] | p99 (ms) |  | 40,3 (38,6 a 42,1) | sem veredito, de 10 rodadas: Rust 0, Rust de novo 0 |
| busca por telefone [50000] | p99 (ms) |  | 52,7 (51,7 a 55,2) | sem veredito, de 10 rodadas: Rust 0, Blood 5, Rust de novo 0 |

## Linux, entrada

Linux (Ubuntu 26.04), Intel(R) Xeon(R) 6975P-C, 4 núcleos, 15 GB.

| teste | medida | Rust | Blood | resultado |
|---|---|---:|---:|---|
| criar, uma pessoa [50000] | p50 (ms) | 0,448 (0,420 a 0,519) | 0,318 (0,283 a 0,382) | **Blood**, 1,41x |
| criar, uma pessoa [50000] | p95 (ms) | 0,563 (0,519 a 0,700) | 0,386 (0,321 a 0,504) | **Blood**, 1,46x |
| criar, uma pessoa [50000] | p99 (ms) | 0,641 (0,562 a 0,764) | 0,529 (0,388 a 0,677) | empate |
| alterar, uma pessoa [50000] | p50 (ms) | 0,340 (0,271 a 0,348) | 0,249 (0,230 a 0,321) | **Blood**, 1,36x |
| alterar, uma pessoa [50000] | p95 (ms) | 0,432 (0,387 a 0,450) | 0,343 (0,273 a 0,421) | **Blood**, 1,26x |
| alterar, uma pessoa [50000] | p99 (ms) | 0,495 (0,434 a 0,537) | 0,446 (0,336 a 0,596) | empate |
| entrar com 2000 contatos [50000], 8 pessoas | total (s) | 0,727 (0,620 a 0,774) | 0,554 (0,525 a 0,566) | **Blood**, 1,31x |
| depois da entrada [50000] | banco no disco (MB) | 14,3 (14,3 a 14,3) | 11,0 (11,0 a 11,1) | **Blood**, 1,30x |

## Linux, pessoas

Linux (Ubuntu 26.04), Intel(R) Xeon(R) 6975P-C, 4 núcleos, 15 GB.

| teste | medida | Rust | Blood | resultado |
|---|---|---:|---:|---|
| uso real, 1 pessoa [50000] | p50 (ms) | 1,97 (1,64 a 2,16) | 20,6 (20,2 a 20,8) | **Rust**, 10,4x |
| uso real, 1 pessoa [50000] | p95 (ms) | 58,6 (57,9 a 59,0) | 45,4 (44,1 a 46,1) | **Blood**, 1,29x |
| uso real, 1 pessoa [50000] | processador por pedido (ms) | 7,08 (6,67 a 7,50) | 18,3 (17,8 a 18,7) | **Rust**, 2,58x |
| uso real, 5 pessoas [50000] | p50 (ms) | 1,84 (1,57 a 1,94) | 20,1 (19,5 a 20,6) | **Rust**, 10,9x |
| uso real, 5 pessoas [50000] | p95 (ms) | 59,2 (58,0 a 59,8) | 43,8 (41,5 a 53,6) | **Blood**, 1,35x |
| uso real, 5 pessoas [50000] | p99 (ms) | 62,7 (60,9 a 63,7) | 56,5 (50,8 a 69,4) | empate |
| uso real, 5 pessoas [50000] | processador por pedido (ms) | 6,53 (6,20 a 6,78) | 15,3 (15,0 a 15,5) | **Rust**, 2,34x |
| uso real, 15 pessoas [50000] | p50 (ms) | 1,54 (1,41 a 1,64) | 43,5 (40,5 a 47,1) | **Rust**, 28,3x |
| uso real, 15 pessoas [50000] | p95 (ms) | 59,8 (58,6 a 79,4) | 115 (110 a 136) | **Rust**, 1,93x |
| uso real, 15 pessoas [50000] | p99 (ms) | 65,9 (62,4 a 180) | 146 (127 a 183) | **Rust**, 2,22x |
| uso real, 15 pessoas [50000] | processador por pedido (ms) | 6,94 (6,65 a 7,13) | 14,0 (13,9 a 14,1) | **Rust**, 2,02x |
| uso real, 50 pessoas [50000] | p50 (ms) | 2,51 (2,17 a 2,96) | 470 (454 a 478) | **Rust**, 188x |
| uso real, 50 pessoas [50000] | p95 (ms) | 92,8 (85,0 a 94,1) | 1099 (1063 a 1132) | **Rust**, 11,8x |
| uso real, 50 pessoas [50000] | p99 (ms) | 150 (108 a 181) | 1131 (1110 a 1169) | **Rust**, 7,52x |
| uso real, 50 pessoas [50000] | processador por pedido (ms) | 9,82 (9,66 a 10,0) | 16,0 (15,9 a 16,3) | **Rust**, 1,63x |
| no limite, 1 pessoa [50000] | p50 (ms) | 1,32 (1,18 a 1,36) | 18,8 (18,6 a 19,3) | **Rust**, 14,3x |
| no limite, 1 pessoa [50000] | p95 (ms) | 58,4 (57,5 a 58,8) | 40,5 (39,5 a 42,0) | **Blood**, 1,44x |
| no limite, 1 pessoa [50000] | p99 (ms) | 59,4 (58,2 a 59,8) | 43,2 (41,1 a 43,8) | **Blood**, 1,37x |
| no limite, 1 pessoa [50000] | pedidos por segundo | 123 (122 a 126) | 64,0 (63,6 a 64,2) | **Rust**, 1,92x |
| no limite, 1 pessoa [50000] | processador por pedido (ms) | 8,10 (7,90 a 8,19) | 15,5 (15,4 a 15,6) | **Rust**, 1,91x |
| no limite, 5 pessoas [50000] | p50 (ms) | 3,61 (3,49 a 3,74) | 74,1 (69,0 a 76,6) | **Rust**, 20,5x |
| no limite, 5 pessoas [50000] | p95 (ms) | 93,9 (93,0 a 95,3) | 154 (149 a 164) | **Rust**, 1,64x |
| no limite, 5 pessoas [50000] | p99 (ms) | 99,7 (97,5 a 101) | 186 (183 a 205) | **Rust**, 1,86x |
| no limite, 5 pessoas [50000] | pedidos por segundo | 374 (367 a 377) | 63,8 (63,0 a 65,0) | **Rust**, 5,87x |
| no limite, 5 pessoas [50000] | processador por pedido (ms) | 10,3 (10,1 a 10,5) | 15,7 (15,4 a 15,9) | **Rust**, 1,52x |
| no limite, 15 pessoas [50000] | p50 (ms) | 40,6 (35,7 a 44,1) | 205 (193 a 208) | **Rust**, 5,04x |
| no limite, 15 pessoas [50000] | p95 (ms) | 122 (119 a 127) | 377 (362 a 393) | **Rust**, 3,09x |
| no limite, 15 pessoas [50000] | p99 (ms) | 166 (156 a 176) | 462 (447 a 503) | **Rust**, 2,78x |
| no limite, 15 pessoas [50000] | pedidos por segundo | 287 (282 a 292) | 69,8 (67,2 a 71,6) | **Rust**, 4,11x |
| no limite, 15 pessoas [50000] | processador por pedido (ms) | 13,5 (13,3 a 13,8) | 14,3 (13,9 a 14,9) | empate |
| no limite, 50 pessoas [50000] | p50 (ms) | 158 (150 a 162) | 776 (731 a 791) | **Rust**, 4,93x |
| no limite, 50 pessoas [50000] | p95 (ms) | 315 (301 a 331) | 913 (858 a 965) | **Rust**, 2,90x |
| no limite, 50 pessoas [50000] | p99 (ms) | 395 (377 a 434) | 1484 (1222 a 1579) | **Rust**, 3,75x |
| no limite, 50 pessoas [50000] | pedidos por segundo | 314 (305 a 320) | 63,9 (60,4 a 65,8) | **Rust**, 4,91x |
| no limite, 50 pessoas [50000] | processador por pedido (ms) | 12,4 (12,1 a 12,7) | 15,6 (15,2 a 16,6) | **Rust**, 1,26x |
| com gente usando [50000] | memória no pico (MB) | 49,3 (48,9 a 50,6) | 56,8 (56,8 a 60,5) | **Rust**, 1,15x |
| depois do uso [50000] | memória (MB) | 47,7 (43,2 a 48,4) | 56,8 (56,8 a 60,5) | **Rust**, 1,19x |
| uso real, 15 pessoas, um núcleo [50000] | p50 (ms) | 1,58 (1,41 a 1,71) | 45,1 (39,7 a 48,7) | **Rust**, 28,6x |
| uso real, 15 pessoas, um núcleo [50000] | p95 (ms) | 75,0 (72,1 a 75,7) | 122 (106 a 127) | **Rust**, 1,63x |
| uso real, 15 pessoas, um núcleo [50000] | p99 (ms) | 135 (125 a 151) | 154 (125 a 180) | **Rust**, 1,14x |
| uso real, 15 pessoas, um núcleo [50000] | processador por pedido (ms) | 6,38 (6,23 a 6,58) | 14,0 (13,8 a 14,2) | **Rust**, 2,19x |
| no limite, 15 pessoas, um núcleo [50000] | p50 (ms) | 81,8 (71,5 a 92,2) | 202 (196 a 211) | **Rust**, 2,47x |
| no limite, 15 pessoas, um núcleo [50000] | p95 (ms) | 296 (279 a 316) | 375 (357 a 395) | **Rust**, 1,27x |
| no limite, 15 pessoas, um núcleo [50000] | p99 (ms) | 407 (357 a 451) | 466 (433 a 517) | **Rust**, 1,15x |
| no limite, 15 pessoas, um núcleo [50000] | pedidos por segundo | 128 (123 a 131) | 69,9 (67,4 a 71,8) | **Rust**, 1,82x |
| no limite, 15 pessoas, um núcleo [50000] | processador por pedido (ms) | 7,84 (7,62 a 8,13) | 14,3 (13,9 a 14,7) | **Rust**, 1,82x |

## Linux, relatorio

Linux (Ubuntu 26.04), AMD EPYC 9V45 96-Core Processor, 4 núcleos, 16 GB.

| teste | medida | Rust | Blood | resultado |
|---|---|---:|---:|---|
| relatório em PDF [1000] | p50 (ms) | 19,6 (19,4 a 20,5) | 7,54 (7,20 a 7,89) | **Blood**, 2,59x |
| relatório em PDF [1000] | p95 (ms) | 20,5 (20,3 a 22,1) | 8,04 (7,56 a 8,80) | **Blood**, 2,55x |
| relatório em PDF [1000] | p99 (ms) | 23,7 (20,5 a 31,5) | 8,38 (7,75 a 16,8) | **Blood**, 2,83x |
| relatório em PDF [1000] | processador por pedido (ms) | 21,9 (21,5 a 23,0) | 7,58 (7,23 a 8,13) | **Blood**, 2,89x |
| relatório em PDF [1000] | memória no pico (MB) | 17,4 (17,2 a 18,0) | 23,2 (23,0 a 23,3) | **Rust**, 1,33x |
| relatório em PDF [1000] | tamanho do arquivo (MB) | 0,095 (0,095 a 0,096) | 0,087 (0,087 a 0,088) | empate |
| uma ficha [1000], com um relatório saindo | p50 (ms) | 0,197 (0,167 a 0,292) | 0,120 (0,075 a 0,167) | **Blood**, 1,64x |
| uma ficha [1000], com um relatório saindo | p95 (ms) | 0,348 (0,237 a 0,465) | 0,769 (0,300 a 0,966) | **Rust**, 2,21x |
| uma ficha [1000], com um relatório saindo | p99 (ms) | 0,645 (0,336 a 1,09) | 0,976 (0,791 a 1,18) | **Rust**, 1,51x |
| relatório em PDF [50000] | p50 (ms) | 845 (840 a 868) | 397 (392 a 421) | **Blood**, 2,13x |
| relatório em PDF [50000] | processador por pedido (ms) | 918 (907 a 942) | 401 (397 a 422) | **Blood**, 2,29x |
| relatório em PDF [50000] | memória no pico (MB) | 67,6 (57,7 a 74,6) | 334 (328 a 340) | **Rust**, 4,94x |
| relatório em PDF [50000] | tamanho do arquivo (MB) | 3,73 (3,73 a 3,74) | 3,18 (3,16 a 3,19) | **Blood**, 1,18x |
| uma ficha [50000], com um relatório saindo | p50 (ms) | 0,238 (0,184 a 0,359) | 0,289 (0,255 a 0,317) | empate |
| uma ficha [50000], com um relatório saindo | p95 (ms) | 0,505 (0,408 a 0,659) | 95,2 (92,1 a 115) | **Rust**, 189x |
| uma ficha [50000], com um relatório saindo | p99 (ms) | 0,713 (0,485 a 1,49) |  | sem veredito, de 10 rodadas: Blood 0 |

## Windows, regras

Windows Server 2025 Datacenter, AMD EPYC 9V74 80-Core Processor, 4 núcleos, 16 GB.

| teste | medida | Rust | Blood | resultado |
|---|---|---:|---:|---|
| regra limpar | cada chamada (ns) | 194 (194 a 205) | 305 (302 a 308) | **Rust**, 1,57x |
| regra chave_busca | cada chamada (ns) | 462 (458 a 488) | 566 (561 a 580) | **Rust**, 1,22x |
| regra nome | cada chamada (ns) | 170 (168 a 174) | 136 (135 a 140) | **Blood**, 1,25x |
| regra telefone | cada chamada (ns) | 871 (868 a 994) | 1002 (997 a 1008) | **Rust**, 1,15x |
| regra cep | cada chamada (ns) | 558 (552 a 624) | 622 (616 a 640) | **Rust**, 1,12x |
| regra recortar | cada chamada (ns) | 1,29 (1,28 a 1,32) | 0,850 (0,849 a 0,851) | **Blood**, 1,51x |

## Windows, http

Windows Server 2025 Datacenter, AMD EPYC 9V74 80-Core Processor, 4 núcleos, 16 GB.

| teste | medida | Rust | Blood | resultado |
|---|---|---:|---:|---|
| saúde [50000] | p50 (ms) | 0,035 (0,034 a 0,041) | 0,034 (0,034 a 0,048) | empate |
| saúde [50000] | p95 (ms) | 0,071 (0,067 a 0,075) | 0,042 (0,038 a 0,059) | **Blood**, 1,70x |
| saúde [50000] | p99 (ms) | 0,081 (0,074 a 0,090) | 0,062 (0,048 a 0,074) | **Blood**, 1,30x |
| dicionário [50000] | p50 (ms) | 0,044 (0,041 a 0,054) | 0,039 (0,039 a 0,055) | empate |
| dicionário [50000] | p95 (ms) | 0,081 (0,077 a 0,083) | 0,048 (0,043 a 0,064) | **Blood**, 1,70x |
| dicionário [50000] | p99 (ms) | 0,087 (0,085 a 0,095) | 0,064 (0,050 a 0,081) | **Blood**, 1,35x |
| saúde [50000], 15 pessoas sem pausa | p50 (ms) | 0,177 (0,154 a 0,203) | 0,307 (0,306 a 0,310) | **Rust**, 1,73x |
| saúde [50000], 15 pessoas sem pausa | p95 (ms) | 0,317 (0,307 a 0,340) | 0,349 (0,345 a 0,410) | **Rust**, 1,10x |
| saúde [50000], 15 pessoas sem pausa | p99 (ms) | 0,399 (0,396 a 0,414) | 0,427 (0,396 a 0,500) | empate |
| saúde [50000], 15 pessoas sem pausa | pedidos por segundo | 50166 (44042 a 50869) | 47497 (45714 a 47742) | empate |
| saúde [50000], 15 pessoas sem pausa | processador por pedido (ms) | 0,055 (0,054 a 0,057) | 0,021 (0,021 a 0,021) | **Blood**, 2,65x |
| dicionário [50000], 15 pessoas sem pausa | p50 (ms) | 0,172 (0,166 a 0,177) | 0,338 (0,335 a 0,350) | **Rust**, 1,96x |
| dicionário [50000], 15 pessoas sem pausa | p95 (ms) | 0,310 (0,305 a 0,320) | 0,430 (0,406 a 0,541) | **Rust**, 1,38x |
| dicionário [50000], 15 pessoas sem pausa | p99 (ms) | 0,390 (0,384 a 0,408) | 0,515 (0,510 a 0,825) | **Rust**, 1,32x |
| dicionário [50000], 15 pessoas sem pausa | pedidos por segundo | 43917 (42926 a 44779) | 42742 (40242 a 43617) | empate |
| dicionário [50000], 15 pessoas sem pausa | processador por pedido (ms) | 0,063 (0,060 a 0,065) | 0,023 (0,023 a 0,024) | **Blood**, 2,72x |

## Windows, leitura

Windows Server 2025 Datacenter, AMD EPYC 9V74 80-Core Processor, 4 núcleos, 16 GB.

| teste | medida | Rust | Blood | resultado |
|---|---|---:|---:|---|
| abrir o programa [1000] | até a 1ª resposta (ms) | 52,9 (47,1 a 61,9) | 18,4 (18,0 a 21,0) | **Blood**, 2,87x |
| parado [1000] | memória (MB) | 10,3 (10,3 a 10,4) | 10,4 (10,4 a 10,4) | empate |
| primeira página [1000] | p50 (ms) | 0,447 (0,444 a 0,455) | 2,84 (2,82 a 2,86) | **Rust**, 6,35x |
| primeira página [1000] | p95 (ms) | 0,508 (0,497 a 0,527) | 2,97 (2,94 a 3,09) | **Rust**, 5,85x |
| primeira página [1000] | p99 (ms) | 0,554 (0,541 a 0,580) | 3,19 (3,04 a 4,04) | **Rust**, 5,76x |
| última página [1000] | p50 (ms) | 0,629 (0,622 a 0,634) | 3,65 (3,62 a 3,67) | **Rust**, 5,81x |
| última página [1000] | p95 (ms) | 0,721 (0,680 a 0,745) | 3,82 (3,78 a 3,96) | **Rust**, 5,30x |
| última página [1000] | p99 (ms) | 0,770 (0,748 a 0,797) | 4,05 (3,91 a 5,39) | **Rust**, 5,26x |
| busca por nome [1000] | p50 (ms) | 0,594 (0,589 a 0,602) | 3,04 (3,02 a 3,05) | **Rust**, 5,12x |
| busca por nome [1000] | p95 (ms) | 0,668 (0,646 a 0,727) | 3,17 (3,15 a 3,21) | **Rust**, 4,74x |
| busca por nome [1000] | p99 (ms) | 0,742 (0,707 a 1,45) | 3,34 (3,27 a 4,59) | **Rust**, 4,49x |
| busca por telefone [1000] | p50 (ms) | 0,813 (0,809 a 0,818) | 2,36 (2,34 a 2,38) | **Rust**, 2,90x |
| busca por telefone [1000] | p95 (ms) | 0,931 (0,873 a 0,988) | 2,50 (2,46 a 3,43) | **Rust**, 2,68x |
| busca por telefone [1000] | p99 (ms) | 1,03 (0,931 a 1,05) | 2,86 (2,55 a 3,92) | **Rust**, 2,79x |
| busca sem resultado [1000] | p50 (ms) | 0,686 (0,678 a 0,715) | 2,08 (2,07 a 2,09) | **Rust**, 3,03x |
| busca sem resultado [1000] | p95 (ms) | 0,803 (0,732 a 0,909) | 2,19 (2,16 a 2,89) | **Rust**, 2,72x |
| busca sem resultado [1000] | p99 (ms) | 0,847 (0,829 a 1,00) | 2,43 (2,26 a 3,46) | **Rust**, 2,87x |
| uma ficha [1000] | p50 (ms) | 0,211 (0,210 a 0,238) | 0,661 (0,656 a 0,667) | **Rust**, 3,14x |
| uma ficha [1000] | p95 (ms) | 0,245 (0,237 a 0,264) | 0,733 (0,724 a 0,743) | **Rust**, 2,99x |
| uma ficha [1000] | p99 (ms) | 0,262 (0,254 a 0,288) | 0,786 (0,762 a 1,03) | **Rust**, 3,00x |
| vizinhos da ficha [1000] | p50 (ms) | 1,88 (1,87 a 1,90) | 1,98 (1,93 a 2,00) | empate |
| vizinhos da ficha [1000] | p95 (ms) | 1,96 (1,94 a 2,28) | 2,11 (2,06 a 3,09) | empate |
| vizinhos da ficha [1000] | p99 (ms) | 2,05 (1,98 a 2,83) | 2,29 (2,13 a 3,71) | empate |
| resumo [1000] | p50 (ms) | 0,267 (0,264 a 0,271) | 0,527 (0,524 a 0,538) | **Rust**, 1,97x |
| resumo [1000] | p95 (ms) | 0,302 (0,297 a 0,372) | 0,605 (0,583 a 0,626) | **Rust**, 2,00x |
| resumo [1000] | p99 (ms) | 0,330 (0,314 a 1,04) | 0,655 (0,607 a 0,790) | **Rust**, 1,99x |
| lendo [1000] | memória no pico (MB) | 12,1 (12,0 a 12,3) | 13,3 (13,2 a 13,4) | **Rust**, 1,10x |
| abrir o programa [50000] | até a 1ª resposta (ms) | 52,5 (47,2 a 199) | 137 (135 a 150) | **Rust**, 2,60x |
| parado [50000] | memória (MB) | 10,4 (10,3 a 10,5) | 10,4 (10,4 a 10,4) | empate |
| primeira página [50000] | p50 (ms) | 0,897 (0,893 a 0,916) | 25,3 (24,5 a 25,9) | **Rust**, 28,2x |
| primeira página [50000] | p95 (ms) | 1,01 (0,969 a 1,20) | 26,4 (25,2 a 33,3) | **Rust**, 26,1x |
| primeira página [50000] | p99 (ms) | 1,17 (1,15 a 1,35) | 31,1 (25,7 a 40,1) | **Rust**, 26,6x |
| última página [50000] | p50 (ms) | 83,1 (80,7 a 94,4) | 121 (112 a 128) | **Rust**, 1,46x |
| última página [50000] | p95 (ms) | 88,3 (81,8 a 111) | 129 (119 a 155) | **Rust**, 1,47x |
| busca por nome [50000] | p50 (ms) | 9,72 (9,50 a 10,7) | 36,5 (35,7 a 38,3) | **Rust**, 3,76x |
| busca por nome [50000] | p95 (ms) | 10,5 (10,1 a 11,5) | 38,0 (37,0 a 47,5) | **Rust**, 3,62x |
| busca por nome [50000] | p99 (ms) | 12,7 (10,5 a 17,8) | 43,9 (38,1 a 54,3) | **Rust**, 3,45x |
| busca por telefone [50000] | p50 (ms) | 97,7 (94,8 a 107) | 46,5 (45,6 a 48,1) | **Blood**, 2,10x |
| busca por telefone [50000] | p95 (ms) | 104 (99,5 a 114) | 48,1 (47,2 a 66,6) | **Blood**, 2,15x |
| busca sem resultado [50000] | p50 (ms) | 91,0 (88,3 a 99,9) | 35,4 (34,8 a 36,7) | **Blood**, 2,57x |
| busca sem resultado [50000] | p95 (ms) | 97,8 (92,2 a 152) | 36,8 (35,7 a 45,5) | **Blood**, 2,66x |
| uma ficha [50000] | p50 (ms) | 0,210 (0,205 a 0,214) | 0,672 (0,666 a 0,680) | **Rust**, 3,20x |
| uma ficha [50000] | p95 (ms) | 0,244 (0,239 a 0,249) | 0,737 (0,725 a 0,805) | **Rust**, 3,02x |
| uma ficha [50000] | p99 (ms) | 0,262 (0,252 a 0,274) | 0,793 (0,755 a 1,19) | **Rust**, 3,03x |
| vizinhos da ficha [50000] | p50 (ms) | 74,5 (73,1 a 76,5) | 76,1 (69,5 a 91,8) | empate |
| vizinhos da ficha [50000] | p95 (ms) | 78,9 (75,9 a 89,7) | 83,6 (73,9 a 101) | empate |
| resumo [50000] | p50 (ms) | 5,13 (4,95 a 6,09) | 3,15 (3,09 a 3,83) | **Blood**, 1,63x |
| resumo [50000] | p95 (ms) | 5,86 (5,25 a 6,75) | 3,37 (3,18 a 5,44) | **Blood**, 1,74x |
| resumo [50000] | p99 (ms) | 6,50 (5,88 a 7,77) | 3,65 (3,24 a 6,59) | **Blood**, 1,78x |
| lendo [50000] | memória no pico (MB) | 22,0 (21,9 a 24,4) | 112 (111 a 112) | **Rust**, 5,07x |
| busca por telefone [50000] | p99 (ms) |  | 52,7 (50,6 a 60,1) | sem veredito, de 10 rodadas: Rust 0, Blood 9, Rust de novo 0 |
| busca sem resultado [50000] | p99 (ms) |  | 43,4 (36,2 a 50,0) | sem veredito, de 10 rodadas: Rust 0, Rust de novo 0 |

## Windows, entrada

Windows Server 2025 Datacenter, AMD EPYC 9V74 80-Core Processor, 4 núcleos, 16 GB.

| teste | medida | Rust | Blood | resultado |
|---|---|---:|---:|---|
| criar, uma pessoa [50000] | p50 (ms) | 3,36 (3,27 a 4,88) | 3,11 (3,01 a 3,27) | empate |
| criar, uma pessoa [50000] | p95 (ms) | 5,68 (4,87 a 18,0) | 4,97 (4,38 a 21,8) | empate |
| criar, uma pessoa [50000] | p99 (ms) | 16,0 (9,85 a 92,9) | 16,3 (6,72 a 95,3) | empate |
| alterar, uma pessoa [50000] | p50 (ms) | 3,19 (3,11 a 3,36) | 3,03 (2,95 a 3,06) | empate |
| alterar, uma pessoa [50000] | p95 (ms) | 4,90 (4,42 a 7,22) | 4,51 (4,28 a 14,6) | empate |
| alterar, uma pessoa [50000] | p99 (ms) | 15,3 (7,18 a 78,0) | 6,96 (5,17 a 88,6) | empate |
| entrar com 2000 contatos [50000], 8 pessoas | total (s) | 8,65 (7,71 a 21,3) | 7,39 (7,12 a 11,2) | **Blood**, 1,17x |
| depois da entrada [50000] | banco no disco (MB) | 14,3 (14,3 a 14,3) | 11,0 (11,0 a 11,0) | **Blood**, 1,30x |

## Windows, pessoas

Windows Server 2025 Datacenter, AMD EPYC 7763 64-Core Processor, 4 núcleos, 16 GB.

| teste | medida | Rust | Blood | resultado |
|---|---|---:|---:|---|
| uso real, 1 pessoa [50000] | p50 (ms) | 4,62 (4,43 a 4,98) | 36,3 (35,9 a 39,8) | **Rust**, 7,86x |
| uso real, 1 pessoa [50000] | p95 (ms) | 101 (99,3 a 105) | 87,8 (81,6 a 91,2) | sem veredito, de 10 rodadas: Blood 9 |
| uso real, 1 pessoa [50000] | processador por pedido (ms) | 13,2 (11,5 a 15,0) | 37,2 (35,0 a 41,0) | **Rust**, 2,81x |
| uso real, 5 pessoas [50000] | p50 (ms) | 3,56 (3,14 a 3,79) | 36,5 (35,9 a 57,1) | **Rust**, 10,2x |
| uso real, 5 pessoas [50000] | p95 (ms) | 102 (99,5 a 104) | 106 (92,2 a 162) | empate |
| uso real, 5 pessoas [50000] | p99 (ms) | 107 (104 a 109) | 139 (123 a 174) | sem veredito, de 10 rodadas: Blood 9 |
| uso real, 5 pessoas [50000] | processador por pedido (ms) | 11,4 (10,7 a 13,4) | 27,7 (27,1 a 31,6) | **Rust**, 2,43x |
| uso real, 15 pessoas [50000] | p50 (ms) | 3,99 (3,80 a 4,33) | 183 (175 a 268) | **Rust**, 45,8x |
| uso real, 15 pessoas [50000] | p95 (ms) | 112 (110 a 114) | 314 (307 a 565) | **Rust**, 2,82x |
| uso real, 15 pessoas [50000] | p99 (ms) | 139 (132 a 145) | 531 (413 a 622) | **Rust**, 3,83x |
| uso real, 15 pessoas [50000] | processador por pedido (ms) | 13,3 (12,8 a 14,1) | 25,8 (25,1 a 28,9) | **Rust**, 1,93x |
| uso real, 50 pessoas [50000] | p50 (ms) | 78,3 (71,5 a 86,6) | 1331 (1281 a 1687) | **Rust**, 17,0x |
| uso real, 50 pessoas [50000] | p95 (ms) | 288 (268 a 308) | 1562 (1466 a 2145) | **Rust**, 5,42x |
| uso real, 50 pessoas [50000] | p99 (ms) | 353 (323 a 398) | 1634 (1537 a 2164) | **Rust**, 4,63x |
| uso real, 50 pessoas [50000] | processador por pedido (ms) | 22,1 (21,2 a 22,5) | 27,9 (27,3 a 31,0) | **Rust**, 1,26x |
| no limite, 1 pessoa [50000] | p50 (ms) | 3,56 (3,48 a 3,78) | 33,4 (32,8 a 37,0) | **Rust**, 9,36x |
| no limite, 1 pessoa [50000] | p95 (ms) | 99,6 (98,8 a 101) | 87,2 (82,1 a 98,2) | **Blood**, 1,14x |
| no limite, 1 pessoa [50000] | p99 (ms) | 104 (101 a 109) | 90,4 (84,6 a 134) | **Blood**, 1,15x |
| no limite, 1 pessoa [50000] | pedidos por segundo | 73,7 (73,0 a 75,4) | 33,4 (26,4 a 34,6) | **Rust**, 2,21x |
| no limite, 1 pessoa [50000] | processador por pedido (ms) | 13,3 (12,8 a 13,4) | 29,3 (28,5 a 31,8) | **Rust**, 2,20x |
| no limite, 5 pessoas [50000] | p50 (ms) | 9,95 (9,39 a 10,7) | 131 (129 a 162) | **Rust**, 13,2x |
| no limite, 5 pessoas [50000] | p95 (ms) | 196 (194 a 207) | 239 (217 a 280) | **Rust**, 1,22x |
| no limite, 5 pessoas [50000] | p99 (ms) | 213 (208 a 265) | 271 (249 a 371) | **Rust**, 1,27x |
| no limite, 5 pessoas [50000] | pedidos por segundo | 145 (135 a 147) | 35,8 (30,0 a 36,4) | **Rust**, 4,06x |
| no limite, 5 pessoas [50000] | processador por pedido (ms) | 25,5 (25,0 a 26,0) | 27,7 (26,9 a 31,1) | empate |
| no limite, 15 pessoas [50000] | p50 (ms) | 80,7 (68,2 a 97,4) | 388 (367 a 399) | **Rust**, 4,81x |
| no limite, 15 pessoas [50000] | p95 (ms) | 252 (240 a 323) | 566 (518 a 590) | **Rust**, 2,25x |
| no limite, 15 pessoas [50000] | p99 (ms) | 315 (273 a 405) | 626 (561 a 666) | **Rust**, 1,99x |
| no limite, 15 pessoas [50000] | pedidos por segundo | 144 (118 a 147) | 38,8 (37,4 a 39,8) | **Rust**, 3,70x |
| no limite, 15 pessoas [50000] | processador por pedido (ms) | 25,5 (24,9 a 25,9) | 25,4 (24,7 a 26,2) | empate |
| no limite, 50 pessoas [50000] | p50 (ms) | 311 (297 a 426) | 1467 (1395 a 1559) | **Rust**, 4,72x |
| no limite, 50 pessoas [50000] | p95 (ms) | 534 (499 a 770) | 1686 (1629 a 1807) | **Rust**, 3,15x |
| no limite, 50 pessoas [50000] | p99 (ms) | 628 (566 a 908) | 1740 (1656 a 1840) | **Rust**, 2,77x |
| no limite, 50 pessoas [50000] | pedidos por segundo | 169 (121 a 171) | 34,4 (32,8 a 35,6) | **Rust**, 4,91x |
| no limite, 50 pessoas [50000] | processador por pedido (ms) | 21,8 (21,4 a 22,3) | 28,7 (27,8 a 30,1) | **Rust**, 1,31x |
| com gente usando [50000] | memória no pico (MB) | 46,9 (45,5 a 48,5) | 49,0 (47,9 a 50,4) | empate |
| depois do uso [50000] | memória (MB) | 34,7 (32,0 a 45,5) | 24,4 (23,7 a 30,3) | **Blood**, 1,42x |
| uso real, 15 pessoas, um núcleo [50000] | p50 (ms) | 11,5 (5,44 a 12,4) | 199 (188 a 212) | **Rust**, 17,3x |
| uso real, 15 pessoas, um núcleo [50000] | p95 (ms) | 184 (155 a 247) | 354 (346 a 407) | **Rust**, 1,93x |
| uso real, 15 pessoas, um núcleo [50000] | p99 (ms) | 345 (279 a 401) | 411 (386 a 508) | **Rust**, 1,19x |
| uso real, 15 pessoas, um núcleo [50000] | processador por pedido (ms) | 10,6 (10,2 a 11,0) | 26,5 (25,5 a 26,9) | **Rust**, 2,51x |
| no limite, 15 pessoas, um núcleo [50000] | p50 (ms) | 166 (143 a 185) | 397 (375 a 406) | **Rust**, 2,40x |
| no limite, 15 pessoas, um núcleo [50000] | p95 (ms) | 605 (563 a 805) | 578 (528 a 617) | empate |
| no limite, 15 pessoas, um núcleo [50000] | p99 (ms) | 829 (667 a 2736) | 626 (550 a 667) | **Blood**, 1,32x |
| no limite, 15 pessoas, um núcleo [50000] | pedidos por segundo | 69,2 (61,0 a 76,2) | 37,6 (36,2 a 39,0) | **Rust**, 1,84x |
| no limite, 15 pessoas, um núcleo [50000] | processador por pedido (ms) | 14,1 (12,6 a 15,6) | 25,3 (24,6 a 26,6) | **Rust**, 1,79x |

## Windows, relatorio

Windows Server 2025 Datacenter, AMD EPYC 9V74 80-Core Processor, 4 núcleos, 16 GB.

| teste | medida | Rust | Blood | resultado |
|---|---|---:|---:|---|
| relatório em PDF [1000] | p50 (ms) | 23,4 (23,0 a 23,7) | 59,7 (59,1 a 64,0) | **Rust**, 2,55x |
| relatório em PDF [1000] | p95 (ms) | 26,8 (26,2 a 27,3) | 64,0 (62,6 a 87,7) | **Rust**, 2,39x |
| relatório em PDF [1000] | p99 (ms) | 28,3 (26,9 a 30,8) |  | sem veredito, de 10 rodadas: Blood 0 |
| relatório em PDF [1000] | processador por pedido (ms) | 26,2 (25,2 a 27,9) | 60,1 (59,0 a 66,7) | **Rust**, 2,30x |
| relatório em PDF [1000] | memória no pico (MB) | 14,1 (14,0 a 14,3) | 19,6 (19,4 a 20,2) | **Rust**, 1,39x |
| relatório em PDF [1000] | tamanho do arquivo (MB) | 0,095 (0,095 a 0,096) | 0,087 (0,087 a 0,088) | empate |
| uma ficha [1000], com um relatório saindo | p50 (ms) | 0,411 (0,371 a 0,481) | 8,84 (8,18 a 9,90) | **Rust**, 21,5x |
| uma ficha [1000], com um relatório saindo | p95 (ms) | 0,551 (0,483 a 0,616) | 14,1 (12,7 a 15,5) | **Rust**, 25,5x |
| uma ficha [1000], com um relatório saindo | p99 (ms) | 0,632 (0,532 a 1,13) |  | sem veredito, de 10 rodadas: Blood 0 |
| relatório em PDF [50000] | p50 (ms) | 1167 (1154 a 1267) | 2972 (2935 a 3160) | **Rust**, 2,55x |
| relatório em PDF [50000] | processador por pedido (ms) | 1273 (1247 a 1375) | 2961 (2922 a 3136) | **Rust**, 2,33x |
| relatório em PDF [50000] | memória no pico (MB) | 37,2 (36,7 a 39,7) | 187 (187 a 188) | **Rust**, 5,03x |
| relatório em PDF [50000] | tamanho do arquivo (MB) | 3,74 (3,73 a 3,74) | 3,18 (3,16 a 3,19) | **Blood**, 1,18x |
| uma ficha [50000], com um relatório saindo | p50 (ms) | 0,532 (0,508 a 0,572) | 1,12 (1,07 a 1,38) | **Rust**, 2,10x |
| uma ficha [50000], com um relatório saindo | p95 (ms) | 0,620 (0,601 a 0,667) | 2359 (1479 a 2390) | sem veredito, de 10 rodadas: Blood 9 |
| uma ficha [50000], com um relatório saindo | p99 (ms) | 0,777 (0,700 a 1,17) |  | sem veredito, de 10 rodadas: Blood 0, Rust de novo 9 |
