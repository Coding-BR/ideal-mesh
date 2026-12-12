# A00 P147 — ACL de gestão remota e autoridade do runtime config no rns-rs

Data: 12/12/2026.

## Objetivo, escopo e aceite

Fechar a lacuna de autorização indicada em P146. Revisão estática do `rns-rs` fixado no commit abaixo, comparando a ACL dos endpoints de gestão remota com Reticulum Python 1.6.2. O recorte rastreia `/status`, `/path`, o caminho distinto `/list` e as operações locais de runtime config para concluir se um peer de rede consegue alterar `global.stamps_enforced` ou `global.lr_stamps_enforced`.

**Critérios de aceite:** localizar as checagens efetivas de identidade em ambos os projetos; determinar o caso de lista vazia e lista inválida; mapear a superfície que altera os runtime keys e o bind/autenticação do RPC; registrar impacto e limites sem alterar candidato, pontuação ou decisão A00.

## Pins e integridade da referência

| Fonte | Revisão | Evidência |
|---|---|---|
| [`rns-rs`](https://github.com/lelloman/rns-rs/tree/61d35c4da50a95753eef6a5a1cfb9cb51bd42813) | `61d35c4da50a95753eef6a5a1cfb9cb51bd42813` | checkout local limpo, mesmo pin de P146 |
| [Reticulum Python 1.6.2](https://github.com/markqvist/Reticulum/tree/88bbf939a8e2a3b61f2504d011cfd685c9de290c) | commit `88bbf939a8e2a3b61f2504d011cfd685c9de290c`; tag object `68605d43dcab8fabec3ef3f59a3723beba520a09` | tag e checkout local resolvem ao mesmo commit, conforme P146 |

A assinatura SSH do tag upstream continua sem verificação: `git verify-tag` não pôde prosseguir sem `gpg.ssh.allowedSignersFile`. A comparação confirma os refs e os conteúdos consultados, não a identidade criptográfica do signatário.

## Evidência no rns-rs

### Gestão remota permite `/status` e `/path` com allowlist vazia

- `enable_remote_management` é `false` por padrão. Quando habilitado, o startup registra a destination de gestão e os caminhos `/status` e `/path` ([`config.rs`](https://github.com/lelloman/rns-rs/blob/61d35c4da50a95753eef6a5a1cfb9cb51bd42813/rns-net/src/common/config.rs#L124-L129), [`builtin_destinations.rs`](https://github.com/lelloman/rns-rs/blob/61d35c4da50a95753eef6a5a1cfb9cb51bd42813/rns-net/src/node/startup/builtin_destinations.rs#L72-L90)).
- O `LinkManager` despacha esses caminhos diretamente para o driver, sem passar pela ACL comum dos request handlers ([`request_handling.rs`](https://github.com/lelloman/rns-rs/blob/61d35c4da50a95753eef6a5a1cfb9cb51bd42813/rns-net/src/common/link_manager/request_handling.rs#L34-L46)). A checagem específica do driver só consulta a identidade se `remote_management_allowed` **não** estiver vazia. Com lista vazia, `/status` e `/path` seguem para os handlers sem exigir identidade identificada ([`management.rs`](https://github.com/lelloman/rns-rs/blob/61d35c4da50a95753eef6a5a1cfb9cb51bd42813/rns-net/src/driver/events/management.rs#L543-L588)).
- A resposta de `/status` inclui estatísticas de interfaces e quantidade de links; `/path` pode retornar tabela de caminhos ou de taxas ([`common/management.rs` — status](https://github.com/lelloman/rns-rs/blob/61d35c4da50a95753eef6a5a1cfb9cb51bd42813/rns-net/src/common/management.rs#L280-L303), [path](https://github.com/lelloman/rns-rs/blob/61d35c4da50a95753eef6a5a1cfb9cb51bd42813/rns-net/src/common/management.rs#L314-L369)). Isso pode expor metadados operacionais/topológicos a qualquer peer que consiga estabelecer link com o serviço anunciado quando a gestão remota está habilitada e a lista efetiva está vazia.
- A configuração separa `enable_remote_management` da lista permitida. Entradas inválidas são apenas avisadas e ignoradas; se todas forem inválidas, a lista efetiva fica vazia e ocorre o mesmo comportamento permissivo ([`config_steps.rs`](https://github.com/lelloman/rns-rs/blob/61d35c4da50a95753eef6a5a1cfb9cb51bd42813/rns-net/src/node/startup/config_steps.rs#L325-L342)).
- `/list` pertence à destination de lista blackhole e usa política aberta de propósito no upstream; não é um terceiro endpoint protegido por essa configuração. Esta revisão não trata a política de publicação dessa lista como o achado.

### Divergência do Reticulum Python

- O upstream registra `/status` e `/path` explicitamente com `ALLOW_LIST` e `remote_management_allowed` ([`Transport.py`](https://github.com/markqvist/Reticulum/blob/88bbf939a8e2a3b61f2504d011cfd685c9de290c/RNS/Transport.py#L509-L510)). Na implementação do link, `ALLOW_LIST` autoriza somente se a identidade remota estiver identificada **e** seu hash estiver na lista; lista vazia não autoriza ninguém ([`Link.py`](https://github.com/markqvist/Reticulum/blob/88bbf939a8e2a3b61f2504d011cfd685c9de290c/RNS/Link.py#L917-L950)).
- O parser upstream também rejeita tamanho/hex inválidos com erro, enquanto o port os ignora e pode transformar uma configuração pretendida de restrição em lista vazia ([`Reticulum.py`](https://github.com/markqvist/Reticulum/blob/88bbf939a8e2a3b61f2504d011cfd685c9de290c/RNS/Reticulum.py#L673-L682)).

O resultado é uma divergência fail-open condicional: com `enable_remote_management = yes` e lista vazia ou composta só de entradas ignoradas, o `rns-rs` responde `/status` e `/path` sem autenticar a identidade do peer. O default seguro de feature desligada reduz o alcance: o cenário requer habilitação explícita da gestão remota.

## Autoridade para mudar stamps

- O RPC local aceita `set` e `reset` de `runtime_config` ([`handlers.rs`](https://github.com/lelloman/rns-rs/blob/61d35c4da50a95753eef6a5a1cfb9cb51bd42813/rns-net/src/rpc/handlers.rs#L195-L240)); o catálogo inclui `global.stamps_enforced` e `global.lr_stamps_enforced` ([`keys.rs`](https://github.com/lelloman/rns-rs/blob/61d35c4da50a95753eef6a5a1cfb9cb51bd42813/rns-net/src/driver/runtime_config/keys.rs#L230-L245)) e os setters de runtime aplicam os valores ([`mutate.rs`](https://github.com/lelloman/rns-rs/blob/61d35c4da50a95753eef6a5a1cfb9cb51bd42813/rns-net/src/driver/queries/mutate.rs#L514-L525)). Portanto, clientes RPC autorizados conseguem mudar as duas proteções em runtime.
- Na inicialização revisada, o servidor usa socket Unix abstrato em Linux quando disponível; o fallback e o TCP configurado para o shared instance fazem bind em `127.0.0.1`, não em interface de rede ([`services.rs`](https://github.com/lelloman/rns-rs/blob/61d35c4da50a95753eef6a5a1cfb9cb51bd42813/rns-net/src/node/startup/services.rs#L126-L193)). Cada conexão também passa por challenge-response HMAC; a chave usa `rpc_key` configurado ou é derivada da chave privada de identidade ([`driver_setup.rs`](https://github.com/lelloman/rns-rs/blob/61d35c4da50a95753eef6a5a1cfb9cb51bd42813/rns-net/src/node/startup/driver_setup.rs#L87-L99), [`wire.rs`](https://github.com/lelloman/rns-rs/blob/61d35c4da50a95753eef6a5a1cfb9cb51bd42813/rns-net/src/rpc/wire.rs#L275-L307), [função de derivação](https://github.com/lelloman/rns-rs/blob/61d35c4da50a95753eef6a5a1cfb9cb51bd42813/rns-net/src/rpc/wire.rs#L452-L454)).
- Os caminhos de gestão remota registrados no candidato são `/status` e `/path`; `/list` é separado. Não encontrei operação remota de gestão que encaminhe `SetRuntimeConfig`/`ResetRuntimeConfig`. Assim, o desvio de ACL pode revelar estado remoto, mas não concede por essa API a capacidade de ligar/desligar enforcement de stamps. A alteração de stamps fica na superfície RPC local autenticada e em APIs locais do processo, não no endpoint Reticulum remoto.

## Avaliação, recomendação e decisão

O P146 fica fechado quanto à fronteira de controle: o candidato permite mudar enforcement via runtime config, mas não pela gestão remota do Reticulum rastreada. Permanece um achado separado de autorização: a semântica de allowlist vazia diverge do upstream e expõe estatísticas/tabelas quando gestão remota está habilitada. Isso não demonstra execução remota de comandos, bypass de criptografia do link ou mudança remota de política; é divulgação condicional de metadados de rede.

Recomendação para revisão futura do candidato: preservar `ALLOW_LIST` como deny-by-default quando a lista estiver vazia; rejeitar configuração de identidade inválida em vez de descartá-la silenciosamente; cobrir por testes lista vazia, entradas inválidas, identidade permitida/negada e peer não identificado. Nenhuma alteração foi feita no candidato neste trabalho.

## Verificação e limites

- Revisão somente de fonte nos dois pins; leitura também das rotas de RPC, do catálogo de runtime config e das respostas de status/path. Nenhum candidato ou script foi executado; sem build, testes, fuzzing, interop, tráfego ou reprodução.
- A busca dos módulos de teste relevantes não encontrou teste que fixe a regra de lista vazia para estes endpoints; os testes-fonte não foram executados. A reprodução em laboratório fica pendente.
- Não houve mudança de arquitetura, dependências, ADR ou snapshots. Pontuação permanece N/D; sem seleção ou veto; gate A00 continua PENDENTE e FIPS/Freenet continuam prioridade normativa.
- O risco reportado é condicional à gestão remota habilitada e à lista efetiva vazia. Permissões do sistema operacional sobre os artefatos/chaves RPC e exposição real de rede não foram avaliadas neste recorte.
