# Todas as tabelas

Saída de `mockcf-medida tabela`, um grupo de testes por vez. O texto está em [BENCHMARK.pt-BR.md](../../BENCHMARK.pt-BR.md).

## Linux, regras

Linux (Ubuntu 26.04), AMD EPYC 9V74 80-Core Processor, 4 núcleos, 16 GB.

| teste | medida | Rust | Blood | resultado |
|---|---|---:|---:|---|
| regra limpar | cada chamada (ns) | 138 (137 a 140) | 289 (288 a 293) | **Rust**, 2,10x |
| regra chave_busca | cada chamada (ns) | 324 (323 a 335) | 553 (548 a 575) | **Rust**, 1,71x |
| regra nome | cada chamada (ns) | 85,5 (84,7 a 86,3) | 124 (123 a 129) | **Rust**, 1,45x |
| regra telefone | cada chamada (ns) | 527 (523 a 532) | 940 (938 a 945) | **Rust**, 1,78x |
| regra cep | cada chamada (ns) | 330 (329 a 333) | 584 (582 a 586) | **Rust**, 1,77x |
| regra recortar | cada chamada (ns) | 0,983 (0,982 a 0,991) | 0,846 (0,845 a 0,852) | **Blood**, 1,16x |

## Linux, navegador

Linux (Ubuntu 26.04), AMD EPYC 9V74 80-Core Processor, 4 núcleos, 16 GB.

| teste | medida | Rust | Blood | resultado |
|---|---|---:|---:|---|
| navegador, tamanho | arquivo (KB) | 194 (194 a 194) | 104 (104 a 104) | **Blood**, 1,86x |
| navegador, tamanho | com gzip (KB) | 90,1 (90,1 a 90,1) | 39,1 (39,1 a 39,1) | **Blood**, 2,30x |
| navegador, limpar | cada chamada (ns) | 194 (191 a 204) | 766 (759 a 791) | **Rust**, 3,94x |
| navegador, chave_busca | cada chamada (ns) | 454 (445 a 465) | 1719 (1702 a 1813) | **Rust**, 3,78x |
| navegador, nome | cada chamada (ns) | 127 (124 a 140) | 402 (392 a 461) | **Rust**, 3,17x |
| navegador, telefone | cada chamada (ns) | 733 (718 a 744) | 2585 (2526 a 2994) | **Rust**, 3,53x |
| navegador, cep | cada chamada (ns) | 478 (474 a 498) | 1630 (1594 a 1851) | **Rust**, 3,41x |
| navegador, recortar | cada chamada (ns) | 1,52 (1,51 a 1,54) | 1,59 (1,59 a 1,62) | empate |
| navegador, módulo menor, tamanho | arquivo (KB) | 186 (186 a 186) | 95,0 (95,0 a 95,0) | **Blood**, 1,95x |
| navegador, módulo menor, tamanho | com gzip (KB) | 88,3 (88,3 a 88,3) | 36,8 (36,8 a 36,8) | **Blood**, 2,40x |
| navegador, módulo menor, limpar | cada chamada (ns) | 408 (395 a 477) | 927 (917 a 1001) | **Rust**, 2,27x |
| navegador, módulo menor, chave_busca | cada chamada (ns) | 962 (925 a 1010) | 1770 (1754 a 1863) | **Rust**, 1,84x |
| navegador, módulo menor, nome | cada chamada (ns) | 272 (260 a 279) | 528 (517 a 556) | **Rust**, 1,94x |
| navegador, módulo menor, telefone | cada chamada (ns) | 1488 (1447 a 1545) | 3167 (3095 a 3200) | **Rust**, 2,13x |
| navegador, módulo menor, cep | cada chamada (ns) | 973 (959 a 1025) | 2035 (1987 a 2122) | **Rust**, 2,09x |
| navegador, módulo menor, recortar | cada chamada (ns) | 8,44 (8,39 a 8,98) | 1,72 (1,71 a 1,77) | **Blood**, 4,90x |

## Windows, regras

Windows Server 2025 Datacenter, Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz, 4 núcleos, 16 GB.

| teste | medida | Rust | Blood | resultado |
|---|---|---:|---:|---|
| regra limpar | cada chamada (ns) | 262 (259 a 326) | 402 (394 a 408) | **Rust**, 1,53x |
| regra chave_busca | cada chamada (ns) | 629 (618 a 899) | 748 (743 a 771) | **Rust**, 1,19x |
| regra nome | cada chamada (ns) | 225 (223 a 245) | 179 (178 a 184) | **Blood**, 1,26x |
| regra telefone | cada chamada (ns) | 1215 (1205 a 1278) | 1321 (1308 a 1365) | empate |
| regra cep | cada chamada (ns) | 796 (790 a 937) | 799 (783 a 831) | empate |
| regra recortar | cada chamada (ns) | 1,11 (1,10 a 1,38) | 1,02 (1,02 a 1,04) | empate |

## Windows, navegador

Windows Server 2025 Datacenter, AMD EPYC 9V74 80-Core Processor, 4 núcleos, 16 GB.

| teste | medida | Rust | Blood | resultado |
|---|---|---:|---:|---|
| navegador, tamanho | arquivo (KB) | 194 (194 a 194) | 104 (104 a 104) | **Blood**, 1,86x |
| navegador, tamanho | com gzip (KB) | 90,1 (90,1 a 90,1) | 39,1 (39,1 a 39,1) | **Blood**, 2,30x |
| navegador, limpar | cada chamada (ns) | 199 (196 a 276) | 800 (772 a 956) | **Rust**, 4,03x |
| navegador, chave_busca | cada chamada (ns) | 467 (454 a 564) | 1786 (1771 a 2152) | **Rust**, 3,82x |
| navegador, nome | cada chamada (ns) | 129 (125 a 133) | 417 (412 a 505) | **Rust**, 3,24x |
| navegador, telefone | cada chamada (ns) | 749 (741 a 778) | 2642 (2593 a 3197) | **Rust**, 3,53x |
| navegador, cep | cada chamada (ns) | 492 (487 a 524) | 1673 (1632 a 1993) | **Rust**, 3,40x |
| navegador, recortar | cada chamada (ns) | 1,54 (1,53 a 1,60) | 1,62 (1,61 a 1,83) | empate |
| navegador, módulo menor, tamanho | arquivo (KB) | 186 (186 a 186) | 95,0 (95,0 a 95,0) | **Blood**, 1,95x |
| navegador, módulo menor, tamanho | com gzip (KB) | 88,3 (88,3 a 88,3) | 36,8 (36,8 a 36,8) | **Blood**, 2,40x |
| navegador, módulo menor, limpar | cada chamada (ns) | 408 (404 a 433) | 961 (935 a 1037) | **Rust**, 2,35x |
| navegador, módulo menor, chave_busca | cada chamada (ns) | 980 (954 a 1048) | 1819 (1807 a 1878) | **Rust**, 1,86x |
| navegador, módulo menor, nome | cada chamada (ns) | 271 (267 a 278) | 542 (531 a 563) | **Rust**, 2,00x |
| navegador, módulo menor, telefone | cada chamada (ns) | 1508 (1484 a 1564) | 3222 (3184 a 3250) | **Rust**, 2,14x |
| navegador, módulo menor, cep | cada chamada (ns) | 995 (982 a 1013) | 2071 (2050 a 2093) | **Rust**, 2,08x |
| navegador, módulo menor, recortar | cada chamada (ns) | 8,69 (8,59 a 8,86) | 1,75 (1,73 a 1,77) | **Blood**, 4,97x |
