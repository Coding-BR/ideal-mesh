# A00 P185 — logger global em teste de biblioteca no Freenet

Data: 12/12/2026.

## Objetivo, escopo e aceite

**Objetivo:** revisar o PR [#6828](https://github.com/freenet/freenet-core/pull/6828), que remove a instalação de um logger global por um teste de biblioteca, e avaliar a cobertura do guard novo.

**Pins e estado consultados:** main `c5f6a27ac3edb3d37284f4fe73795a2d46043dfc`; head do PR `c1418898281d59db8b69fbed9b50827a8c63757a`. PR #6828 aberto; issue #6823 em revisão. Leitura estática da descrição, diff, arquivos no main e head. Nenhum comando/teste do Freenet foi executado.

**Aceite:** confirmar a origem do volume de saída, conferir se a remoção altera as asserções da simulação e delimitar o que a verificação por varredura cobre. Não avaliar código de runtime ou segurança de rede.

## Problema e alcance

O teste `large_get_body_outlasting_relay_deadline_succeeds_through_relays_6606` chama `config::set_logger(None, None, None)` antes da simulação. No main consultado, a chamada ainda existe; no head do PR, ela foi removida. A issue #6823 relata que essa função instala um subscriber de tracing global com nível DEBUG que escreve diretamente no terminal. A captura de saída do libtest não intercepta esse writer, e a instalação persiste para os demais testes executados no mesmo processo.

A issue relata cerca de 12 GB e 101 milhões de linhas durante `cargo test -p freenet --lib` em `nova`; a saída de vários testes seguintes encobria falhas reais e podia consumir o disco. A página diz que CI usa `cargo nextest`, que isola cada teste em um processo e por isso não detectou a interação. O relato é evidência publicada pelo upstream, não reprodução independente nesta revisão.

O diff remove somente a chamada ao logger nesse teste. A simulação continua construindo sua rede e verificando o caminho GET/relay; a descrição informa que o teste não tinha asserções sobre logs. Assim, a mudança corrige interferência entre testes sem retirar uma verificação funcional descrita no PR.

## Guard de regressão

O PR acrescenta `global_logger_is_installed_only_by_binary_entry_points` em `config.rs`. O teste percorre recursivamente os arquivos `.rs` sob `crates/core/src`, falha se a varredura encontrar menos de 100 arquivos e procura cinco famílias de chamadas globais. `set_logger` e `set_cli_logger` só podem aparecer em `src/bin/`; `init_tracer` e `init_cli_stderr_tracer`, em `config.rs`; `set_global_default`, em `tracing/tracer.rs`.

Antes da busca, `code_only` remove comentários de linha, comentários de bloco aninhados e conteúdo de strings/char literals, preservando quebras de linha. O diff inclui controles negativos para chamadas reais após `http://`, comentários, strings, raw strings, chars e numeração de linhas. A PR relata mutation checks que reintroduzem a chamada original e inserem chamadas de `set_global_default` e `init_tracer`, além de `cargo test -p freenet --lib` com 11.688 testes passando e saída reduzida a 1,2 MB. Esses resultados são declarações do PR; não os executei.

O guard é uma varredura textual por linha (`line.find`), não análise sintática. Uma chamada direta com o nome e `(` separados por uma quebra de linha, ou uma chamada indireta por alias de função, pode não corresponder aos padrões. O teste também se limita a `crates/core/src` e ignora por completo `src/bin/`, conforme a allowlist. Isso restringe a garantia a padrões diretos no código percorrido; não invalida a correção da chamada observada, mas o teste não prova a ausência de toda forma possível de instalar estado global.

## Triagem de PR vizinha

Na lista atual, a PR draft #6140 ainda descreve `transport_snapshot_interval_secs = 0` e overflow do timer. Não a tratei como defeito atual: o main `c5f6a27` já implementa `transport_snapshot_period(0) -> None` e mantém a branch desativada em `pending()`, mudança incluída no PR #6805, que consta como merged. A issue #6005 pode continuar aberta enquanto a correção já está no código principal; não foi feita uma verificação de encerramento da issue.

## Rechecagem de P183

A atualização do main também corrige o estado de código descrito em P183. O commit `c5f6a27` já contém o primeiro conjunto de mudanças da #6826: `install.sh` verifica SSHSIG quando OpenSSL 3 falta e o workflow tem suporte de assinatura. A PR #6826 continua aberta com head `fd2eeca`; seu segundo commit acrescenta verificação do asset servido e o gate correspondente. A release mais recente ainda é `v0.2.177`, anterior ao commit de main e sem `SHA256SUMS.txt.sshsig`. No main atual, se não houver verificador ou se a release não trouxer `.sshsig`, o instalador avisa e continua usando somente checksum. Portanto, o código foi parcialmente integrado, mas P149 permanece aberto para a release publicada e para o comportamento fail-open.

## Resultado para o Gate A00

**Correção pertinente ao fluxo de desenvolvimento, sem efeito no runtime do nó.** A causa observada é uma instalação global de logger dentro de teste, incompatível com execução de vários testes no mesmo processo. O patch remove essa instalação e adiciona uma proteção de manutenção que cobre os call sites diretos listados. A evidência de 12 GB vem de um relato do upstream e a suíte após a correção não foi reproduzida aqui.

Registrar como falha operacional de teste/disco, não como vulnerabilidade de rede ou prova contra a arquitetura Freenet. A limitação textual do guard deve permanecer explícita. Sem pontuação, adoção ou decisão de dependência; matriz N/D e Gate A00 PENDENTE. Sem mudança arquitetural no Ideal Mesh; ADRs e snapshots ficam inalterados.

## Fontes fixadas

- [Issue #6823 — relato do volume e causa](https://github.com/freenet/freenet-core/issues/6823)
- [PR #6828 — descrição, diff e resultados declarados](https://github.com/freenet/freenet-core/pull/6828) · [diff dos dois arquivos](https://github.com/freenet/freenet-core/pull/6828/files)
- [Teste no main `c5f6a27`](https://github.com/freenet/freenet-core/blob/c5f6a27ac3edb3d37284f4fe73795a2d46043dfc/crates/core/src/node/testing_impl.rs) · [teste após a remoção, head `c141889`](https://github.com/freenet/freenet-core/blob/c1418898281d59db8b69fbed9b50827a8c63757a/crates/core/src/node/testing_impl.rs)
- [Guard de logger global no head `c141889`](https://github.com/freenet/freenet-core/blob/c1418898281d59db8b69fbed9b50827a8c63757a/crates/core/src/config.rs)
- [PR #6140 ainda draft](https://github.com/freenet/freenet-core/pull/6140) · [PR #6805 merged](https://github.com/freenet/freenet-core/pull/6805) · [helper do timer no main `c5f6a27`](https://github.com/freenet/freenet-core/blob/c5f6a27ac3edb3d37284f4fe73795a2d46043dfc/crates/core/src/tracing/telemetry.rs)
- [Commit atual do main, primeiro conjunto da #6826](https://github.com/freenet/freenet-core/commit/c5f6a27ac3edb3d37284f4fe73795a2d46043dfc) · [PR #6826 ainda aberta](https://github.com/freenet/freenet-core/pull/6826) · [release mais recente `v0.2.177`](https://github.com/freenet/freenet-core/releases/tag/v0.2.177)
