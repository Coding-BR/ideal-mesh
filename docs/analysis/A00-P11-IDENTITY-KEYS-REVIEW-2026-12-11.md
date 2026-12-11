# A00 P11 — identidade, persistência e tratamento de chaves

Data: 11/12/2026
Estado: leitura estática dos commits de P10; sem execução, teste ou integração.

## Fontes e método

| Projeto | Release | Commit auditado | Escopo desta rodada |
|---|---|---|---|
| Iroh | `v1.6.0` | `9432590936f1bb9b7ad6d3933d5584c0da1478fd` | identidade do endpoint, chave secreta, bind, handshake e decisão de aceitar peers |
| Veilid | `v0.5.8` | `759da70be95497cfaa2e0bb8c122b16c8cac449e` | kinds criptográficos ativos, criação/persistência da identidade, cifra do TableStore e formatação de erros/chaves |

As fontes temporárias são os mesmos checkouts fixados em [P10](A00-P10-IROH-VEILID-STATIC-INTAKE-2026-12-11.md); nenhum código upstream foi copiado para o Ideal Mesh. A revisão seguiu os caminhos de configuração e chamadas indicados abaixo. Não examinou todos os consumidores de erros, formatos de backup, rotação, recuperação ou autorização de aplicação.

## Comparação observada

| Questão | Iroh v1.6.0 | Veilid v0.5.8 |
|---|---|---|
| Identidade de rede | `EndpointId` é a chave pública Ed25519 do endpoint. | O node ID é tipado pelo crypto kind e derivado da chave pública: é a própria chave quando tem o tamanho de coordenada, ou um hash truncado nos demais casos. |
| Identidade estável | `Endpoint::bind` gera uma chave nova se o chamador não passar uma; a aplicação deve guardar e fornecer a chave para manter o ID entre reinícios. | A inicialização lê chaves de configuração e do TableStore, valida o par, gera um par se não encontrar um válido e grava as chaves no TableStore. |
| Peer no handshake | QUIC/TLS autentica o ID público do peer. O código obtém o ID do certificado do peer. | Esta rodada confirmou configuração e persistência da chave de nó, mas não rastreou integralmente a assinatura e a autorização em todas as mensagens/protocolos. |
| Autorização de aplicação | A documentação de código explicita que cabe à aplicação decidir se aceita o peer autenticado. | Não classificada nesta rodada; permanece pendente para o mapeamento do protocolo e das políticas da aplicação. |

## Iroh

`EndpointId` é um alias de `PublicKey`. O `SecretKey` é baseado em Ed25519, usa `ZeroizeOnDrop` e imprime `SecretKey(..)` em `Debug`. A serialização da chave existe, mas sua proteção e persistência cabem ao sistema que a integra. No `Builder::bind`, a ausência de chave explícita cai em `SecretKey::generate`; o método `secret_key` documenta que a chave fornecida determina o ID do endpoint. Assim, usar o bind padrão sem persistir uma chave faz o endpoint assumir uma identidade nova após reinício.

No handshake QUIC/TLS, a chave pública do certificado do peer é convertida em `EndpointId`; a documentação do crate afirma que esse ID é autenticado. Ela também atribui à aplicação a política de permitir ou rejeitar o peer. Portanto, identidade autenticada não equivale a autorização de acesso. Não foi revisado um adaptador de armazenamento de chaves nem política de autorização de uma aplicação específica.

