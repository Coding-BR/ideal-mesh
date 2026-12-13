# A00 P204 — rechecagem do transcript Noise no FIPS `master`

Data: 13/12/2026.

## Objetivo, escopo e aceite

Objetivo: revalidar no branch atual do FIPS o desvio de AAD do transcript documentado por P54 para o release `v0.5.3` e atualizar o impacto para o código de desenvolvimento.

Escopo: FIPS `master` no commit `f89d36765d0e2acf028aea2e5a82481036c13052` (`0.6.0-dev`), especialmente `crates/fips-core/src/noise/handshake.rs`, `cipher.rs`, `session.rs` e `README.md`; comparação com a seção 5.2 do [Noise Protocol Framework](https://noiseprotocol.org/noise.html#the-symmetricstate-object). Clone upstream somente para leitura. Nenhum arquivo upstream foi alterado.

Aceite: confirmar o AAD efetivamente fornecido nas operações AEAD do handshake, verificar se a divergência é intencional no contrato de wire e localizar consumidores internos atuais de `handshake_hash()`. Não inferir bypass de autenticação sem caminho demonstrado.

## Evidências

| Área | Evidência | Conclusão limitada |
|---|---|---|
| Regra Noise | A seção 5.2 define `EncryptAndHash` como `EncryptWithAd(h, plaintext)` e `DecryptAndHash` como `DecryptWithAd(h, ciphertext)`, antes de misturar o ciphertext ao hash. [Especificação, operações de `SymmetricState`](https://noiseprotocol.org/noise.html#the-symmetricstate-object) | O `h` corrente deve ser autenticado nas mensagens cifradas do handshake Noise. |
| Estado e operações | `SymmetricState` mantém `h`, mas os wrappers chamam `CipherState::encrypt/decrypt` sem argumento de AAD. As operações da cifra passam `&[]` à AEAD; só depois o código mistura o ciphertext em `h`. [Estado e wrappers](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/crates/fips-core/src/noise/handshake.rs#L43-L114) · [Cifra e AAD vazio](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/crates/fips-core/src/noise/cipher.rs#L237-L270) | P54 continua confirmado no branch atual: o transcript não é AAD das cifras do handshake. IK e XK reutilizam os wrappers nos campos cifrados. |
| Contrato de wire | O README atual declara como invariante que a AEAD do handshake usa AAD vazio e afirma que vincular `h` mudaria cada mensagem. [Invariantes do módulo Noise](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/crates/fips-core/src/noise/README.md#L99-L116) | A divergência é registrada pelo upstream como comportamento intencional do wire atual, não como omissão acidental a corrigir sem versionamento. |
| Uso do hash no branch atual | `handshake_hash` é copiado à sessão e continua disponível por getter público. O comentário de `SymmetricState` diz que a produção não o lê; o comentário de `NoiseSession` diz que nenhuma chave é derivada dele. A busca estática pela árvore dos crates encontrou referências à definição/cópia/getter e ao `Debug`, mas nenhum chamador interno; os demais usos achados são testes. [Estado simétrico](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/crates/fips-core/src/noise/handshake.rs#L43-L54) · [Campo e contrato da sessão](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/crates/fips-core/src/noise/session.rs#L27-L38) · [Getter](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/crates/fips-core/src/noise/session.rs#L243-L246) | A afirmação de P54 de que o hash alimenta o epoch do mecanismo de entrega descreve o release revisado, não este `master`. A API continua permitindo consumo externo, mas não há consumidor interno de produção localizado nesta revisão. |

## Resultado e impacto

**Desvio confirmado em relação ao Noise Protocol Framework; vulnerabilidade explorável não demonstrada.** Um peer Noise que usa a seção 5.2 autenticará cada campo com o `h` corrente, enquanto o branch FIPS usa AAD vazio. As tags dos campos cifrados não são compatíveis diretamente; portanto, interoperabilidade com uma implementação conforme não deve ser presumida. O README do `master` confirma que o wire atual escolhe deliberadamente AAD vazio. Isso exige uma decisão de protocolo e compatibilidade, não uma correção local silenciosa.

O branch atual não mostra o consumidor de produção de `handshake_hash()` relatado em P54 para `v0.5.3`. A cópia e o getter público permanecem, mas a busca estática não encontrou chamador interno de produção. Essa mudança reduz o impacto local atribuído ao hash no `master`; não remove a divergência de AAD nem demonstra um bypass de autenticação. A AEAD do transporte, incluindo AAD próprio para cabeçalhos de frames, não corrige a diferença do handshake.

Para a A00, se compatibilidade com Noise for requisito, o FIPS não pode ser tratado como interoperável com esse framework sem mudança/versionamento do wire, vetores e verificação independente. Se o formato atual for mantido como protocolo próprio, deve ser especificado e avaliado com nome e garantias próprios. Esta revisão não escolhe entre essas opções nem aprova o FIPS como fundação.

## Limites e decisão

- Leitura estática do commit fixado; pesquisa de referências no workspace upstream clonado em modo somente leitura.
- Build, testes, vetores criptográficos, tráfego e interoperabilidade independente não foram executados.
- Nenhum bypass, substituição aceita ou comprometimento de sessão foi demonstrado; não há classificação CVSS.
- Sem mudança de arquitetura: snapshots e ADRs mantidos; critérios N/D e Gate A00 pendente.
