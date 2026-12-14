# A00 P254 — comparação de source de `directories@6.0.0`

- **Data:** 13/12/2026
- **Objetivo:** investigar se o upstream migrado no Codeberg oferece conteúdo verificável para o pin de crate não recuperado em P248.
- **Escopo:** consulta de refs/APIs, comparação estática entre o `.crate` verificado em P219/P231 e o `main` Codeberg; relatório e CSV por arquivo.
- **Resultado:** SHA `7ff1b6d...` continua indisponível e não há tag `6.0.0` nas refs consultadas. No `main` `1f285d9...`, dez dos 11 membros restantes após excluir os artifacts Cargo têm blobs idênticos; o README tem mudanças de URL e versão coerentes com o commit de migração. `Cargo.toml.orig` difere somente na URL do repositório.
- **Verificação:** checksum do archive coincidente com P219/P231; paths do tar validados; comparação de OIDs de blob para evitar conversão CRLF; `git diff --check`. Nenhum código, script, build ou teste do crate foi executado.
- **Limites:** o main é posterior ao crate e não recupera nem autentica o commit pinado, release ou publicador. P233 continua `source-unavailable`; sem substituição de pin.
- **Arquitetura e snapshots:** sem mudança de arquitetura; ADRs, requisitos, dependências, notas e snapshots permanecem inalterados.
