# A00 P182 — isolamento dos testes de descoberta de versão no Freenet

Data: 12/12/2026.

## Objetivo, escopo e aceite

Revisar o [PR #6809](https://github.com/freenet/freenet-core/pull/6809), que remove interferência entre os testes de contagem do tracker de versões descobertas em handshakes. O aceite desta revisão é conferir se o estado de produção ou o caminho de auto-update mudou, se os testes novos realmente competem com o tracker global e se a issue irmã #6810 permanece separada.

O merge commit `fc5b64c3a407023cb44f11b8552ab69f79e1a1fa` é ancestral do baseline `v0.2.177` (`725d894a545d5c80abed12f53253413d800f336f`) e do `main` upstream consultado (`997f6ee73db9f4f6cea026e386fed5121edfb69e`). Leitura estática da fonte e dos testes; nenhuma suíte, build, script ou benchmark foi executado aqui.

## Alteração e efeito no runtime

Antes, as regras de contagem residiam diretamente no `static Mutex<Option<HighestSeenVersion>>`. Cada handshake reportava a essa instância compartilhada, que também era lida pelo processo de atualização. Os testes resetavam e consultavam o mesmo estado; um handshake concorrente de outro teste podia alterar a contagem durante uma asserção.

O PR extrai a mesma contagem para o tipo privado `VersionTracker`, que possui um `Mutex<Option<HighestSeenVersion>>`. `report_peer_version` e `get_highest_seen_version` continuam delegando para uma única instância global estática em produção. O diff preserva a recuperação de mutex envenenado, a regra de ignorar versões inferiores, reiniciar a contagem para uma versão superior e incrementar com saturação quando a versão é igual. São exigidos dois relatos da versão mais alta para que ela seja considerada. Esse contador mede relatos/handshakes, não identidades distintas; a mudança não altera nem fortalece esse modelo.

Os testes da lógica de contagem agora criam sua própria `VersionTracker`, removendo o reset global e a serialização entre esses testes. Um teste mantém uma thread reportando versão mais alta ao singleton enquanto executa 10.000 verificações em instâncias locais, cobrindo diretamente o padrão de interferência. Outro teste passa duas versões pelo helper usado no handshake e lê o resultado pela função que o binário consulta no caminho de auto-update. Ele usa a maior versão codificável e deixa esse valor no singleton ao final; a busca estática não encontrou outro teste da biblioteca que leia esse getter. A alteração confirma a separação do estado de teste sem alterar o caminho de produção.

## Corrida irmã ainda aberta

A [issue #6810](https://github.com/freenet/freenet-core/issues/6810) continua aberta e descreve outra colisão de teste, fora do tracker alterado por #6809. Em `auto_update.rs`, `test_version_mismatch_flag` limpa e consulta `VERSION_MISMATCH_DETECTED`, enquanto `test_mismatch_generation_increments` chama `signal_version_mismatch` sobre o mesmo flag global. Nenhum dos dois usa `#[serial]` ou estado privado. Se o segundo teste sinalizar depois da limpeza final do primeiro e antes de sua asserção “desligado”, a primeira pode falhar sob `cargo test` paralelo. O caminho de produção usa esse flag global intencionalmente; a interferência descrita é entre testes, sem defeito de runtime demonstrado.

O issue relata que o CI usa nextest com um processo por teste e que a condição ainda não foi reproduzida; a leitura da fonte confirma a interleaving possível, não sua frequência. Portanto, #6809 corrige a corrida do tracker de versão, mas não elimina todas as corridas entre testes de estado global na área de atualização.

## Validação upstream e limites

O PR descreve testes novos de isolamento e de encadeamento handshake → getter do auto-update, mutation checks e clippy. A merge queue informa 29 checks aprovados. A página também exibe alerta de regressão nos benchmarks estendidos; o workflow concluiu com status `Success`, mas a página pública não carrega os resultados detalhados e pede autenticação para os logs. Não é possível atribuir esse sinal à refatoração, nem concluir desempenho; nada foi medido nesta revisão.

## Fontes fixadas

- [PR #6809 e checks do merge](https://github.com/freenet/freenet-core/pull/6809) · [merge commit `fc5b64c3`](https://github.com/freenet/freenet-core/commit/fc5b64c3a407023cb44f11b8552ab69f79e1a1fa) · [release `v0.2.177`](https://github.com/freenet/freenet-core/releases/tag/v0.2.177)
- [`VersionTracker`, singleton e APIs de produção](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/transport.rs#L71-L165) · [testes isolados e concorrente determinístico](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/transport.rs#L1435-L1539)
- [Leitura da versão no helper de handshake e teste do caminho ao getter](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/transport/connection_handler.rs#L31-L65) · [teste de integração do tracker global](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/transport/connection_handler.rs#L151-L174) · [consumo no loop de auto-update](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/bin/freenet.rs#L965-L980)
- [Flag global de incompatibilidade](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/transport.rs#L31-L59) · [testes concorrentes sem serialização](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/bin/commands/auto_update.rs#L3011-L3044) · [issue #6810](https://github.com/freenet/freenet-core/issues/6810)
- [Execução dos benchmarks estendidos](https://github.com/freenet/freenet-core/actions/runs/48732592162)

## Resultado para o Gate A00

O PR isola corretamente os testes de contagem de versão sem mudar o singleton e as regras usados em runtime. A evidência melhora a confiança nesses testes e inclui uma checagem do caminho do handshake ao consumidor de auto-update. Permanece uma corrida estática distinta em testes do flag de incompatibilidade, registrada na issue #6810; não indica falha de produção. Nenhuma nota muda; matriz N/D e Gate A00 PENDENTE. Arquitetura, ADRs e snapshots do Ideal Mesh inalterados.
