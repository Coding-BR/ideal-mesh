# A00 P440 — arquivos Cargo preparados para P35

Data: 15/12/2026. Arquivos de registry já existentes no cache local foram copiados para a mídia privada de cada candidato. Os locks foram extraídos dos objetos Git P439 e seus IDs de blob conferidos. Nenhum comando Cargo foi executado nos candidatos.

| Perfil | Entradas registry no lock | Archives copiados e SHA-256 conferido | Bytes dos archives | Pacotes locais no lock |
|---|---:|---:|---:|---:|
| FIPS | 448 | 448 | 56.304.577 | 1 |
| Freenet | 858 | 858 | 139.308.529 | 19 |
| rust-libp2p | 623 | 623 | 86.291.754 | 68 |

Os três locks declaram somente o registry crates.io e pacotes locais. Não há dependências Git nesses locks. Os arquivos `.crate` foram comparados ao checksum de cada entrada e verificados novamente após a cópia. A coleta inclui todos os pacotes de registry dos locks, inclusive variantes opcionais e de outros alvos. Os totais não representam o grafo compilado de um perfil específico.

## Identidade das cópias

| Perfil | SHA-256 de Cargo.lock | SHA-256 do inventário P438 após a cópia |
|---|---|---|
| FIPS | `70b1e2a25c3d626f9b4c006ab46456075f1ffdde0c2fd1a7529752aaf21e5b8a` | `7c69a21a2ce7b957f3820d8eaa0b8b7d188692273927a7f8c613fd3ee0307e47` |
| Freenet | `c0c1f0e19edc09b955a95314d482f2082d4a520639834859bc3b1ab9c26dfd3a` | `3fdb918101470b86ca97fe14a25458fd5220d680d86df1d13e035f909fbef697` |
| rust-libp2p | `2c76e9db134bcb20c0529f59ec40d03f0d54c2f50bf23678099fb7461c0d33a5` | `d3bb8c4849114a6aeab652692c0b7f78680a793afb5b7348a90216573d834314` |

Os inventários incluem o tar P439, o lock e os arquivos de registry. A verificação P438 passou nos três diretórios. Os arquivos ficam fora do repositório público.

## Limites

O cache foi armazenado em uma pasta de preparação. Ainda faltam os índices Cargo compatíveis, a configuração do registry, toolchains e ferramentas/bibliotecas nativas, mídia de sistema e verificação independente da proveniência. O checksum do lock confere os bytes do archive e não autentica o publicador. Não foi executada resolução `--frozen`, compilação ou teste dos candidatos. Os arquivos devem ser revalidados antes de uso na bancada aprovada. P35 e A00 seguem pendentes.

Referências [P439](A00-P439-PINNED-SOURCE-MEDIA-2026-12-15.md) e [P427](A00-P427-P35-PRIVATE-HYPERV-LAB-PROPOSAL-2026-12-15.md).
