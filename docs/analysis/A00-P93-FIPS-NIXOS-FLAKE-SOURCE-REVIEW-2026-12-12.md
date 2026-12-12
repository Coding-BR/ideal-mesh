# A00 P93 — pinning de fonte e validação do flake NixOS FIPS

Data: 12/12/2026

Estado: leitura estática do flake, lockfile e instruções NixOS no commit FIPS `f4a5b4a8e61e340e6be7551608109a5c399f8353` (`v0.5.3`). Nenhum comando Nix, build, instalação, atualização de lockfile ou configuração consumidora foi executado.

## Conclusão

O caminho Nix constrói o FIPS a partir do fonte e contém bons pins para a construção: `Cargo.lock`, toolchain Rust definida em `rust-toolchain.toml` com hash fixo no `flake.nix`, e `flake.lock` versionado com revisões e `narHash` para inputs como nixpkgs, Fenix e flake-utils. Isso fixa as dependências de build do checkout auditado.

A instrução genérica de consumo em `packaging/nixos/README.md` usa `url = "github:jmcorgan/fips"` sem tag ou commit. As notas do release `v0.5.3` complementam esse exemplo e recomendam `github:jmcorgan/fips/v0.5.3` seguido de `nix flake update fips`. O `flake.lock` que registra a revisão resolvida do FIPS pertence à configuração do consumidor; o lockfile upstream fixa os inputs de build deste flake, mas não a revisão escolhida pela máquina consumidora. O quick start genérico não explica o controle/revisão desse lock. Pela semântica Nix, `rev` identifica commit e `narHash` identifica o conteúdo NAR; a verificação do hash dá integridade em relação ao lockfile, não assinatura de autor nem proveniência independente.

A validação também é limitada: `doCheck = false` no pacote e o README upstream informa que apenas `.deb` tem teste de instalação, enquanto o flake não. Não foi encontrado workflow Nix específico em `.github/workflows`. A configuração declara `checks.fips`, mas nenhum `nix flake check`, build ou serviço NixOS foi executado nesta revisão.

Classificação: o flake fornece reprodução de dependências e integridade de fonte quando o consumidor mantém seu lockfile, mas a revisão do commit escolhido e a validação do serviço NixOS ficam no consumidor. Não é vulnerabilidade confirmada.

## Evidência observada

- `flake.nix` usa `nixpkgs/nixos-unstable`, `flake-utils` e Fenix; o `flake.lock` do checkout fixa revisões e hashes de conteúdo desses inputs. `fenix.fromToolchainFile` consulta `rust-toolchain.toml` com hash SRI fixo.
- O pacote usa a árvore do checkout como `src`, remove artefatos `target`, aponta `cargoLock.lockFile` para `Cargo.lock` e instala os quatro binários. O flag `doCheck = false` pula os testes Cargo no build Nix.
- `nixosModules.default` importa `packaging/nixos`. O guia genérico adiciona `github:jmcorgan/fips` como input sem declarar tag/commit e manda executar `nixos-rebuild switch --flake .#myhost`; as notas de `v0.5.3` recomendam usar `github:jmcorgan/fips/v0.5.3` e `nix flake update fips`. O lockfile consumido e sua revisão estão fora deste repositório.
- O README upstream diz que o caminho NixOS compila do fonte e que somente `.deb` é coberto pela suíte de instalação; declara que a flake não é testada por essa suíte. A busca estática nos workflows versionados não encontrou job de build ou smoke test Nix.
- Não encontrei updater ou mecanismo remoto de troca do pacote no código Nix; atualizações chegam pela mudança do input/lockfile do consumidor e posterior rebuild (P26 para a busca do updater no `src`).

## Recomendações para o Ideal Mesh

- Em cada configuração NixOS de produção, revisar a mudança da revisão/hash do input FIPS, manter `flake.lock` no controle de versão e executar um build/validação do serviço antes de atualizar hosts.
- Se NixOS for perfil escolhido, incluir no plano de validação um build Nix reproduzível e teste de ativação/parada do módulo em ambiente descartável. A revisão atual não prova que a configuração funciona em runtime.
- Se o upstream for usado como modelo de proveniência, vincular releases e recibos de build assinados ao mesmo commit que o lockfile resolve; hash isolado não substitui identidade de autor.

## Limites

- O lockfile de um consumidor, cache/substituter, assinatura de commits, configuração de NixOS e regras de atualização não foram consultados.
- O relatório não valida o módulo systemd, permissões do estado ou uso do daemon; P53 já registra que o YAML NixOS é `root:fips 0664` e pode conter `nsec` legível pelo grupo se configurado pelo operador.
- Não foram executados Nix, build, testes, atualização de fontes ou instalação. Nenhuma dependência, arquitetura ou snapshot foi alterado.
- Sem nota ou decisão de adoção. Gate A00 permanece PENDENTE.

## Referências fixadas

- FIPS `v0.5.3`, commit `f4a5b4a8e61e340e6be7551608109a5c399f8353`: [inputs e pin do toolchain](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/flake.nix#L4-L31); [fonte, Cargo.lock e testes desativados](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/flake.nix#L52-L90); [revisões e narHash do lockfile upstream](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/flake.lock#L1-L99); [módulo e instrução genérica de consumo](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/packaging/nixos/README.md#L5-L39); [pin de versão e atualização recomendados em v0.5.3](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/docs/releases/release-notes-v0.5.3.md#L232-L239); [cobertura de instalação declarada](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/README.md#L191-L200).
- [Manual Nix — referências, `rev` e `narHash`](https://nix.dev/manual/nix/2.32/command-ref/new-cli/nix3-flake.html#flake-reference-attributes); [manual Nix — criação e atualização de `flake.lock`](https://nix.dev/manual/nix/2.32/command-ref/new-cli/nix3-flake-update.html#description).
- [P26 — busca de updater no código](A00-P26-UPDATE-TELEMETRY-2026-12-11.md); [P53 — armazenamento e permissões da identidade](A00-P53-FIPS-IDENTITY-KEY-LIFECYCLE-REVIEW-2026-12-11.md); [P91 — assets de release](A00-P91-FIPS-RELEASE-ARTIFACT-TRUST-REVIEW-2026-12-11.md); [P92 — publicação AUR](A00-P92-FIPS-AUR-SOURCE-AND-PUBLISH-REVIEW-2026-12-11.md).
