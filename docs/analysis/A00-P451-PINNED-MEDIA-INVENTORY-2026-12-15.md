# A00 P451 — verificação com hash do inventário fixado

Data: 15/12/2026. O observador recebeu o modo `bundle verify-pinned`, que confere o SHA-256 do inventário antes de ler a árvore de mídia. O comando `bundle verify` continua disponível.

Os testes de unidade e CLI cobrem hash correto, divergente e inválido. O teste com uma árvore inexistente confirma que a divergência do hash interrompe a leitura. A compilação otimizada e os testes do workspace passaram localmente.

O modo novo verificou as três mídias privadas contra os hashes publicados em [P448](A00-P448-PROFILE-MEDIA-ASSEMBLY-2026-12-15.md) e [P449](A00-P449-RUST-LIBP2P-TOOLCHAIN-SELECTION-2026-12-15.md). Os três relatórios retornaram `matches=true`, `manifest_hash_matches=true` e `media_checked=true`.

O hash esperado precisa vir de uma referência independente confiável. A verificação não autentica essa referência, não valida instalação e mantém o aceite da bancada como `not_assessed`.
