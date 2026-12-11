# A00 P43 — descarte da chave ChaChaPoly no Ring

Data: 11/12/2026.

## Objetivo, escopo e aceite

Objetivo: completar a fronteira deixada aberta por P42 e verificar como o backend Ring do padrão Noise `XX_25519_ChaChaPoly_SHA256` armazena e descarta a chave AEAD.

Escopo: leitura estática do checkout rust-libp2p `v0.57.1` no commit `2fed78f074af91e0c7440eedd08b8f898ad4a3fe`, Snow `0.10.0` e Ring `0.17.14` fixados na evidência P25 para o perfil Linux x86_64 `noise,quic`. A revisão restringe-se à rota ChaCha20-Poly1305 nativa em `ring/src/aead`; não cobre outras cifras, assembly, estado temporário de CPU, outros alvos ou comportamento do compilador.

Aceite: ligar a seleção do resolver à chave Ring, inspecionar o armazenamento e os tipos de descarte na rota selecionada e limitar a conclusão ao código-fonte observado. Nenhum build, teste, handshake ou exame de memória foi executado.

## Evidências

| Área | Evidência | Conclusão limitada |
|---|---|---|
| Seleção do backend | `transports/noise/src/protocol.rs:197-208` delega `resolve_cipher` ao `snow::resolvers::RingResolver` em alvos nativos. P41 identifica a suite Noise XX/SHA256/ChaChaPoly como selecionada no perfil. | O caminho nativo desta suite chega ao resolver Ring; WASM usa outro resolver. |
| Snow e a chave AEAD | `snow 0.10.0/src/resolvers/ring.rs:146-166` armazena `aead::LessSafeKey`; `CipherChaChaPoly::set` constrói uma nova chave e atribui o valor a `self.key`. | O estado da cifra é substituído quando Snow instala uma chave. O código visto não chama uma rotina de limpeza antes da substituição. |
| Invólucro Ring | `ring 0.17.14/src/aead/less_safe_key.rs:23-27` declara `LessSafeKey { inner: KeyInner, algorithm }` com `derive(Clone)`. `aead.rs:121-125` também deriva `Clone` para `KeyInner`. | A API e a enumeração permitem clonagem; isso não prova que o caminho analisado efetivamente clone a chave. |
| Chave ChaCha | `aead/chacha20_poly1305/mod.rs:42-48` envolve `chacha::Key`; `aead/chacha.rs:40-49` deriva `Clone` e guarda o material em `words: [u32; KEY_LEN / 4]`. | Nos tipos examinados, a chave é representada por um array ordinário de palavras. |
| Limpeza explícita | Busca e leitura dos tipos selecionados em `ring/src/aead` não encontraram `impl Drop`, `zeroize` ou chamada de limpeza para `LessSafeKey`, `KeyInner` e a chave ChaCha. | A fonte Rust revisada não mostra apagamento explícito desses valores no descarte/substituição. Isso não demonstra conteúdo recuperável na memória nem cobre rotinas fora deste caminho. |

## Risco e classificação

P43 amplia P42: além dos arrays de segredo e material HKDF sob controle do Snow, a fonte Ring examinada representa a chave ChaChaPoly em um objeto clonável apoiado por array e não mostra limpeza explícita por `Drop` ou chamada de zeroização. A substituição de chave no resolver não acrescenta uma rotina de limpeza explícita.

Classificação: lacuna de higiene de segredo para revisão especializada. A evidência estática não demonstra vazamento, recuperação de memória, exploração ou violação de uma garantia declarada pelo Ring; não é vulnerabilidade confirmada nem veto isolado. Cópias transitórias, comportamento do backend nativo, efeitos de otimização e demais plataformas estão fora do escopo.

## Escopo, interfaces e decisão

- Nenhum código, manifest, dependência, API, interface ou configuração Ideal Mesh foi alterado.
- Sem mudança de arquitetura; ADRs, snapshots, SVG e atlas permanecem inalterados.
- Não executados: build, teste, handshake, fuzzing, inspeção de binário ou medição/recuperação de memória.
- Revisão humana ainda deve decidir que garantia de limpeza é necessária para chaves em memória e examinar a implementação completa por plataforma.

P43 não atribui nota, não aprova nem veta definitivamente rust-libp2p e não aprova adoção. A matriz permanece N/D; o gate A00 continua PENDENTE.
