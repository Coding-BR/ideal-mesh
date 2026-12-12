# A00 P145 — intake de implementações Reticulum em Rust

- **Data:** 12/12/2026
- **Objetivo e escopo:** atualizar o inventário de ports Rust de Reticulum a partir de fontes públicas e commits fixados; apenas triagem de README, manifests, licenças e existência de CI/lockfile.
- **Mudança:** adicionados três projetos ao inventário e uma ficha parcial; o projeto jrl290, cujo README diz que não é alternativa para uso externo e marca API WIP, passa a referência P2. Total do inventário: 22.
- **Por quê:** identificar opções Rust que não constavam no inventário inicial e não presumir paridade de um único fork.
- **Riscos/interfaces:** maturidade e interoperabilidade não verificadas; licenças variam entre Reticulum License e MIT declarada, exigindo revisão de proveniência e compatibilidade. Nenhuma conclusão jurídica ou técnica de adoção.
- **Verificação:** `git ls-remote` e clones temporários limpos fixaram SHAs; leitura estática de README, Cargo.toml, LICENSE, toolchain e presença de CI/lockfile. `git diff --check` no Ideal Mesh. Sem execução de código, build, testes, interop, benchmark ou hardware.
- **Critérios de aceite:** registrar os candidatos e SHAs, preservar notas N/D, classificar apenas segundo o posicionamento expresso do projeto e listar verificações restantes.
- **Decisão:** priorizar leitura comparativa de protocolo/licença após triagem; não altera prioridade FIPS/Freenet nem aprova seleção. Gate A00 pendente.
- **Arquivos/índices:** P145, `FICHA-RETICULUM-RUST.md`, `CANDIDATOS.md`, `MATRIZ.md`, ETAPA-00, README, CHANGELOG, P23 e BASELINE.
- **Arquitetura e snapshots:** sem mudança de arquitetura, ADR ou snapshot; nenhum código ou dependência integrado.
