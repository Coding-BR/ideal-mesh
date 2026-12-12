# A00 P146 — divergência de enforcement de stamps no rns-rs

Data: 12/12/2026.

## Escopo

Comparar estaticamente a configuração `[stamps] enforce_stamps` em `rns-rs` com a referência Python Reticulum 1.6.2. O recorte cobre o parse da configuração, sua aplicação aos filtros de entrada e a referência upstream. Não é auditoria completa do port nem teste de runtime.

## Pins e validação da referência

| Fonte | Commit/tag conferido | Evidência |
|---|---|---|
| [rns-rs](https://github.com/lelloman/rns-rs/tree/61d35c4da50a95753eef6a5a1cfb9cb51bd42813) | `61d35c4da50a95753eef6a5a1cfb9cb51bd42813` | checkout local limpo; [`UPSTREAM.md` do commit](https://github.com/lelloman/rns-rs/blob/61d35c4da50a95753eef6a5a1cfb9cb51bd42813/UPSTREAM.md) aponta para Reticulum 1.6.2 em `88bbf939…` |
| [Reticulum upstream](https://github.com/markqvist/Reticulum/tree/88bbf939a8e2a3b61f2504d011cfd685c9de290c) | tag object `68605d43dcab8fabec3ef3f59a3723beba520a09`; commit apontado `88bbf939a8e2a3b61f2504d011cfd685c9de290c` | `git ls-remote` e checkout local do tag resolveram ao mesmo commit; HEAD e árvore foram conferidos localmente |

A [página de releases](https://github.com/markqvist/Reticulum/releases) consultada ainda apresenta 1.6.1 como release mais recente, mas o repositório contém o tag `1.6.2`, que resolve ao SHA indicado pelo `rns-rs`. A assinatura SSH do tag não foi validada: `git verify-tag` parou porque `gpg.ssh.allowedSignersFile` não está configurado. Portanto, esta checagem confirma a correspondência do ref e do commit, não a confiança criptográfica do signatário.

## Comportamento observado no código

- Em [`rns-rs` `sections.rs`](https://github.com/lelloman/rns-rs/blob/61d35c4da50a95753eef6a5a1cfb9cb51bd42813/rns-net/src/common/config/sections.rs#L61-L69), `enforce_stamps` presente define `stamps_enforced` e `lr_stamps_enforced` diretamente com o valor parseado. Assim, `no` desliga os dois.
- Os defaults de `rns-rs` mantêm ambos `true`; [`driver/settings.rs`](https://github.com/lelloman/rns-rs/blob/61d35c4da50a95753eef6a5a1cfb9cb51bd42813/rns-net/src/driver/settings.rs#L201-L229) aplica a primeira flag ao engine de anúncios/pedidos de rota e a segunda à tabela de custos de pedidos de link.
- O engine do port descarta pedido de rota inválido quando enforcement está ligado ([`path_requests.rs`](https://github.com/lelloman/rns-rs/blob/61d35c4da50a95753eef6a5a1cfb9cb51bd42813/rns-core/src/transport/path_requests.rs#L303-L339)); o gestor de links condiciona a rejeição do stamp inválido à flag ([`establishment.rs`](https://github.com/lelloman/rns-rs/blob/61d35c4da50a95753eef6a5a1cfb9cb51bd42813/rns-net/src/common/link_manager/establishment.rs#L154-L180)). O teste-fonte `enforce_stamps_no_turns_enforcement_off` cobre os valores `no`, `False`, `off` e `0`, mas não foi executado nesta análise.
- No upstream 1.6.2, os defaults `STAMPS_ENFORCED` e `LR_STAMPS_ENFORCED` são `True` ([`Transport.py`](https://github.com/markqvist/Reticulum/blob/88bbf939a8e2a3b61f2504d011cfd685c9de290c/RNS/Transport.py#L191-L198)). O parser de [`Reticulum.py`](https://github.com/markqvist/Reticulum/blob/88bbf939a8e2a3b61f2504d011cfd685c9de290c/RNS/Reticulum.py#L533-L540) só liga as flags se `enforce_stamps` for verdadeiro; `no` não as desliga. Os caminhos de validação de anúncios/pedidos de rota e de link consultam essas flags.

## Avaliação e limites

Trata-se de divergência comportamental intencional, também descrita pelo próprio `rns-rs`. Com a opção desligada, o nó deixa de aplicar os custos de prova de trabalho a anúncios, pedidos de rota e pedidos de link nos filtros citados. Isso reduz especificamente essa barreira contra spam/abuso de recursos na parte da rede que o nó atende; não demonstra bypass de identidade, assinatura ou criptografia, nem remove por si só outros limites de ingresso. O manual upstream descreve stamps como custo computacional para proteger recursos compartilhados e tornar spam mais caro ([Protecting Open Networks](https://markqvist.github.io/Reticulum/manual/protecting.html)).

A motivação declarada pelo port é manter relaying para pares antigos que ainda não emitem stamps. A escolha depende do operador e do papel do nó; para um gateway aberto, enfraquece uma proteção que o upstream 1.6.2 ativa por padrão. Não é falha explorável demonstrada nem conclusão de seleção. A autorização para alterar as chaves de enforcement em tempo de execução, inclusive pela superfície de gerenciamento, não foi rastreada neste recorte.

## Verificação e decisão

- Revisão somente de fonte fixada: configuração Rust, aplicação no driver, dois filtros de recepção, teste-fonte e código Python da referência. Nenhum código ou script do candidato foi executado; sem build, testes, interop, rede ou reprodução.
- `git ls-remote` e checkout confirmaram a correspondência do tag 1.6.2 e do commit. Verificação criptográfica da assinatura ficou pendente por ausência de `allowedSignersFile` SSH local.
- Sem alteração de dependência, arquitetura, ADR ou snapshot. Critérios e notas continuam N/D; gate A00 pendente.
- Próximos passos: revisar autorização/acesso ao runtime config e testar em laboratório descartável os casos aceito/rejeitado com a referência exata, após validar scripts e configurar verificação de assinatura.
