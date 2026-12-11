# A00 P54 — transcript do handshake Noise no FIPS

Data: 11/12/2026.

## Objetivo, escopo e aceite

Objetivo: verificar se o transcript Noise do FIPS é autenticado como dado associado nas cifras do handshake e qual impacto estático isso tem para interoperabilidade e para a ficha A00.

Escopo: FIPS v0.5.3 no commit `f4a5b4a8e61e340e6be7551608109a5c399f8353`; leitura de `src/noise/mod.rs`, `src/noise/handshake.rs`, `src/noise/session.rs`, `src/node/bloom.rs` e `src/proto/mmp/delivery.rs`, comparada às regras da seção 5.2 do [Noise Protocol Framework](https://noiseprotocol.org/noise.html#the-symmetricstate-object). Nenhum arquivo upstream foi alterado. Não foram executados build, testes, daemon ou experimento de interoperabilidade.

Aceite: localizar as operações `EncryptAndHash`/`DecryptAndHash`, comparar o AAD exigido pela especificação, rastrear os consumidores de `handshake_hash()` e limitar as conclusões ao que o código demonstra.

## Evidências

| Área | Evidência | Conclusão limitada |
|---|---|---|
| Regra Noise | A seção 5.2 define `EncryptAndHash` como `EncryptWithAd(h, plaintext)` e `DecryptAndHash` como `DecryptWithAd(h, ciphertext)`, só então misturando o ciphertext em `h`. O framework também descreve `h` como hash de todo o handshake. [Especificação, estado simétrico](https://noiseprotocol.org/noise.html#the-symmetricstate-object) | O transcript corrente deve ser autenticado pela AEAD em cada campo cifrado do handshake, na ordem do padrão. |
| Handshake FIPS | `SymmetricState` mantém `h` por `mix_hash`, mas `encrypt_and_hash` chama `self.cipher.encrypt(plaintext)` e `decrypt_and_hash` chama `self.cipher.decrypt(ciphertext)`; depois ambas misturam o ciphertext em `h`. `CipherState::encrypt/decrypt` encaminham AAD vazio (`&[]`). [Estado simétrico e chamadas](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/noise/handshake.rs#L28-L104) · [Cifra com AAD vazio](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/noise/mod.rs#L278-L326) | O `h` do transcript não está autenticado como AAD no handshake IK/XK revisado. A implementação também escreve no próprio comentário que o hash não é passado à AEAD. |
| Campos afetados | Os caminhos IK chamam `encrypt_and_hash`/`decrypt_and_hash` para a chave estática e para o epoch; XK usa as mesmas funções para os campos cifrados. [IK](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/noise/handshake.rs#L432-L509) · [XK](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/noise/handshake.rs#L914-L1011) | A diferença alcança campos protegidos em ambos os padrões, não apenas uma função auxiliar sem uso. |
| Hash da sessão | `into_session` copia o `handshake_hash` para `NoiseSession`. Em produção, `node::bloom::link_evidence` usa seus primeiros 8 bytes como epoch da sessão; `LinkEvidence` usa o epoch para delimitar comparação de counters e reenvio de anúncios. [Cópia para a sessão](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/noise/handshake.rs#L1060-L1088) · [Uso no link evidence](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/bloom.rs#L291-L307) · [Semântica do epoch](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/proto/mmp/delivery.rs#L69-L91) | O hash tem consumidor de produção para identificar a sessão no mecanismo local de confirmação/reenvio. Isso não o torna AAD nem material de derivação das chaves de tráfego. O comentário de `handshake.rs` que diz que nada em produção o lê é impreciso. |

## Resultado e impacto

**Desvio confirmado das regras de processamento Noise; vulnerabilidade explorável não demonstrada.** O FIPS calcula e expõe o transcript, mas não o autentica nos campos AEAD do handshake. Uma implementação que siga a seção 5.2 usa `h` como AAD; portanto, não calcula a mesma tag para os campos cifrados e a interoperabilidade com um peer Noise compatível não deve ser presumida. O nome Noise no código não basta para transferir ao fluxo revisado as garantias da construção especificada.

A ausência de AAD de transcript remove essa vinculação de contexto exigida pelo framework. A leitura estática não estabeleceu um caminho concreto de bypass de autenticação, substituição aceita ou comprometimento de sessão entre dois peers FIPS; não atribuímos CVSS nem classificamos isto como vulnerabilidade confirmada. O uso do hash como epoch de 64 bits no controle local de entrega é uma finalidade distinta e não substitui autenticação do transcript.

O transporte estabelecido tem métodos AAD separados que vinculam o cabeçalho externo dos frames. Esse caminho não corrige a divergência ocorrida durante o handshake.

## Relação com o Ideal Mesh

O `SECURITY.md` exige criptografia autenticada, identidade verificável e ausência de fallback silencioso para plaintext. Antes de considerar o FIPS como fundação, a revisão humana especializada deve decidir se o candidato precisa seguir o framework Noise ou especificar um protocolo distinto. Se a intenção for Noise, corrigir o fluxo upstream para passar o `h` corrente como AAD, respeitando a ordem de cada padrão, e verificar vetores e interoperabilidade com implementação independente. Se a intenção for protocolo próprio, documentar formalmente nome, propriedades e análise criptográfica próprios; não alegar compatibilidade ou garantias Noise sem essa evidência.

## Limites e decisão

- Revisão estática do commit fixado; o clone upstream ficou somente para leitura.
- Build, testes, vetores criptográficos e interoperabilidade não foram executados.
- Resultado é um bloqueador de compatibilidade/avaliação para possível adoção, não decisão final sobre o candidato.
- Sem mudança arquitetural: snapshots e ADRs mantidos; Gate A00 continua pendente.