Fontes fixadas: [`key.rs`](https://github.com/n0-computer/iroh/blob/9432590936f1bb9b7ad6d3933d5584c0da1478fd/iroh-base/src/key.rs#L259), [`endpoint.rs`](https://github.com/n0-computer/iroh/blob/9432590936f1bb9b7ad6d3933d5584c0da1478fd/iroh/src/endpoint.rs#L231), [`documentação de segurança e transporte`](https://github.com/n0-computer/iroh/blob/9432590936f1bb9b7ad6d3933d5584c0da1478fd/iroh/src/lib.rs#L83), [`extração do ID remoto`](https://github.com/n0-computer/iroh/blob/9432590936f1bb9b7ad6d3933d5584c0da1478fd/iroh/src/endpoint/connection.rs#L375).

## Veilid

O padrão de `veilid-core` (`default-tokio`) ativa `enable-crypto-vld0`; os perfis `default-async-std` e `default-wasm` também ativam VLD0. O código identifica VLD0 com Ed25519. A lista ativa de crypto kinds inclui VLD0; a implementação, o feature gate e a ordem comentados para VLD1 não estão habilitados nesse commit. Embora comentários mencionem primitivas futuras ML-DSA/ML-KEM para VLD1, essa fonte não sustenta atribuir suporte pós-quântico ativo ao release auditado.

Na inicialização da tabela de roteamento, `setup_public_key` consulta primeiro a configuração, depois chaves persistidas (incluindo nomes legados), verifica se o par público/secreto corresponde, gera um par quando necessário e salva as duas chaves na tabela interna `__veilid_config`. A identidade do nó é derivada da chave pública em `generate_node_id`.

O TableStore é documentado como persistência cifrada: durante a inicialização ele obtém ou gera uma chave de cifragem do dispositivo, guarda essa chave pelo ProtectedStore e usa a chave para proteger as tabelas. A documentação do ProtectedStore lista armazenamento apoiado por hardware/keychain em plataformas que o oferecem e permite fallback menos seguro, como arquivo legível pelo proprietário, em dispositivos sem esses recursos quando a configuração permite. Não foi verificada a configuração de um aplicativo ou plataforma concreta; portanto isso não comprova que toda instalação tenha a mesma proteção local.

### Achado estático: chave secreta em mensagem de erro

Se o par público/secreto recuperado não corresponder, `setup_public_key` retorna uma mensagem `VeilidAPIError::Generic` que interpola os dois valores, incluindo `secret_key`. O macro `apibail_generic!` constrói e retorna essa mensagem. A implementação de `Display` do tipo de chave tipado delega ao valor interno; `BareSecretKey` usa uma representação base64url sem padding. Logo, nesse caminho específico, o texto do erro contém a chave secreta codificada.

O que está demonstrado é a inclusão da chave no erro retornado durante essa falha de inicialização. Esta rodada não seguiu todos os consumidores desse erro e não demonstra que ele seja necessariamente escrito em log ou exposto remotamente; o impacto adicional depende de como o chamador apresenta, armazena ou registra o erro. Ainda assim, o formatador de segredo e a mensagem de erro devem ser tratados como risco de exposição antes de uma eventual adoção. A revisão não atribui severidade CVSS nem conclui exploração externa.

Fontes fixadas: [`features padrão`](https://gitlab.com/veilid/veilid/-/blob/759da70be95497cfaa2e0bb8c122b16c8cac449e/veilid-core/Cargo.toml#L22), [`kinds ativos`](https://gitlab.com/veilid/veilid/-/blob/759da70be95497cfaa2e0bb8c122b16c8cac449e/veilid-core/src/crypto/mod.rs#L34), [`tipo SecretKey`](https://gitlab.com/veilid/veilid/-/blob/759da70be95497cfaa2e0bb8c122b16c8cac449e/veilid-core/src/crypto/types/mod.rs#L83), [`carregamento, validação e gravação`](https://gitlab.com/veilid/veilid/-/blob/759da70be95497cfaa2e0bb8c122b16c8cac449e/veilid-core/src/routing_table/mod.rs#L803), [`formatação de SecretKey`](https://gitlab.com/veilid/veilid/-/blob/759da70be95497cfaa2e0bb8c122b16c8cac449e/veilid-core/src/crypto/types/byte_array_types.rs#L207), [`erro que interpola a chave`](https://gitlab.com/veilid/veilid/-/blob/759da70be95497cfaa2e0bb8c122b16c8cac449e/veilid-core/src/routing_table/mod.rs#L883), [`cifra do TableStore`](https://gitlab.com/veilid/veilid/-/blob/759da70be95497cfaa2e0bb8c122b16c8cac449e/veilid-core/src/table_store/mod.rs#L600), [`ProtectedStore e fallback`](https://gitlab.com/veilid/veilid/-/blob/759da70be95497cfaa2e0bb8c122b16c8cac449e/veilid-core/src/veilid_api/api.rs#L255).

## Implicações para a sequência A00

- Para identidade estável no Ideal Mesh, qualquer proposta de Iroh precisa especificar geração, armazenamento, backup, restauração, troca e autorização da chave; o bind padrão sozinho não preserva identidade.
- Se Veilid continuar como candidato, a avaliação deve exigir tratamento redigido de chaves secretas em `Display`/`Debug` e mensagens de erro, além de rastrear os consumidores de erros de inicialização. O achado atual é de revisão estática e não foi corrigido neste repositório.
- A disponibilidade futura de criptografia híbrida ou pós-quântica deve ser confirmada por features e código ativos no commit-alvo, não apenas por comentários sobre tipos futuros.
- Permanece pendente mapear assinatura/autorização de mensagens Veilid, política de pares confiáveis do Ideal Mesh, rotação e recuperação de identidade, e comportamento em cada backend de ProtectedStore.

## Limites e decisão

Não rodei build, teste, benchmark ou binário. Não fiz teste de logs, plataforma ou rede, nem comparei interoperabilidade. Esta é uma leitura estática do código-fonte nos SHAs acima; as descrições do projeto não são resultados medidos.

P11 acrescenta evidência de identidade, persistência e um caminho específico de exposição de segredo. Iroh e Veilid continuam sem notas e sem aprovação; a matriz A00 permanece N/D. Nenhuma dependência, código de rede ou identidade foi integrado ao Ideal Mesh.
