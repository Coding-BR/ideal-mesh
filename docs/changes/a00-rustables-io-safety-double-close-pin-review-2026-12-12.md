# A00 P165 — análise da regressão de IO Safety no pin `rustables`

- **Data:** 12/12/2026
- **Objetivo e escopo:** cruzar a issue upstream #12 e a MR !23 com a versão `rustables 0.8.8` efetivamente resolvida pelo FIPS v0.5.3; separar essa regressão do achado P148.
- **Mudança:** registrado que a issue descreve abort por duplo fechamento do FD em `0.8.7`; a correção upstream remove o helper que fechava manualmente um `RawFd` ainda pertencente ao `OwnedFd`. O pacote `0.8.8` pinado não contém esse helper nem chamada `nix::unistd::close`.
- **Pins/evidência:** versão `0.8.8`, checksum SHA-256 `9dcec6ec717f4e94e85d1a576e9ed696d933f4a89aff3d33d8363703ac97bc7d`, VCS `81e36090615defa5832847dcc54c63c008bc5c2e`; issue #12 e MR !23 upstream.
- **Efeito e limites:** não foi atribuído o abort de `0.8.7` ao FIPS v0.5.3. Ausência do mecanismo foi verificada estaticamente, sem teste/runtime. P148 continua sendo um bloqueio separado na mesma versão `0.8.8`.
- **Verificação:** leitura estática do artefato e do call site FIPS; nenhum build, teste, Miri, sanitizer, syscall ou firewall executado. `git diff --check` aplicado às alterações documentais.
- **Decisão:** sem seleção, integração, alteração de dependência ou nota; Gate A00 PENDENTE.
- **Arquitetura e snapshots:** sem mudança; ADRs, requisitos e snapshots mantidos.
