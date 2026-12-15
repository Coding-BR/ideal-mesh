# A00 P452 — verificador de cache Cargo

Data: 15/12/2026. A ferramenta `bundle cargo-verify` compara os arquivos `.crate` de uma mídia com os checksums do `Cargo.lock` de referência. A mídia também deve conter uma cópia idêntica do lock.

## Resultado da conferência privada

| Perfil | Archives conferidos | Pacotes locais no lock | Ausentes | Extras | Alterados | Lock idêntico |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| FIPS | 448 | 1 | 0 | 0 | 0 | Sim |
| Freenet | 858 | 19 | 0 | 0 | 0 | Sim |
| rust-libp2p | 623 | 68 | 0 | 0 | 0 | Sim |

As referências foram extraídas dos objetos Git fixados em P292 durante P440. Os SHA-256 dos locks foram conferidos novamente.

| Perfil | SHA-256 do lock |
| --- | --- |
| FIPS | `70b1e2a25c3d626f9b4c006ab46456075f1ffdde0c2fd1a7529752aaf21e5b8a` |
| Freenet | `c0c1f0e19edc09b955a95314d482f2082d4a520639834859bc3b1ab9c26dfd3a` |
| rust-libp2p | `2c76e9db134bcb20c0529f59ec40d03f0d54c2f50bf23678099fb7461c0d33a5` |

## Limites

O comando aceita locks Cargo 3 e 4 com fontes locais ou crates.io. Fontes Git e registries alternativos exigem verificação própria. O cache inclui todos os pacotes crates.io do lock, inclusive dependências condicionais e de desenvolvimento.

A identidade do lock depende da validação independente da referência. A leitura pressupõe mídia estável. Índices Cargo, assinaturas das toolchains, fontes e pacotes nativos mantêm verificações próprias. A conferência não demonstra compilação offline ou isolamento da bancada. O relatório conserva `lab_acceptance` como `not_assessed`.
