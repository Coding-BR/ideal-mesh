# A00 P41 — primitives Noise rust-libp2p

P41 vinculou o padrão configurado `Noise_XX_25519_ChaChaPoly_SHA256` aos casos SHA256/ChaChaPoly suportados pelo `RingResolver` do Snow. O resolver customizado usa `rand::make_rng::<StdRng>()`, cuja fonte fixada é rand 0.10.3; a documentação da dependência descreve StdRng como ChaCha12/CSPRNG e o seed de `make_rng` vem de `ThreadRng`/`SysRng` nesse perfil.

No DH Curve25519, `SecretKey` tem limpeza em `Drop` e os temporários de chave em `set`/`generate` são zerados. A saída crua `ss` de `x25519()` é copiada ao buffer do Snow sem zeroização explícita neste caminho. É uma questão de higiene de segredo a revisar; não prova recuperação de memória nem confirma vulnerabilidade.

Relatório [P41](../analysis/A00-P41-RUST-LIBP2P-NOISE-PRIMITIVES-2026-12-11.md). Fonte fixada em `2fed78f074af91e0c7440eedd08b8f898ad4a3fe`; somente leitura estática, sem build/teste/handshake. Sem alteração de interfaces ou arquitetura, sem nota ou adoção; gate A00 pendente.
