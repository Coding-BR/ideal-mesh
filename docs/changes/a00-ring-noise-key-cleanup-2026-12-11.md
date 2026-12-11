# A00 P43 — limpeza da chave Noise no Ring

P43 seguiu a chave ChaChaPoly de Snow 0.10.0 até Ring 0.17.14. `LessSafeKey`, `KeyInner` e a chave ChaCha são clonáveis; a chave ChaCha é armazenada em array e os tipos examinados não mostram `Drop` ou zeroização explícita. A troca feita por `CipherChaChaPoly::set` não mostra limpeza explícita da chave anterior.

Isto registra uma lacuna de higiene na fonte estática, sem demonstrar memória recuperável, vazamento ou vulnerabilidade. A revisão não cobre assembly, estado temporário de CPU, todos os alvos ou o comportamento do compilador; nenhum candidato foi executado.

Relatório [P43](../analysis/A00-P43-RING-NOISE-KEY-CLEANUP-2026-12-11.md). Sem alteração de código, dependências, interfaces ou arquitetura; sem nota ou decisão de adoção; gate A00 pendente.
