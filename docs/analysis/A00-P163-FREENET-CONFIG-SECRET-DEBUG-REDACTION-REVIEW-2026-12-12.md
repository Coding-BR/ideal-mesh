# A00 P163 — redaction de segredos em `Debug` no Freenet

Data: 12/12/2026.

## Objetivo e escopo

Comparar a representação de diagnóstico da configuração Freenet com o requisito `SECURITY.md` de não colocar chaves em logs, como continuação da revisão P162. Leitura estática do commit `b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac` (Freenet `v0.2.176`), limitada a `Config`, `SecretArgs`, `Secrets` e ao teste-fonte de redaction. Nenhum build, teste, daemon ou segredo real foi usado.

## Evidência

`Config` deriva `Debug` e contém `Secrets`. A estrutura `Secrets` tem a keypair X25519 de transporte, cipher de 32 bytes, nonce de 24 bytes e seus caminhos. Em vez de derivar `Debug`, implementa-o manualmente: os três campos materiais aparecem como marcadores redigidos; os caminhos continuam visíveis. A implementação também deriva Serde, mas marca os bytes da keypair, cipher e nonce com `serde(skip)`, serializando somente os caminhos opcionais.

`SecretArgs`, incluído em `ConfigArgs` (que deriva `Debug`), contém apenas os caminhos de keypair, nonce e cipher. Assim, formatar os argumentos pode revelar caminhos locais, mas não os bytes carregados dos segredos.

Há teste-fonte `debug_format_redacts_cipher_and_nonce` que instancia `Secrets` com bytes marcadores e exige que suas representações hexadecimal e decimal não apareçam. O campo de keypair é emitido como texto literal `<redacted>` pela implementação manual, embora esse teste não confira especificamente os bytes privados da keypair.

Na busca estática pelo ponto de entrada e usos revistos, não encontrei formatação direta de `Config` ou `Secrets` nos logs de inicialização. Isso não cobre consumidores externos que possam definir suas próprias representações ou converter campos em texto.

## Avaliação

**Controle positivo no escopo:** embora `Config` derive `Debug`, seu campo de material secreto tem formatação redigida e não serializa esses bytes. Isso reduz o risco da exposição genérica observada em P162 no FIPS, cuja configuração derivava `Debug` diretamente sobre o `nsec` em texto.

Não foi demonstrado vazamento do material coberto por `Secrets` via `Debug` ou Serde nessa configuração. Caminhos de arquivos podem aparecer no diagnóstico; o restante da revisão de segredos do Freenet — armazenamento, ACLs, grants, environment, erros e logs de outros subsistemas — não é concluído aqui. Não atribuo CVSS nem altero nota/decisão.

## Efeito na ficha e decisão

P163 registra um controle positivo para a configuração Freenet e delimita que paths ainda são formatáveis. A ficha segue parcial; nenhuma nota muda, a matriz permanece N/D, sem adoção, e o gate A00 continua PENDENTE.

## Limites

Somente leitura estática do checkout fixado. O teste mencionado foi lido, não executado. A busca por formatação de `Config` ficou limitada aos caminhos de configuração e entrypoints consultados; não prova ausência global de formatação em crates consumidores ou deployments.

## Fontes fixadas

- [`Config` deriva `Debug` e inclui `Secrets`](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/config.rs#L2302-L2316)
- [`Secrets` e sua implementação manual redigida de `Debug`/Serde](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/config/secret.rs#L286-L328)
- [`SecretArgs` contém somente caminhos de arquivos](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/config/secret.rs#L142-L155)
- [Teste-fonte que exige redaction de cipher e nonce](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/wasm_runtime/secrets_store/store.rs#L7773-L7805)
- [Requisitos locais de segredo](../../SECURITY.md); [P162 — configuração FIPS](A00-P162-FIPS-CONFIG-SECRET-DEBUG-REVIEW-2026-12-12.md)
