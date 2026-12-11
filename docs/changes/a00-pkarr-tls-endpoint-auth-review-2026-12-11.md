# A00 — registro documental: autenticação TLS de endpoints PKARR

Data: 11/12/2026

## Escopo

P19 seguiu a feature TLS opcional de PKARR `v9.0.0` no SHA `345230027f17b94a322df385d8ce7b3dac294de3`, do registro HTTPS/SVCB assinado ao uso de Raw Public Keys Ed25519 em `rustls`.

## Evidência registrada

- O verificador compara o SPKI do servidor com a chave do endpoint resolvida pelo hostname em registros PKARR; rejeita cadeia intermediária e negocia Ed25519.
- O servidor pode gerar RPK a partir de `Keypair`; o exemplo reutiliza essa chave para o registro assinado e TLS passthrough.
- O helper de cliente usa `with_no_client_auth`: autenticação de servidor, sem identidade autenticada do cliente.
- TLS é opcional, fora do default `full-client` e não habilitado no navegador WASM.
- O callback de verificação resolve endpoints via `block_on`; comentário/TODO no código registra uma lacuna de cache/configuração por conexão a investigar em runtime.
- Os arquivos de teste revistos cobrem parsing e conversão de chave, não demonstram um conjunto de handshake positivo/negativo. Não executados.

## Impacto e verificações

Somente documentação e índices A00. Sem mudança normativa, dependência, API, código ou arquitetura. Leitura estática do commit e dos testes-fonte; sem build, teste, tráfego ou benchmark. Matriz permanece N/D.

## Risco e reversão

A feature prova uma capacidade opcional de autenticação do servidor, não autenticação mútua, autorização por operação ou ciclo de vida completo das chaves. Reverter este registro e as entradas de índice remove apenas evidência documental.
