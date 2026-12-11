# A00 P56 — wrappers criptográficos e despacho AEAD no FIPS

Data: 11/12/2026.

## Objetivo, escopo e aceite

Objetivo: seguir o ECDH secp256k1 e o AEAD ChaCha20-Poly1305 usados pelo FIPS até as interfaces C/assembly das versões fixadas, validando o tamanho do buffer do callback e comparando o despacho por CPU com o comentário no código FIPS.

Escopo: FIPS v0.5.3 no commit `f4a5b4a8e61e340e6be7551608109a5c399f8353`; leitura estática de `src/noise/handshake.rs`, `src/noise/mod.rs`, `Cargo.lock` e das fontes de registry `secp256k1 0.30.0`, `secp256k1-sys 0.10.1` e `ring 0.17.14`. Foram consultados `ecdh.rs`, o header e a implementação C de ECDH, `chacha20_poly1305/{mod.rs,integrated.rs}` e o despacho de CPU do Ring. Referências externas incluem a [API C ECDH](https://github.com/bitcoin-core/secp256k1/blob/v0.6.0/include/secp256k1_ecdh.h), a [implementação C ECDH](https://github.com/bitcoin-core/secp256k1/blob/v0.6.0/src/modules/ecdh/main_impl.h), a [fonte Rust do secp256k1 0.30.0](https://docs.rs/crate/secp256k1/0.30.0/source/src/ecdh.rs) e o [despacho integrado do Ring 0.17.14](https://apache.googlesource.com/teaclave-crates/+/3d319e3ac822d63fcc9b994d96d5ff3a1c83f7bd/ring-0.17.14/src/aead/chacha20_poly1305/integrated.rs). Nenhum arquivo upstream foi alterado. Não foram executados build, testes, link ou runtime.

Aceite: estabelecer se o callback de 64 bytes excede o contrato/tamanho do buffer, mapear os ramos de implementação descritos pela versão travada e classificar a discrepância do comentário sem presumir execução de uma variante específica.

## Evidências

| Área | Evidência | Conclusão limitada |
|---|---|---|
| Dependências fixadas | `Cargo.lock` fixa `ring 0.17.14` (`a4689e6c2294d81e88dc6261c768b63bc4fcdb852be6d1352498b114f61383b7`), `secp256k1 0.30.0` (`b50c5943d326858130af85e049f2661ba3c78b26589b8ab98e65e80ae44a1252`) e `secp256k1-sys 0.10.1` (`d4387882333d3aa8cb20530a17c69a3752e97837832f34f6dccc760e715001d9`). | As fontes consultadas correspondem às versões do perfil. Isto não prova quais objetos nativos são ligados em um artefato executável. |
| ECDH e callback C | `HandshakeState::ecdh` chama `shared_secret_point`. O wrapper Rust aloca `[u8; 64]`; o callback copia 32 bytes de `x` e 32 de `y`. No header C empacotado, `output` é descrito como o array a preencher pelo callback; o tamanho de 32 bytes é especificado para a implementação SHA-256 padrão, e `secp256k1_ecdh` não recebe comprimento de saída. A implementação chama `hashfp(output, x, y, data)` diretamente. [FIPS ECDH](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/noise/handshake.rs#L370-L383) · [API C](https://github.com/bitcoin-core/secp256k1/blob/v0.6.0/include/secp256k1_ecdh.h) · [Implementação C](https://github.com/bitcoin-core/secp256k1/blob/v0.6.0/src/modules/ecdh/main_impl.h) | O chamador reserva 64 bytes para o callback que escreve 64. A suspeita inicial de overflow por presumir saída C fixa em 32 bytes não se confirma nesta chamada. A análise não audita todas as APIs de `secp256k1` nem substitui build/link do pacote. |
| Uso do ponto DH | O FIPS calcula SHA-256 dos primeiros 32 bytes (`x`) e zera os buffers locais do ponto e do digest antes de devolver o resultado de 32 bytes ao chamador. [Trecho FIPS](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/noise/handshake.rs#L370-L383) | O recorte confirma o tratamento neste wrapper. Cópias temporárias em registradores/stack e a limpeza posterior do valor retornado ficam fora desta constatação. |
| Caminho AEAD no FIPS | `CipherState::build_cipher` cria `UnboundKey` com `CHACHA20_POLY1305` e guarda um `LessSafeKey`; os wrappers de cifra passam nonce, dados e o slice AAD ao Ring. [Construção e wrappers FIPS](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/noise/mod.rs#L269-L275) · [Descrição de dispatch no FIPS](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/noise/mod.rs#L182-L195) | O FIPS delega a implementação do AEAD ao Ring. O wrapper encaminha o AAD recebido; no handshake revisto em P54 esse valor é vazio. `LessSafeKey` não mostra qual branch será escolhido em uma máquina concreta. |
| Despacho do Ring 0.17.14 | A implementação integrada existe para `x86_64` e `aarch64` little-endian. No x86_64, SSE4.1 é requisito do ramo integrado e AVX2 junto com BMI2 é opcional; havendo ambos, usa o símbolo AVX2, caso contrário o símbolo SSE4.1. Em AArch64 little-endian o ramo exige NEON. Se não houver o recurso requerido, ou em outros alvos, `mod.rs` cai no caminho de fallback. [Despacho x86_64/AArch64](https://apache.googlesource.com/teaclave-crates/+/3d319e3ac822d63fcc9b994d96d5ff3a1c83f7bd/ring-0.17.14/src/aead/chacha20_poly1305/integrated.rs) · [Seleção/fallback](https://docs.rs/crate/ring/0.17.14/source/src/aead/chacha20_poly1305/mod.rs) | O código fonte define as opções possíveis na versão travada; não identifica os recursos do host, o símbolo ligado ou o caminho efetivamente executado. |
| Precisão do comentário FIPS | O comentário em `src/noise/mod.rs` diz que o Ring usa “AVX2/AVX-512” em x86_64. O despacho integrado correspondente do Ring 0.17.14 expõe AVX2 e SSE4.1; não encontramos ramo AVX-512 nesse código. | Divergência documental no comentário upstream, sem efeito criptográfico ou falha de execução demonstrados. A descrição deve refletir a versão e as condições de dispatch fixadas. |

## Resultado e classificação

**Mapa estático de wrapper e dispatch; suspeita de overflow de ECDH descartada para o buffer examinado; divergência documental confirmada. Nenhuma vulnerabilidade criptográfica ou de memória confirmada.** O callback personalizado recebe o ponteiro para a saída e escreve 64 bytes no array de 64 bytes alocado pelo wrapper Rust. A saída de 32 bytes documentada para o callback padrão não é o limite do callback personalizado.

No Ring fixado, a afirmação de AVX-512 no comentário FIPS não corresponde ao despacho ChaCha20-Poly1305 lido: o ramo integrado x86_64 seleciona AVX2+BMI2 opcional ou SSE4.1, e AArch64 little-endian usa NEON. O restante desta revisão não valida a corretude do assembly, a ABI dos símbolos no artefato final, resistência a canais laterais ou presença de cada feature nos alvos de publicação.

## Relação com o Ideal Mesh e próximos passos

O ADR-0004 permite FFI necessária quando isolada e justificada; o ADR-0005 mantém a seleção do núcleo pendente até evidência suficiente. Uma adaptação futura deve corrigir ou remover a menção a AVX-512 no comentário do FIPS e fixar por alvo quais fontes e símbolos do Ring são incluídos. A revisão seguinte pode inspecionar os outros limites FFI de alto impacto do FIPS, em especial `rustables`/`bindgen`, `libc` e contratos de buffers/ownership, sem tratar o mapeamento como auditoria completa.

## Limites e decisão

- Checkout upstream permaneceu limpo e fixado no commit declarado; nenhuma alteração de código foi feita.
- Revisão estática de fontes do registry; sem build, testes, link, fuzzing, sanitizers ou execução por plataforma.
- Não há CVSS, adoção ou decisão de rejeição. Revisão humana e Gate A00 continuam pendentes.
- Sem mudança de arquitetura: ADRs, snapshots e topologia mantidos.
