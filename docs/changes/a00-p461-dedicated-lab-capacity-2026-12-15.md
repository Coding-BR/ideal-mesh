# Registro A00 P461 — capacidade de laboratório dedicado

- **Objetivo:** preparar a seleção de laboratório dedicado solicitada pelo titular e medir recursos locais de forma reproduzível.
- **Escopo:** proposta de três máquinas Linux x86_64 e rede física isolada, com comando Rust de leitura de CPU lógica disponível, memória e espaço livre. Nenhuma máquina é provisionada.
- **Riscos:** os valores de capacidade são estimativas de planejamento. A coleta não comprova hardware dedicado, isolamento, identidade do host ou espaço local. Memória e disco livres variam.
- **Interfaces:** `mesh-lab-observe capacity build|peer DIRECTORY`, JSON sanitizado e testes de limites e entradas inválidas.
- **Aceite:** coleta sem privilégios, sem nomes de máquinas ou caminhos no relatório; código 2 quando metas estimadas não forem atingidas; testes na CI e plano de verificação física documentado.
- **Arquitetura:** sem mudança de arquitetura. P35 e G1/P408 permanecem pendentes por decisão do titular.
