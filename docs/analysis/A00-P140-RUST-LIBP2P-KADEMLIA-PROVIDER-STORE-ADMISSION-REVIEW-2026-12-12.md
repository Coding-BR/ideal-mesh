# A00 P140 — admissão de registros de provedor no Kademlia

Data: 12/12/2026.

## Objetivo e escopo

Revisar estaticamente os limites de entrada e o ciclo de vida de `ProviderRecord` no `MemoryStore` de Kademlia do rust-libp2p `v0.57.1`, commit `2fed78f074af91e0c7440eedd08b8f898ad4a3fe`. O recorte cobre cotas padrão, registros remotos e locais, filtragem, expiração e retorno de `start_providing`. Aplica-se quando a aplicação compõe Kademlia com o `MemoryStore`; stores próprios podem ter semântica diferente. Não houve build, teste, tráfego ou alteração do upstream.

## Evidências

### Cotas padrão e filtragem

`MemoryStoreConfig::default()` define 1.024 registros de valor, valor máximo nominal de 65 KiB, 1.024 `max_provided_keys` e até `K_VALUE` provedores por chave (20 no commit). O comportamento Kademlia define `StoreInserts::Unfiltered` por padrão; `provider_received` entrega registros recebidos diretamente a `store.add_provider`. A configuração também permite `FilterBoth`, que entrega o registro à aplicação para validação antes da inserção. [Configuração do store](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/protocols/kad/src/record/store/memory.rs#L49-L70) · [Padrão de filtragem](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/protocols/kad/src/behaviour.rs#L222-L233) · [Entrada de provider](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/protocols/kad/src/behaviour.rs#L1954-L1976)

### O limite de chaves locais também conta provedores remotos

O campo `max_provided_keys` é descrito como limite dos registros em que o nó local é o provedor. Porém, `add_provider` calcula `num_keys` com `self.providers.len()`, que conta todas as chaves do mapa, e aplica esse teto ao inserir qualquer chave ainda ausente. O mapa também contém os registros recebidos de outros peers. Com o padrão, 1.024 chaves remotas distintas podem, portanto, consumir o mesmo teto usado por anúncios locais; uma chamada subsequente de `start_providing` para uma chave nova pode retornar `MaxProvidedKeys` antes de iniciar a publicação. A fonte de `provider_received` insere os registros remotos nesse store no modo padrão. [Contador e inserção](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/protocols/kad/src/record/store/memory.rs#L143-L181) · [Início da publicação local](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/protocols/kad/src/behaviour.rs#L1024-L1041)

O teste-fonte `max_provided_keys` preenche esse limite com `PeerId`s aleatórios, distintos do identificador local, e espera `MaxProvidedKeys`. Isso confirma o comportamento atual para registros remotos; não foi executado. [Teste existente](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/protocols/kad/src/record/store/memory.rs#L315-L329)

### Expiração não libera a cota global de forma periódica

Registros de provedor recebidos ganham TTL padrão de 48 horas. Na implementação examinada, `get_providers` e a coleta de peers para uma chave removem registros expirados daquela chave. O job periódico percorre `store.provided()`, conjunto separado de registros em que o próprio nó é provedor; não percorre o mapa completo de registros remotos. Assim, um registro remoto expirado pode continuar ocupando a entrada da chave até que essa mesma chave seja consultada e limpa. Não foi localizado um sweep periódico do mapa de providers remotos. Isso pode prolongar a pressão sobre `max_provided_keys` além do TTL nominal. [TTL e recebimento](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/protocols/kad/src/behaviour.rs#L227-L233) · [Limpeza durante consulta](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/protocols/kad/src/behaviour.rs#L1060-L1071) · [Job sobre registros locais](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/protocols/kad/src/jobs.rs#L306-L323)
 A rotina que agrega providers encontrados também remove expirados por chave: [fonte no commit fixado](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/protocols/kad/src/behaviour.rs#L1243-L1250).

### Lista saturada pode ocultar falha de anúncio local

Quando a lista de uma chave já atingiu `max_providers_per_key`, `add_provider` descarta um novo provedor e retorna `Ok(())`. Se o novo registro for o do próprio nó, `start_providing` continua e inicia a consulta de publicação, embora o registro local não tenha entrado no store. Como o job de republicação usa `store.provided()`, esse anúncio local não fica registrado para republicações periódicas. A condição exige uma lista já cheia de outros providers para a chave; o efeito não foi reproduzido. O teste-fonte confirma que um provider adicional é descartado mesmo com resultado `Ok`. [Saturação](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/protocols/kad/src/record/store/memory.rs#L158-L181) · [Contrato de `start_providing`](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/protocols/kad/src/behaviour.rs#L1001-L1041) · [Republicação local](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/protocols/kad/src/jobs.rs#L306-L323)

### Fronteira do tamanho de valores

Embora a configuração descreva `max_value_bytes` como tamanho máximo, `put` rejeita quando `value.len() >= max_value_bytes`. Portanto, com o default de 65.536 bytes, um valor exatamente desse tamanho é rejeitado; o maior aceito é 65.535 bytes. O teto de quantidade de registros usa `>=` antes de inserir uma chave nova. [Inserção de registros](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/protocols/kad/src/record/store/memory.rs#L110-L130)

## Resultado e aplicação ao Ideal Mesh

O store tem cotas úteis por quantidade, inclusive um limite de 20 provedores por chave e um teto de chaves no mapa. Porém, no commit revisado, o teto descrito como capacidade de anúncios locais é compartilhado com o cache de registros remotos; a expiração remota não limpa esse contador global por varredura; e a saturação por chave pode retornar sucesso sem armazenar o provider local. São riscos estáticos de disponibilidade e consistência da API, condicionados ao uso de Kademlia com esse `MemoryStore` e ao preenchimento das cotas. Não há comprovação de exploração ou falha em execução.

Para qualquer protótipo Ideal Mesh que use Kademlia, tratar registros remotos como entrada não confiável: considerar `FilterBoth`, validar antes de persistir, separar o orçamento de cache remoto das chaves anunciadas localmente e definir remoção periódica de expirados. O contrato do store também precisa distinguir inserção de descarte por saturação, preservando um slot para o provider local quando aplicável. Derivar testes de fronteira para mistura remoto/local, cota cheia, TTL expirado e retorno de publicação antes de adoção.

## Limites

- Revisão estática restrita ao `MemoryStore`, à admissão e ao lifecycle de providers na versão e SHA declarados; não cobre todos os caminhos de Kademlia, stores persistentes nem operação da rede.
- Código e testes existentes foram lidos, mas não executados. Sem build, fuzzing, benchmark, tráfego ou reprodução.
- O recorte não estima o heap agregado consumido pelos vetores de endereços dos providers; limites por contagem não são um orçamento agregado em bytes.
- Nenhuma dependência foi adicionada ao Ideal Mesh; sem nota, aprovação ou mudança de arquitetura. Matriz permanece N/D e o gate A00 PENDENTE.
