# A00 P93 — pinning e validação do flake NixOS FIPS

- Revisados estaticamente o `flake.nix`, `flake.lock`, módulo e instruções NixOS do FIPS `v0.5.3` no SHA fixado.
- Incorporadas as notas do release `v0.5.3`, que recomendam input NixOS versionado e atualização explícita do lock do consumidor; o guia genérico ainda mostra URL sem versão.
- Registrados os pins de toolchain/Cargo e dependências do flake; a revisão do próprio input FIPS depende do `flake.lock` da configuração consumidora.
- Documentados `doCheck = false`, ausência de workflow Nix específico e ausência de teste de instalação do flake na cobertura declarada pelo upstream.
- Atualizados a ficha FIPS, inventário de candidatos, ETAPA-00, prontidão A00, README e changelog. Sem mudança arquitetural ou de dependências.
- Sem execução de Nix, build, testes ou instalação.
