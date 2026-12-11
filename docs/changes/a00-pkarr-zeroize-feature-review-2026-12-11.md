# A00 — registro documental: feature `zeroize` do PKARR

Data: 11/12/2026

## Escopo

P21 complementa P20 para o release PKARR `v9.0.0`, commit `345230027f17b94a322df385d8ce7b3dac294de3`, consultando a árvore Cargo do pacote publicado com a feature `full`.

## Evidência registrada

- `cargo tree --locked -e features -i ed25519-dalek` mostra `ed25519-dalek 3.0.0` sem `zeroize`; features presentes: `alloc`, `pkcs8` e `signature`.
- A árvore é do `.crate` PKARR publicado com `--no-default-features --features full`; ela não é uma resolução do workspace inteiro.
- O root lista `pkarr`, `relay` e `bindings/js`; os manifests dos dois últimos usam o PKARR local e não declaram `ed25519-dalek` diretamente.
- O relay pede recursos PKARR `dht`/`lmdb-cache`; bindings JS pede `relays`. Não se executou `cargo tree --workspace` com todos os membros, targets e dependências de desenvolvimento.
- Sem build, teste, benchmark, nota, adoção ou alteração de código/arquitetura.

## Impacto e reversão

Somente documentação e índices A00. A feature `zeroize` não está habilitada na configuração `full` verificada, então a limpeza condicional de `SigningKey` não pode ser presumida para esse perfil. A conclusão não é generalizada para todo consumidor/workspace. Reverter o registro remove apenas evidência documental.
