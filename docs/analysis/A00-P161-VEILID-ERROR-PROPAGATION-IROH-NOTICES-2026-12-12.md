# A00 P161 — propagação do erro do Veilid e avisos BSD do Iroh

Data: 12/12/2026.

## Objetivo e escopo

Completar duas lacunas das fichas parciais de Iroh `v1.6.0` e Veilid `v0.5.8`, nos SHAs de P10: seguir o erro que formata a chave secreta do Veilid até a fronteira de inicialização e conferir o texto dos avisos BSD-3-Clause incluídos nos crates Cargo de Iroh. Leitura estática dos arquivos upstream fixados e dos inventários P9/P11; sem build, teste, pacote, execução ou tráfego.

## Veilid — caminho do erro

Em `setup_public_key`, uma incompatibilidade entre as chaves pública e secreta persistidas constrói `VeilidAPIError::Generic` com ambas formatadas. O macro `apibail_generic!` aplica `format!`, portanto a chave já fica armazenada na mensagem do erro. `setup_public_keys` propaga o resultado por `?` durante `RoutingTable::init_async`.

O macro de componente encaminha `init_async` ao registro de componentes. Quando a inicialização falha, `VeilidComponentRegistry::init` registra `Error initializing component ...: {}` usando o erro formatado e aborta a inicialização. A implementação de `VeilidAPIError::Generic` mostra seu campo `message` em `Display`. Assim, esse caminho produz um evento de log local que contém a chave secreta, sujeito ao destino/configuração do logging.

Em seguida, `try_new_common` converte o relatório de inicialização em `VeilidAPIError`, preservando a variante tipada quando possível, e `api_startup` retorna o erro ao chamador. A documentação da mesma API diz que a chamada aguarda os subsistemas locais e que a rede só é vinculada quando o nó se conecta. Portanto, o caminho revisado não entrega essa mensagem como resposta de protocolo a um peer remoto. O chamador ainda pode exibi-la, registrá-la ou encaminhar diagnósticos; esses consumidores e bindings não foram rastreados. Não houve execução para observar um backend de log.

**Classificação:** exposição de segredo confirmada no evento de log produzido pelo fluxo de inicialização e na mensagem do erro retornado à aplicação. Destino externo do log/erro não verificado; sem evidência de envio a peer remoto, exploração remota ou impacto em runtime. Não se atribui severidade CVSS.

## Iroh — conteúdo dos avisos incluídos

P9 registrou que as listas de conteúdo de `iroh 1.6.0` e `iroh-relay 1.6.0` incluem `LICENSE-BSD3`, mas não listam `LICENSE-MIT` nem `LICENSE-APACHE` da raiz do repositório. Ambos os manifests declaram `MIT OR Apache-2.0` e não definem `license-file`.

No crate `iroh`, `LICENSE-BSD3` identifica partes derivadas de Tailscale e aponta especificamente `./src/socket**`; contém titularidade Tailscale e condições BSD de retenção do aviso/condições/disclaimer na fonte e de reprodução em documentação ou outros materiais na distribuição binária. O arquivo `iroh-relay/LICENSE-BSD3` também indica código derivado de Tailscale e contém as condições BSD, mas não lista caminhos específicos.

O recorte confirma o conteúdo desses dois avisos; não mapeia todos os headers de arquivos distribuídos, o conteúdo completo de fontes licenciadas, nem notices em binários, instaladores ou outros canais. A diferença entre o campo SPDX dos manifests e os arquivos listados é ponto para reconciliação da distribuição, não evidência de violação ou parecer jurídico.

## Efeito nas fichas e decisão

P161 atualiza a ficha Veilid: agora há caminho estático até o evento de log e o erro retornado por `api_startup`; a exposição em rede remota não foi demonstrada. A ficha Iroh mantém aberta a reconciliação de notices e headers, agora com o escopo/teor dos avisos BSD documentado. Não há notas por critério, seleção, adoção ou mudança arquitetural; matriz N/D e gate A00 PENDENTE.

## Fontes fixadas

- [Veilid — validação e mensagem em `setup_public_key`](https://gitlab.com/veilid/veilid/-/blob/759da70be95497cfaa2e0bb8c122b16c8cac449e/veilid-core/src/routing_table/mod.rs#L810)
- [Veilid — inicialização da tabela de roteamento](https://gitlab.com/veilid/veilid/-/blob/759da70be95497cfaa2e0bb8c122b16c8cac449e/veilid-core/src/routing_table/mod.rs#L385)
- [Veilid — registro do erro de inicialização de componente](https://gitlab.com/veilid/veilid/-/blob/759da70be95497cfaa2e0bb8c122b16c8cac449e/veilid-core/src/component.rs#L267)
- [Veilid — preservação e retorno do erro por `api_startup`](https://gitlab.com/veilid/veilid/-/blob/759da70be95497cfaa2e0bb8c122b16c8cac449e/veilid-core/src/core_context.rs#L19)
- [Veilid — fronteira de inicialização e vínculo à rede](https://gitlab.com/veilid/veilid/-/blob/759da70be95497cfaa2e0bb8c122b16c8cac449e/veilid-core/src/core_context.rs#L296)
- [Veilid — `apibail_generic!`](https://gitlab.com/veilid/veilid/-/blob/759da70be95497cfaa2e0bb8c122b16c8cac449e/veilid-core/src/veilid_api/types/error.rs#L27); [`Display` do erro genérico](https://gitlab.com/veilid/veilid/-/blob/759da70be95497cfaa2e0bb8c122b16c8cac449e/veilid-core/src/veilid_api/types/error.rs#L196)
- [Iroh — manifesto do crate `iroh`](https://github.com/n0-computer/iroh/blob/9432590936f1bb9b7ad6d3933d5584c0da1478fd/iroh/Cargo.toml#L1)
- [Iroh — manifesto do crate `iroh-relay`](https://github.com/n0-computer/iroh/blob/9432590936f1bb9b7ad6d3933d5584c0da1478fd/iroh-relay/Cargo.toml#L1)
- [Iroh — aviso BSD3 do crate `iroh`](https://github.com/n0-computer/iroh/blob/9432590936f1bb9b7ad6d3933d5584c0da1478fd/iroh/LICENSE-BSD3)
- [Iroh — aviso BSD3 do crate `iroh-relay`](https://github.com/n0-computer/iroh/blob/9432590936f1bb9b7ad6d3933d5584c0da1478fd/iroh-relay/LICENSE-BSD3)
- [P9 — inventário de arquivos Cargo](A00-P9-PACKAGED-LICENSE-REVIEW-2026-12-11.md); [P11 — identidade e persistência](A00-P11-IDENTITY-KEYS-REVIEW-2026-12-11.md).
