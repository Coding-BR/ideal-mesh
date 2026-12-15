# A00 P421 — rechecagem das branches upstream após P360

Data: 15/12/2026. **Revisão read-only de ponteiros e diferenças públicas; não é reauditoria dos candidatos.**

## Objetivo e método

Atualizar os ponteiros móveis que P360 registrou em 14/12/2026 e classificar se os deltas mudam o trabalho sobre os pins P292. Li as refs atuais com git ls-remote e comparei os commits públicos via GitHub. Releases e branches continuam sendo linhas de evidência distintas; nenhum branch móvel substitui um pin.

## Resultado das branches

| Perfil | Head registrado em P360 | Head consultado agora | Delta observado | Leitura para A00 |
|---|---|---|---|---|
| FIPS master | b3f89101f18eb8beeb3b25706df83231d5b9df72 | 5bdff67513cf88362f11242eae9196562b9999ca | 5 commits. O compare lista apenas workflow FreeBSD, changelog, notas v0.5.4, how-tos e documentação OpenWrt; nenhum caminho Rust aparece na lista de arquivos alterados. | Delta de release-prep/documentação/CI, sem nova alteração de source identificada neste intervalo. A página de releases consultada em P420 ainda aponta v0.5.3; manter separação do pin. |
| Freenet main | 8b109141a58928089ae87b7d12d454b48278865b | c34225a5f5d4c6cba03707f228b5000e6ae449fe | 1 commit: ContractRequest::Unsubscribe libera uma vaga de assinatura do cliente (#6835), com mudanças no client API, lifecycle de hosting/interesses e testes associados. | Mudança de comportamento na camada de serviços/contratos; não é uma nova release nem substitui o perfil v0.2.177. Se Freenet voltar a ser avaliado para serviço/contrato, revisar o delta nessa camada. Não muda o papel de transporte G1. |
| rust-libp2p master | 7105dc9163976f9e748880f6b31a1c8e0bd3fa95 | 7105dc9163976f9e748880f6b31a1c8e0bd3fa95 | Sem avanço detectado. | Nenhuma atualização de branch desde P360/P282. |

### FIPS — conteúdo do delta

O head 5bdff675 incorpora o catch-up das notas e do changelog v0.5.4, ajusta o pin da ação FreeBSD e atualiza a documentação OpenWrt. A lista pública de arquivos do compare não contém código Rust. A existência de notas v0.5.4 na branch, por si só, não confirma release: na verificação P420 a página oficial ainda mostrava v0.5.3 como Latest, e a consulta de refs não encontrou a tag v0.5.4.

### Freenet — conteúdo do delta

O commit c34225a altera o caminho de eventos do cliente e a gestão da inscrição/hosting para permitir unsubscribe de um contrato sem desconectar o cliente. A comparação inclui testes de limite de assinantes. Isso informa o papel de serviço/contrato e o ciclo de vida da API de aplicação; o pin release v0.2.177 e a análise de bootstrap P149 permanecem evidências separadas.

## Addendum P423 — notas provisórias FIPS v0.5.4

Na rechecagem de 15/12, `master` continua em `5bdff67513cf88362f11242eae9196562b9999ca`; `git ls-remote` não encontrou tag v0.5.4, e a página oficial ainda mostra v0.5.3 como Latest. As notas v0.5.4 permanecem explicitamente provisórias. Seu replay de `msg1` é sobre continuidade do peering e não substitui P292-FIP-01; o custo de `msg2` forjado tampouco demonstra limiter multi-peer de rekey FMP de FIP-02. O texto não cobre FIP-03. P292 continua no pin v0.5.3; ver [P423](A00-P423-FIPS-V054-PROVISIONAL-NOTES-P292-CROSSWALK-2026-12-15.md).

## Efeito no Gate A00

Os ponteiros móveis ficam atualizados em relação a P360. O delta FIPS observado não traz arquivo de implementação na diferença entre os heads consultados; o delta Freenet acrescenta comportamento de cliente/contrato que pode ser relevante a esse papel, mas não altera o perfil de transporte G1 nem a seleção de candidato. O branch rust-libp2p não mudou.

P292 continua preso aos releases conferidos em P420. Nenhuma nota foi atribuída e nenhum candidato foi selecionado. A00, decisão do escopo G1, P35, execução comparativa, licença/proveniência e revisão independente continuam pendentes.

## Limites

Usei git ls-remote para os ponteiros e o compare público de commits para contagem e caminhos modificados. Para Freenet, a mensagem e a lista de arquivos do commit público identificam o comportamento adicionado; não li todo o patch nem executei os testes upstream. Não baixei, compilei ou executei candidato. A ausência de caminho Rust no compare FIPS vale somente para o intervalo exato entre os dois SHAs indicados.

## Fontes

- [Compare FIPS P360→head](https://github.com/jmcorgan/fips/compare/b3f89101f18eb8beeb3b25706df83231d5b9df72...5bdff67513cf88362f11242eae9196562b9999ca) · [commit FIPS head](https://github.com/jmcorgan/fips/commit/5bdff67513cf88362f11242eae9196562b9999ca).
- [Compare Freenet P360→head](https://github.com/freenet/freenet-core/compare/8b109141a58928089ae87b7d12d454b48278865b...c34225a5f5d4c6cba03707f228b5000e6ae449fe) · [commit unsubscribe](https://github.com/freenet/freenet-core/commit/c34225a5f5d4c6cba03707f228b5000e6ae449fe).
- [Head rust-libp2p](https://github.com/libp2p/rust-libp2p/commit/7105dc9163976f9e748880f6b31a1c8e0bd3fa95) · [P360 — rebaseline anterior](A00-P360-UPSTREAM-REFERENCE-REBASELINE-2026-12-14.md) · [P420 — posição atual dos releases](A00-P420-UPSTREAM-LATEST-RELEASE-PIN-RECHECK-2026-12-15.md).

## Addendum P422 — detalhe do unsubscribe no Freenet main

O commit c34225a implementa Unsubscribe seletivo por cliente/contrato, eleva freenet-stdlib de 0.12.1 para 0.12.4 e acrescenta testes-fonte de interesse e remoção. O handler aguarda PUT enfileirado, serializa registro/remoção por chave, libera o interesse WebSocket do último cliente e responde was_subscribed. Os comentários dizem que requests continuam concorrentes e o cliente precisa esperar Subscribe; também apontam auto-subscribe Delegate sem hold de refcount correspondente como preexistente. [P422](A00-P422-FREENET-UNSUBSCRIBE-BRANCH-STATIC-REVIEW-2026-12-15.md).
