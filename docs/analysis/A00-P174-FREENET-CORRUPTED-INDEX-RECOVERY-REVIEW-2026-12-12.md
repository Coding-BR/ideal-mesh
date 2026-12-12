# A00 P174 — recuperação de índices locais corrompidos no Freenet

Data: 12/12/2026.

## Objetivo e escopo

Revisar o PR [#6812](https://github.com/freenet/freenet-core/pull/6812), incluído na release v0.2.177, quanto à leitura dos índices de contratos e delegates após linhas com tamanho de chave ou valor inesperado, ao reclaim de blobs WASM em remove_contract e à atribuição de delegates registrados durante o sweep dos snapshots de segredo.

A fonte foi lida estaticamente no commit 725d894a545d5c80abed12f53253413d800f336f. O PR atribui as linhas de formato incorreto a corrupção do armazenamento local: os writers normais dos índices recebem IDs, hashes e chaves tipados. Esta revisão não valida a causa da corrupção nem cobre corrupção física arbitrária do arquivo redb. A tag v0.2.177 segue sem assinatura verificável nesta auditoria. Nenhum script, build ou teste foi executado.

## Mudança observada

load_all_contract_index e load_all_delegate_index agora retornam entradas válidas e uma lista separada de CorruptedIndexRow. Para as linhas com comprimento inesperado, o loader continua a iteração, copia a chave bruta e o tamanho do valor para o diagnóstico e deixa a linha no banco. A inicialização carrega as linhas válidas e emite warning com a contagem; a descrição lista no máximo 16 chaves em hexadecimal e informa quantas sobraram. Uma escrita válida para a mesma chave pode substituir a linha ruim.

Isso recupera do caso estreito em que a iteração do redb entrega uma linha cujo key/value não satisfaz o formato esperado. Erro de abertura, leitura, iteração ou outra falha redb continua retornando Err: o loader não devolve as linhas acumuladas parcialmente. No ContractStore, a construção registra warning e segue sem preencher a shared index. No DelegateStore, a fase seguinte ainda tenta restaurar entradas a partir de arquivos .reg legíveis. O PR não demonstra recuperação de corrupção estrutural ou erro de I/O do banco.

## Efeitos por caminho

### Índice de contratos e remoção de WASM

O ContractStore deixa de tratar uma linha malformada como motivo para falhar o carregamento inteiro, mas não serve a instância cuja linha foi ignorada. A linha permanece no ReDb para inspeção ou reparo.

remove_contract serializa store/remove pelo lock compartilhado e consulta o índice persistente, não apenas o mapa do executor. O comentário da fonte registra que ContractKey equality ignora code_hash e que uma chave vinda do hosting cache pode carregar hash diferente do persistido. Se a linha da própria instância estiver malformada, ela é removida antes do scan; o hash vem do mapa em memória, se a instância estava indexada antes da corrupção, e só então do hash fornecido pelo chamador. Se o scan inteiro falha por erro redb, a função conserva o blob e retorna erro. Para uma linha própria válida, a linha e o hash em memória também permanecem para retry. Há uma exceção no branch de linha própria Malformed: essa linha e o hash em memória já foram removidos antes do scan completo; se o scan então retornar erro, o chamador pode requeuear somente o ContractKey que recebeu. O retry não tem mais o hash previamente indexado e passa a depender do hash da chave do chamador.

Ao varrer as demais linhas:

- Uma chave malformada com valor de 32 bytes ainda identifica um CodeHash; o blob é mantido como referenciado. Essa linha não pode ser sobrescrita por um writer tipado com ID de 32 bytes e pode reter o blob indefinidamente até reparo manual.
- Uma linha com valor de tamanho inválido não informa qual hash pode referenciar. Por segurança, a remoção do contrato-alvo conclui e apaga sua própria linha, mas mantém o blob WASM candidato. O código documenta que nenhum sweep posterior revisita esse blob por si só. Se a linha desconhecida for reparada ou removida mais tarde, o blob já retido pode ficar órfão até uma remoção futura alcançar novamente aquele hash.

O comportamento evita apagar código que outra instância ainda possa usar. O custo de integridade é espaço em disco que pode permanecer retido; o caminho de corrupção desconhecida retorna sucesso da remoção, então não há retry automático provocado por erro.

### Índice de delegates e subscriptions persistidas

O loader de delegate também mantém as linhas ruins. Uma linha com chave de 64 bytes e valor inválido ainda permite extrair a identidade do delegate da chave, mas a consulta do valor continua desconhecida/erro. Se há arquivo .reg legível para esse delegate, a fase de restauração pode reescrever a linha. Sem .reg, a linha ruim fica e o boot restore conserva as subscriptions persistidas em vez de interpretar o erro como unregister. A entrada não passa a carregar código no índice em memória enquanto continuar inválida.

A consulta do conjunto registrado no sweep de snapshots usa os 32 primeiros bytes de uma chave corrompida de 64 bytes para manter aquele delegate na classe “registrado”. Uma chave de outro tamanho não identifica um delegate e é ignorada. Se a tabela inteira não puder ser lida, o sweep trata todos igualmente naquele passe. Isso limita o efeito de uma linha perdida sobre a política registered-first, sem declarar que os snapshots sejam recuperáveis ou que o sweep não remova dados por suas outras regras.

## Limites e riscos residuais

1. **Escopo de recuperação:** comprimentos inválidos são tratados por linha; erros de storage/iteração continuam falhando o scan. Para o índice de contrato, uma falha de scan no startup pode deixar a shared index vazia e contratos indisponíveis enquanto a shared index continuar vazia; restart sem reparo do banco pode repetir o problema. Não houve simulação desse caso nesta revisão.
2. **Retenção de blobs:** qualquer linha de valor ilegível faz remoções manterem conservadoramente o WASM candidato. Como o call retorna sucesso e o código não cria um sweep global de órfãos, uma linha posteriormente reparada/removida não dispara reclaim automático do blob que já ficou órfão. O custo é disco e não corrupção de outro contrato; o PR tem teste-fonte que chama remove_contract novamente depois de remover a linha ruim.
3. **Reparo de chave ruim:** quando a chave tem tamanho errado mas o valor ainda contém um hash válido, a linha segue sendo uma referência permanente para aquele blob e writers tipados não conseguem substituí-la. O reclaim precisa de reparo local da tabela para recuperar esse espaço.
4. **Diagnóstico de tamanho não limitado em bytes:** a lista de warning é limitada a 16 linhas, mas não limita bytes por chave. Os loaders copiam cada chave corrompida inteira para Vec; describe_corrupted codifica em hexadecimal as chaves completas das primeiras 16. Um banco local patologicamente grande/corrompido pode, portanto, consumir memória e produzir uma descrição de log grande. Isso é uma consequência estática do tratamento de dados locais; não foi medida e não foi ligada a uma entrada remota.
5. **Dado durável do delegate:** manter .reg e subscriptions em situações desconhecidas preserva estado pedido pelo delegate, mas pode manter assinatura inativa até correção do índice. A semântica é deliberadamente “unknown”, não prova que o delegate executável continua disponível.
6. **Falha de scan depois da remoção da linha própria:** a combinação Malformed + erro na varredura completa não é coberta pelos testes-fonte lidos. O RuntimePool requeuea reclaim que falha; se o ContractKey requeueado tiver code hash diferente do valor antes preservado em memória, o retry pode deixar o blob real órfão ou operar sobre outro blob sem referências. A primeira chamada não apaga o WASM porque o scan falhou. É uma condição estática e estreita, não reproduzida; a evidência não sustenta corrupção de contrato ainda indexado.

## Testes-fonte e declarações upstream

Foram lidos seletivamente os loaders ReDb, os caminhos de inicialização de ContractStore/DelegateStore, o scan de referência do WASM e o cálculo do conjunto de delegates registrados. Também foram lidos testes-fonte de carga parcial com linhas boas e ruins, remoção com linha própria/de outra instância corrompida, subscriptions persistidas, contagem de delegate registrado na sweep e descrição de no máximo 16 linhas. Os testes não foram executados.

O PR #6812 declara cargo fmt --check e clippy limpos, 2.960 testes de biblioteca nos filtros indicados aprovados e 18 testes de simulação de GET numa revisão anterior; o PR diz que a diferença posterior ficou restrita ao contract store. São resultados reportados pelo PR, não reproduzidos aqui. Não houve build, teste, benchmark, inspeção de banco real nem confirmação de corrupção em produção.

Fontes fixadas:

- [ReDb e loaders](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/contract/storages/redb.rs)
- [ContractStore e reclaim](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/wasm_runtime/contract_store.rs)
- [DelegateStore e restore](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/wasm_runtime/delegate_store.rs)
- [Sweep de snapshots](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/wasm_runtime/secret_snapshots.rs)
- [PR #6812](https://github.com/freenet/freenet-core/pull/6812)

## Resultado para o Gate A00

A revisão não seleciona dependência nem autoriza importar código. Nenhuma nota muda; matriz N/D e Gate A00 PENDENTE. Não há mudança de arquitetura no Ideal Mesh; ADRs e snapshots permanecem inalterados.
