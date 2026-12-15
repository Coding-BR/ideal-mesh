# A00 P360 — rebaseline dos releases e branches prioritários

Data: 14/12/2026. **Consulta read-only às APIs públicas do GitHub; sem build, teste ou execução de candidatos.**

## Aceite e escopo

Confirmar se os pins P292/P307 continuam nas releases estáveis mais recentes e atualizar os ponteiros móveis usados em análises de branch. Releases são a base dos perfis comparativos; branches são evidência separada e não substituem os pins sem nova decisão.

## Releases e SHAs confirmados

| Candidato | Release estável mais recente consultada | SHA confirmado |
|---|---|---|
| FIPS | [`v0.5.3`](https://github.com/jmcorgan/fips/releases/tag/v0.5.3), publicada em 16/10/2026 | [`f4a5b4a8e61e340e6be7551608109a5c399f8353`](https://github.com/jmcorgan/fips/commit/f4a5b4a8e61e340e6be7551608109a5c399f8353) |
| Freenet | [`v0.2.177`](https://github.com/freenet/freenet-core/releases/tag/v0.2.177), publicada em 12/12/2026 | [`725d894a545d5c80abed12f53253413d800f336f`](https://github.com/freenet/freenet-core/commit/725d894a545d5c80abed12f53253413d800f336f) |
| rust-libp2p | [`v0.57.1`](https://github.com/libp2p/rust-libp2p/releases/tag/v0.57.1), publicada em 15/10/2026 | [`2fed78f074af91e0c7440eedd08b8f898ad4a3fe`](https://github.com/libp2p/rust-libp2p/commit/2fed78f074af91e0c7440eedd08b8f898ad4a3fe) |

Os três continuam sendo as releases estáveis mais recentes nas listas consultadas e os SHAs coincidem com os pins P292/P307. A base de release não mudou.

## Branches móveis desde P265/P282

- **FIPS `master`:** avançou de `10c95bf451af0ee4115f55a8a126242eec0b91aa` (P290) para [`b3f89101f18eb8beeb3b25706df83231d5b9df72`](https://github.com/jmcorgan/fips/commit/b3f89101f18eb8beeb3b25706df83231d5b9df72), três commits à frente. A comparação mostra que o branch reverte a mudança que contava um rekey concluído como atividade para o timeout de sessão: o sweep volta a medir `last_activity` de dados de aplicação e o arquivo de integração `idle_rekey.rs` (409 linhas) é removido. A mensagem upstream justifica a reversão por incompatibilidade em malha mista: um nó atualizado poderia manter a sessão após rekey enquanto um peer antigo já a havia removido. Isso é delta do branch `master`; não altera o pin release `v0.5.3` nem substitui a conclusão P290 sobre o SHA anterior. [Comparação P290→head](https://github.com/jmcorgan/fips/compare/10c95bf451af0ee4115f55a8a126242eec0b91aa...b3f89101f18eb8beeb3b25706df83231d5b9df72) · [reversão](https://github.com/jmcorgan/fips/commit/968dc97b8db3041aaba8d63eb764fe5c4941882a).
- **Freenet `main`:** avançou de `50ebd687ca3ef9cf9075032af3328b58d05c49bf` (P265) para [`8b109141a58928089ae87b7d12d454b48278865b`](https://github.com/freenet/freenet-core/commit/8b109141a58928089ae87b7d12d454b48278865b), três commits à frente. Dois corrigem mensagens de erro de incompatibilidade de versão; o terceiro adiciona geolocalização para web apps com consentimento por app no shell, alterando a ponte do shell e os prompts de permissões e adicionando testes. Essa superfície de permissão merece leitura própria se `main` for usado como referência; não altera o pin release `.177` nem o comportamento do workspace Ideal Mesh, que não contém runtime de app. [Comparação P265→head](https://github.com/freenet/freenet-core/compare/50ebd687ca3ef9cf9075032af3328b58d05c49bf...8b109141a58928089ae87b7d12d454b48278865b).
- **rust-libp2p `master`:** permanece em [`7105dc9163976f9e748880f6b31a1c8e0bd3fa95`](https://github.com/libp2p/rust-libp2p/commit/7105dc9163976f9e748880f6b31a1c8e0bd3fa95), igual ao recheck P282; release `v0.57.1` também inalterada.

## Efeito no Gate A00

P360 substitui somente os ponteiros móveis de branch registrados em P265/P282. As versões e hashes de release usados no plano P292 continuam atuais. As mudanças recentes de branch não foram classificadas contra todos os critérios de P292 nem testadas; FIPS `master` e Freenet `main` precisam de análises separadas se forem considerados. Nenhuma nota, seleção, dependência ou requisito foi alterado. P35, P292 e Gate A00 permanecem pendentes.

## Referências locais

- [P265 — baseline anterior](A00-P265-GATE-READINESS-REBASELINE-2026-12-14.md) · [P282 — rust-libp2p](A00-P282-RUST-LIBP2P-RELAY-PR-CHECK-RECHECK-2026-12-14.md) · [P307 — pins de release](A00-P307-P35-CURRENT-PIN-REBASELINE-2026-12-14.md).

## Addendum P421 — heads móveis em 15/12/2026

FIPS master avançou de b3f89101f18eb8beeb3b25706df83231d5b9df72 para 5bdff67513cf88362f11242eae9196562b9999ca em cinco commits; o compare mostra somente workflow, changelog, notas v0.5.4 e documentação, sem arquivo Rust alterado nesse intervalo. Freenet main avançou de 8b109141a58928089ae87b7d12d454b48278865b para c34225a5f5d4c6cba03707f228b5000e6ae449fe com unsubscribe seletivo de contrato no client API/hosting. rust-libp2p master continua em 7105dc9163976f9e748880f6b31a1c8e0bd3fa95. P292 segue nos pins de release P420; nenhuma nota ou seleção muda. [P421](A00-P421-UPSTREAM-BRANCH-HEAD-RECHECK-2026-12-15.md).
