# A00 — registro documental: armazenamento de chave PKARR

Data: 11/12/2026

## Escopo

P20 acompanhou `Keypair` no release PKARR `v9.0.0`, commit `345230027f17b94a322df385d8ce7b3dac294de3`, em relação ao caminho TLS RPK registrado em P19.

## Evidência registrada

- A API lê e grava segredo Ed25519 como hexadecimal sem criptografia; `Keypair` expõe os bytes e pode ser clonado.
- A função de arquivo aplica modo Unix `0600` após gravar; não define ACL Windows, escrita atômica, senha ou keystore.
- Adendo P21: `cargo tree` do artefato `pkarr 9.0.0` com `--features full` mostra `ed25519-dalek 3.0.0` sem `zeroize`. A árvore cobre a configuração do pacote publicada; a resolução Cargo de todos os membros/targets do workspace não foi executada.
- Testes-fonte cobrem roundtrip e entradas malformadas; não cobrem as propriedades de segurança do arquivo ou zeroização. Não executados.
- P19 mostra a mesma identidade de chave usada para assinar registros e autenticar o servidor RPK TLS.

## Impacto e verificações

Somente documentação e índices A00. Sem mudança normativa, dependência, API, código ou arquitetura. Leitura estática de implementação, manifests, lockfile e testes-fonte; a árvore de features foi consultada com `cargo tree`, sem build, teste ou execução de binário upstream. Matriz permanece N/D.

## Risco e reversão

O formato e a política de arquivo são responsabilidades do consumidor e não demonstram sozinhos o comportamento de ACL herdada no Windows. A árvore P21 demonstra ausência de `zeroize` na configuração `full` do pacote publicado, mas não substitui uma resolução de todos os membros e targets do workspace. Reverter o registro e as entradas remove apenas evidência documental.
