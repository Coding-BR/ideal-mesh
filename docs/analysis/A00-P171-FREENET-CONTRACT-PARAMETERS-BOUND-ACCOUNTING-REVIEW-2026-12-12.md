# A00 P171 — limite e contabilização de parâmetros de contrato no Freenet

Data: 12/12/2026.

## Objetivo, escopo e aceite

Revisar o limite por contrato e a cobrança de parâmetros no orçamento de disco, introduzidos no [PR #6816](https://github.com/freenet/freenet-core/pull/6816) e incluídos na release [Freenet v0.2.177](https://github.com/freenet/freenet-core/releases/tag/v0.2.177). O escopo cobre limite por instância, exceção para conteúdo já armazenado, entradas client/peer, persistência, admissão agregada, cache de hospedagem e restauração.

A fonte foi lida em checkout somente leitura, fixado no commit 725d894a545d5c80abed12f53253413d800f336f. A tag não tem assinatura verificável. Nenhum código, script, build ou teste upstream foi executado. O aceite é identificar os caminhos cobertos e os efeitos de compatibilidade e contabilização.

## Evidências estáticas

| Fronteira | Implementação observada | Conclusão limitada |
|---|---|---|
| Limite | MAX_PARAMETERS_SIZE é 256 KiB (262.144 bytes), inclusivo; só valores maiores são rejeitados. | Cada contrato novo pode acrescentar até esse volume de parâmetros, além de estado e código. O teto por contrato não substitui o orçamento agregado. |
| Contrato novo ou já armazenado | A rejeição vale para contratos novos neste nó. Um contrato já hospedado ou com parâmetros ainda registrados no tracker pode ser isento somente se a chave de instância derivar dos parâmetros e do código/hash em mãos. StateStore também preserva uma linha de parâmetros já existente. | O campo key recebido na rede não é prova de posse: o caminho de container deriva a chave do próprio código/parâmetros e a validação confere a associação. Conteúdo legado acima do limite segue servível, atualizável e re-PUT no fluxo normal reconhecido como armazenado. |
| Ingressos | A checagem cobre Client API, PUT de peer completo, variante code-hash, put_contract, relay streaming depois de montar o container, upsert do executor, verify-and-store e o chokepoint StateStore::store; executor também bloqueia replies de GET/auto-fetch de contratos novos. | O limite não depende apenas do cliente. Client API recusa antes de obter o permit de streaming PUT e antes de registrar inscrição; ingressos de peer não armazenam/encaminham o PUT completo recusado. |
| Relay streaming | O body pode já ter sido montado e encaminhado ao próximo hop quando este nó valida os parâmetros; a recusa interrompe o armazenamento local e não retira cópias já encaminhadas. | A verificação protege disco neste hop, mas não é um filtro de memória/banda antes da montagem do stream. Hops posteriores aplicam sua própria política. |
| Erro | A recusa é um erro de request com o tamanho e o limite; client recebe resultado de operação e relay pode reportar erro ao peer. | O código não transforma oversized params em ausência de contrato ou êxito silencioso no ingresso revisado. |
| Orçamento agregado | DiskUsageTracker totaliza state + parameters + WASM + compile cache. A admissão projeta total − state anterior − parâmetros anteriores + novo state + novos parâmetros; só confirma os bytes após persistência. A remoção do contrato libera parâmetros junto com o estado. | Parâmetros entram no teto agregado DiskBytes e na admissão do novo contrato. A métrica é tamanho lógico dos payloads, não o espaço físico total alocado pelo banco; db_file_bytes é reportado separadamente e não entra em total_bytes. |
| Cache e trânsito | O custo da entrada de hosting cache passa a ser state + params. Ofertas de trânsito são precificadas com state + params. Metadados persistidos de hosting e marcador de compactação continuam representando apenas state. | A dimensão DiskBytes da decisão unificada passa a incluir parâmetros; os campos persistidos que alimentam a seed de state não misturam os dois totais. |
| Persistência/restauração | Escritas ensure_params e armazenamento comum registram tamanho depois do sucesso. Restore lê tamanhos de parâmetros tanto em ReDb como SQLite e soma-os à entrada/cache e ao tracker; remoção os elimina junto do contrato. | Re-PUT de contrato conhecido que repõe linha de parâmetros e restauração são incluídos no accounting. O PR declara que o build SQLite-only não é compilado por nenhum gate. |
| Falha de leitura no restore | Se load_all_params_sizes falha durante a restauração do hosting, o erro é logado e o código continua com mapa vazio; nesse ciclo, o tracker/cache contam state sem parâmetros até uma escrita subsequente atualizar a entrada. | É um fallback operacional que pode subcontar o total e enfraquecer a admissão DiskBytes durante a janela de erro. Para um contrato legado não hospedado, a falta do registro no tracker também pode impedir a exceção de contrato já armazenado no ingresso. |
| Startup | O gate agregado retorna admitido enquanto o tracker está ausente ou ainda não semeado. A seed e os walks ocorrem pela rotina de atualização de disco. | O teto individual de 256 KiB continua ativo, mas o orçamento agregado não bloqueia writes antes da seed; é o comportamento de inicialização documentado pelo tracker, não uma proteção criada pelo limite de parâmetros. |
| Replies GET recusados | Um reply grande demais para ser cacheado não é lembrado; subscribe/renewal pode buscar novamente. | Há tráfego repetido possível, que o PR descreve como limitado e sem loop; não foi medido aqui. |
| Mistura de versões | Peers antigos não aplicam o limite. Um relay novo pode recusar o armazenamento de parâmetros legados oversized; em streaming, a cópia pode ter seguido a um downstream antigo. | A restrição é por nó durante rolling upgrade, não uma regra já aplicada por toda a rede. Resposta PUT de erro pode não significar que nenhum peer tenha armazenado uma cópia. |

A cobrança de parâmetros usa bytes do parâmetro no mapa lógico, não o tamanho de páginas/arquivo do banco. O limite de entrada protege a persistência por instância; não limita, por si só, número de contratos pequenos nem o custo de reassemblar mensagem antes da verificação de streaming. O orçamento agregado depende de sua seed e de a restauração das linhas de parâmetros ter êxito.

## Testes-fonte e declaração upstream

Foram lidos seletivamente testes-fonte de 256 KiB exatos e um byte acima, parâmetros vazios, legado acima do limite, recusa antes de persistir código/estado, cobrança e liberação no tracker, cobrança no gate de disco, restauração e ensure_params. Nenhum teste foi executado aqui. O PR declara 11.539 testes de cargo test -p freenet --lib, cargo fmt --check e cargo clippy -p freenet --all-targets -- -D warnings aprovados no head do PR; são resultados upstream, não reproduzidos neste trabalho.

O PR registra gaps: a seleção de preço da oferta de PUT não tem teste direto (o preço no ponto de armazenamento é testado), e o build SQLite-only (--no-default-features --features sqlite) não é compilado por nenhum gate. Também não fiz compilação, benchmark de disco/rede, teste misto de versões ou experimento de falha ao carregar parâmetros.

## Resultado e limites

O limite de 256 KiB evita que um único contrato novo acrescente parâmetros arbitrariamente grandes. As principais rotas de ingresso verificadas usam o mesmo limite; a exceção para conteúdo existente é condicionada à identidade derivada, para permitir rolling upgrade sem confiar apenas na key declarada pelo peer. Os parâmetros agora contam para a projeção de disco, tracker agregado e custo da entrada de hosting.

A proteção agregada tem duas fronteiras observadas: writes enquanto o tracker não está semeado são aceitos, e falha ao enumerar tamanhos na restauração reduz temporariamente o total contabilizado a state. A entrada streaming checa depois que o body pode ter sido encaminhado; compatibilidade com peer antigo também não é uniforme. O accounting mede payload lógico e o PR declara lacuna de compilação no perfil SQLite-only.

Para o Ideal Mesh, isto é evidência para tratar limites por objeto, limites globais, estado de tracker na inicialização, resposta em rolling upgrade e accounting lógico versus físico como critérios distintos. Não é recomendação de dependência nem autorização para adotar código. Nenhuma nota ou decisão muda; matriz N/D e Gate A00 PENDENTE.

- Revisão estática do commit fixado e leitura seletiva de testes-fonte; nenhum teste executado.
- Sem build, teste de carga, benchmark, tráfego entre versões ou falha induzida no restore.
- A tag v0.2.177 não tem assinatura verificável no checkout usado.
- Sem mudança arquitetural no Ideal Mesh; ADRs e snapshots permanecem inalterados.

## Fontes fixadas

- [PR #6816, testes declarados e gaps](https://github.com/freenet/freenet-core/pull/6816) · [Release v0.2.177](https://github.com/freenet/freenet-core/releases/tag/v0.2.177)
- [Constante, checagem inclusiva e StateStore](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/wasm_runtime/state_store.rs#L45-L80) · [exceção de conteúdo armazenado e validação da chave](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/operations/put.rs#L73-L130)
- [Client API antes do permit](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/client_events.rs#L1000-L1120) · [relay PUT e variante code-hash](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/operations/put/op_ctx_task.rs#L2358-L2560) · [relay streaming após pipe](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/operations/put/op_ctx_task.rs#L7018-L7038)
- [Chokepoints de upsert e verify-and-store](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/contract/executor/runtime/executor_impl.rs#L487-L540) · [total e gate agregado](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/ring/hosting/disk_usage.rs#L380-L430) · [deltas e admissão por contrato](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/ring/hosting/disk_usage.rs#L585-L760)
- [Seed de params e fallback ReDb](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/ring/hosting.rs#L5018-L5180) · [fallback SQLite](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/ring/hosting.rs#L5228-L5382) · [tamanho cobrado na hosting cache](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/ring/hosting.rs#L1920-L1960)
