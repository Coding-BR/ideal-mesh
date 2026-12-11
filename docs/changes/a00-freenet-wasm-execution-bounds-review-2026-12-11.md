# A00 — revisão estática de limites WASM Freenet

Adiciona P46 com leitura estática do Freenet core v0.2.176 no commit `b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac`. Registra filtragem de módulos, interrupção por época, orçamento de chamadas host, limites individuais de memória e stack, renovação de Store e limite do backstop diante de trabalho síncrono não cancelável. Nenhum build, teste ou runtime foi executado; nenhuma vulnerabilidade foi confirmada e nenhuma adoção foi recomendada.
