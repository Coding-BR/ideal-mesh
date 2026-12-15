# G0 P465 — SBOM das ferramentas no recibo de CI

- **Objetivo** — gerar e verificar inventários CycloneDX para os dois executáveis próprios do workspace.
- **Escopo** — workflow de governança e artefatos da CI, usando o gerador Rust existente. Sem execução ou seleção de candidatos A00.
- **Riscos** — o gerador cobre dependências normal/build de uma raiz por vez e exclui dev. O inventário não substitui análise de licenças, vulnerabilidades ou do binário final.
- **Interfaces** — dois arquivos `.cdx.json` adicionais no artefato G0 e no recibo de build.
- **Aceite** — gerar cada SBOM duas vezes com o mesmo resultado, conferir commit, lock e referências, vincular hashes ao recibo e rejeitar alteração de um SBOM.
- **Arquitetura** — sem mudança de arquitetura, snapshot ou dependências.
- **Reversão** — reverter os passos de CI e retirar os arquivos SBOM do recibo.

## Verificação

Uma geração repetida do SBOM de `mesh-architecture` foi comparada em Linux local com Rust 1.95.0. A validação completa com Rust 1.100.1 e ambos os executáveis depende da execução do workflow.
