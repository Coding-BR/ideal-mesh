# A00 — janela anti-replay FIPS em ARM 32-bit

**Objetivo:** revisar truncamento de counters FSP de 64 bits em aritmética dependente do tamanho de ponteiro.

**Escopo/interfaces:** leitura estática de `ReplayWindow`, decrypt do `NoiseSession`, cross-check Android armv7 declarado no CI e seleção ARM do pacote OpenWrt local, no FIPS v0.5.3 fixado em P82. Alvos e resultados de build não foram verificados. Nenhuma alteração upstream ou arquitetural no Ideal Mesh.

**Risco:** `u64 diff/shift as usize` antes do limite de 2048 pode deixar counters antigos aliasarem dentro da janela em ARM 32-bit. O peer precisa estar autenticado e gerar frames com counters altos; AEAD não é falsificada. Alvos 64-bit não alcançados; sem reprodução.

**Aceite desta análise:** seguir a conversão e provar o alcance de arquitetura. `git diff --check`; sem build, testes ou runtime.
