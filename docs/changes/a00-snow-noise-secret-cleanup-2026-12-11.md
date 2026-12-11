# A00 P42 — limpeza de segredos no Snow

P42 seguiu P41 para Snow 0.10.0. O perfil seleciona `ring-resolver` com `default-features = false`; o manifest do Snow não declara feature `zeroize`, e a varredura nominal da fonte não encontrou chamadas de limpeza. `handshakestate` mantém o resultado DH em array, e `symmetricstate` guarda `ck` e cria arrays temporários de HKDF/cipher sem zeroização explícita nos caminhos lidos.

Isto amplia uma questão de higiene de segredo, sem provar recuperação de memória ou vulnerabilidade. O descarte de chaves internas do backend Ring continua sem revisão; nenhum candidato foi executado.

Relatório [P42](../analysis/A00-P42-SNOW-NOISE-SECRET-CLEANUP-2026-12-11.md). Sem alteração de código, dependências, interfaces ou arquitetura; sem nota ou decisão de adoção; gate A00 pendente.
