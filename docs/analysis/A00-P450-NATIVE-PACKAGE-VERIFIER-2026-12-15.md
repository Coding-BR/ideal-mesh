# A00 P450 — verificação dos pacotes nativos

Data: 15/12/2026. O observador Rust ganhou o comando `bundle native-verify MEDIA MANIFEST`. Ele confere os arquivos de `native/deb` pelo nome SHA-256, tamanho e conteúdo, além de comparar o manifesto embarcado com a referência fornecida.

Os testes incluem pacotes alterados, ausentes e extras, referência inválida, duplicatas, caminhos indevidos e links em Unix. A CLI retorna `0` para correspondência, `2` para divergência e `1` para entrada inválida ou falha de leitura.

O código foi compilado e os testes locais do workspace passaram com Rust GNU LLVM e o `rust-lld` disponível na sessão Windows. O novo comando verificou 140 pacotes em cada mídia FIPS, Freenet e rust-libp2p contra o [manifesto P447](A00-P447-APT-RESOLVED-PACKAGES-2026-12-15.json).

A ferramenta não autentica a referência nem verifica as assinaturas Ubuntu. A leitura pressupõe mídia estável. A instalação e a resolução offline ainda precisam de ensaio autorizado. P35 e Gate A00 continuam pendentes.
