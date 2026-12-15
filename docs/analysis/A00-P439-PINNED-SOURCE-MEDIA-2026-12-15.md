# A00 P439 — fontes fixadas preparadas para P35

Data: 15/12/2026. Três arquivos tar de fontes públicas foram preparados em armazenamento local privado, fora do repositório. A coleta cobre somente as fontes dos pins P292. A mídia completa e a bancada P35 continuam pendentes.

## Evidência observada

| Candidato | Commit P292 | Árvore Git | Arquivos Git verificados |
|---|---|---|---:|
| FIPS | `f4a5b4a8e61e340e6be7551608109a5c399f8353` | `800096a7d4fa7d08097541edf7de509b4c8ee034` | 847 |
| Freenet | `725d894a545d5c80abed12f53253413d800f336f` | `3b761ca22c703cc0a075570f986f8da2587bd1e8` | 1.191 |
| rust-libp2p | `2fed78f074af91e0c7440eedd08b8f898ad4a3fe` | `4b8af9bfac43440527556d0575d5858838d9bb3c` | 680 |

| Candidato | Bytes do tar | SHA-256 do tar |
|---|---:|---|
| FIPS | 16.865.280 | `fca1d540731f69c9e4fd2b26371ad2b50ea730c3b33d82807b3dd13c26c6b586` |
| Freenet | 61.378.560 | `a1e464e0f28867f30485016f28a6bbd46c16860682e6a642a3a8b3cbb394713e` |
| rust-libp2p | 6.010.880 | `1f452420fb866d267b22c23f6f781836368ba14e78fe1ec84cd78978d5cf81b9` |

Cada coleta usou um repositório Git bare, fetch raso do SHA completo por HTTPS, sem checkout ou submódulos, e `git archive --format=tar`. `git fsck --strict` passou nos três repositórios. O ID no cabeçalho de cada tar coincide com o commit. A comparação dos nomes com `git ls-tree -r` não encontrou omissões ou extras. Os bytes de cada arquivo e alvo de link simbólico no tar foram comparados aos IDs de blob Git, sem divergências. Nenhum gitlink foi encontrado nesses três commits.

O observador P438 gerou e verificou um inventário separado para cada tar. Os perfis registraram Linux x86_64 e as toolchains declaradas de FIPS (1.94.1) e Freenet (1.95.0). A toolchain de execução do rust-libp2p continua `unresolved`; seu `rust-version` 1.88.0 declara um mínimo no manifesto consultado.

## Limites e reprodução

Para reproduzir a origem, buscar cada SHA do [plano P292](A00-P292-COMPARATIVE-VALIDATION-PLAN-2026-12-14.md) em repositório bare privado, conferir `FETCH_HEAD^{commit}`, executar `git fsck --strict` e criar o tar com `git -c tar.umask=0000 archive --format=tar`. Registrar versão do Git, hash SHA-256 e tamanho do resultado. A coleta usou Git 2.47.1 para Windows. Verificar os blobs e o cabeçalho do tar contra o commit antes de aceitar o arquivo.

O arquivo tar não contém `.git` ou histórico. Builds que consultam Git exigem metadados ou overrides documentados em [P292](A00-P292-COMPARATIVE-VALIDATION-PLAN-2026-12-14.md). Faltam cache Cargo normal/build/dev e exemplos, dependências Git e índices, toolchains, ferramentas e bibliotecas nativas, mídia do sistema e verificação independente de origem e assinatura. O hash do tar identifica a cópia observada. Ele não autentica o autor upstream.

Nenhum código candidato foi executado ou importado no projeto. Não houve build, teste de candidato, criação de VM ou aceite de P35. O [plano P427](A00-P427-P35-PRIVATE-HYPERV-LAB-PROPOSAL-2026-12-15.md) e o Gate A00 permanecem pendentes.
