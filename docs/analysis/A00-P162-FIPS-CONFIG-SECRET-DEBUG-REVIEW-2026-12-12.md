# A00 P162 — segredo da identidade na representação Debug do FIPS

Data: 12/12/2026.

## Objetivo e escopo

Complementar P53 no requisito `SECURITY.md` de não colocar chaves em logs. Leitura estática de FIPS `v0.5.3`, commit `f4a5b4a8e61e340e6be7551608109a5c399f8353`, centrada nos tipos públicos de configuração e nos logs de inicialização. O checkout foi conferido nesse SHA. Nenhum build, teste, daemon ou valor real de chave foi usado.

## Evidência

`IdentityConfig` é público, deriva `Debug` e contém `pub nsec: Option<String>`. O campo só é omitido de `Serialize` quando está `None`; se configurado, a serialização inclui seu texto. `NodeConfig` e o `Config` raiz também derivam `Debug` e contêm essa estrutura. Como resultado direto da derivação padrão, formatar `IdentityConfig`, `NodeConfig` ou `Config` com `{:?}` inclui o valor completo de `nsec` quando ele está configurado.

O tipo `Identity` adota tratamento diferente: seu `Debug` manual mostra endereço público e endereço de rede, omitindo `keypair`; há teste-fonte que verifica essa omissão. Não encontrei tratamento equivalente em `IdentityConfig`.

No caminho de inicialização do binário examinado, `fips.rs` registra a origem da identidade, erros de `resolve_identity`, `npub` e endereços públicos; não encontrei nesse trecho formatação direta do `Config` nem do campo `nsec`. `fipsctl keygen --stdout` imprime a chave de propósito quando a opção explícita é escolhida, comportamento documentado pelo CLI e separado da representação automática de configuração.

## Avaliação

**Achado condicional:** a API pública de configuração tem uma representação `Debug` que revela a chave privada em texto. Se o integrador usar `dbg!`, `format!("{config:?}")` ou registrar o objeto com um logger, o segredo pode ser copiado para logs/diagnósticos. Isso contradiz o requisito local de redigir segredos e precisa de tratamento antes de uma integração que formate a configuração.

A leitura confirma a capacidade de exposição pela representação padrão, não um log automático do daemon v0.5.3, vazamento remoto ou exploração sem acesso local/código integrador. Serializar uma configuração com `nsec` também inclui o valor, compatível com o suporte existente a chave explícita em YAML; isso exige que consumidores não reutilizem essa serialização como diagnóstico público. Nenhum valor de chave foi produzido ou exposto nesta revisão.

Recomendação para o candidato: remover `Debug` derivado ou implementar uma representação manual redigida para `IdentityConfig` e para caminhos de configuração que o envolvam; acrescentar teste que exija ausência do valor em `Debug`. A revisão não altera o upstream nem atribui CVSS.

## Efeito na ficha e decisão

P162 adiciona à ficha FIPS uma lacuna concreta de redaction na API pública. A exposição depende de um consumidor formatar/logar configuração com `nsec`; não altera a conclusão de P53 sobre armazenamento, permissões ou cópias em memória. FIPS continua parcial, sem nota ou adoção; matriz N/D e gate A00 PENDENTE.

## Limites

Leitura do checkout fixado e dos caminhos de inicialização indicados; nenhum teste foi executado, conforme o escopo desta rodada. Não foi auditado cada consumidor externo da API, backend de logging, wrapper, dump de configuração ou mensagem transitiva de erro. A presença de uma API que pode expor segredo não comprova que um deployment específico o registre.

## Fontes fixadas

- [`IdentityConfig`: `Debug`, `Serialize` e `nsec`](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/config/mod.rs#L1054)
- [`NodeConfig` contém `IdentityConfig`](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/config/node.rs#L1224)
- [`Config` raiz deriva `Debug`/`Serialize` e contém `NodeConfig`](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/config/mod.rs#L1425)
- [`Config` e `IdentityConfig` reexportados pela API crate](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/lib.rs#L49)
- [`Identity` usa `Debug` manual que omite a keypair](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/identity/local.rs#L183)
- [Teste-fonte da representação redigida de `Identity`](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/identity/tests.rs#L625)
- [Logs de inicialização do daemon](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/bin/fips.rs#L161)
- [Saída explícita do `fipsctl keygen --stdout`](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/bin/fipsctl.rs#L53)
- [Requisitos locais de segredo](../../SECURITY.md); [P53 — armazenamento/ciclo de vida](A00-P53-FIPS-IDENTITY-KEY-LIFECYCLE-REVIEW-2026-12-11.md).
