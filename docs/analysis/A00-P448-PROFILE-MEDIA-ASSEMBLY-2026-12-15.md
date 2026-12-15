# A00 P448 — mídia privada organizada por perfil

Data: 15/12/2026. Foram montados três diretórios privados com fontes, repositório Git bare, lock, cache e índice Cargo, 140 pacotes nativos e índices Ubuntu assinados. FIPS e Freenet incluem seus instaladores Rust assinados. A ISO P443 permanece separada. Nenhum instalador ou candidato foi executado.

| Perfil | Toolchain declarada | Arquivos inventariados | Bytes | SHA-256 do inventário |
| --- | --- | ---: | ---: | --- |
| FIPS | `1.94.1` | 1.025 | 690.305.499 | `3b3d368e28f4bf67e80aef26f709b7048d7b278a82b4ab9c882a7c1edc8e1421` |
| Freenet | `1.95.0` | 1.763 | 863.330.586 | `2440bca20f16582f7ba44b765f13ea581c1a138753cba6c3b4f89c375e9d6632` |
| rust-libp2p | `unresolved` | 1.349 | 348.903.937 | `50c3375a2837974dee85a87b2f88cfe68f431a657d157a2ff50c36f6cf5b8b50` |

## Organização e verificações

- `source.git` contém o pin em `refs/heads/p35-pin`, com `HEAD` apontando para ele. Uma clonagem local sem checkout recuperou o SHA esperado nos três perfis. Os repositórios continuam rasos.
- `source.tar` e `Cargo.lock` coincidiram com os inventários P441. Os arquivos do cache e índice foram comparados por tamanho e SHA-256 com os mesmos inventários.
- `cargo-home/registry` organiza os arquivos de registry no layout de cache e índice observado em P441. A compatibilidade com Cargo Linux ainda requer ensaio.
- `native/deb` usa o SHA-256 como nome do arquivo. `native/manifest.json` associa cada hash ao nome e caminho Ubuntu do [plano P447](A00-P447-APT-RESOLVED-PACKAGES-2026-12-15.json). Os 140 tamanhos e hashes coincidiram em cada perfil. As assinaturas Ubuntu e os hashes dos seis índices foram revalidados nas cópias.
- Os instaladores Rust incluídos passaram na verificação de assinatura P442. O observador P438 inventariou e verificou cada árvore completa, com os inventários e resultados mantidos fora dessas árvores.

## Limites

O inventário registra os bytes observados e precisa ser autenticado por referência independente. A mídia rust-libp2p aguarda a escolha de toolchain. O plano APT foi resolvido com estado vazio e precisa ser conciliado com a instalação real da ISO. A origem dos índices Cargo e a operação offline ainda exigem validação independente.

A compilação local adicional do observador não foi concluída por falta de `link.exe` e do linker GNU LLVM na sessão Windows. A montagem usou o executável local previamente disponível do observador P438, com seu diretório de DLLs na sessão. A CI Linux compila o código do observador. P35 e Gate A00 permanecem pendentes de aprovação e ensaio autorizado. [P427](A00-P427-P35-PRIVATE-HYPERV-LAB-PROPOSAL-2026-12-15.md).
