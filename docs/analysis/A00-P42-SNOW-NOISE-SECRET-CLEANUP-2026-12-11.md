# A00 P42 — limpeza de segredos no Snow do perfil Noise

Data: 11/12/2026.

## Objetivo, escopo e aceite

Objetivo: seguir os buffers Noise identificados em P41 para dentro de Snow 0.10.0 e determinar se o perfil P25 ativa mecanismos explícitos de zeroização para resultados DH, chaining keys e cópias temporárias de chaves.

Escopo: leitura estática do checkout rust-libp2p no commit `2fed78f074af91e0c7440eedd08b8f898ad4a3fe`, do manifest do transporte Noise e da fonte registry `snow 0.10.0` fixada no perfil P25 Linux x86_64 `--no-default-features --features noise,quic`. Nenhum build, teste, handshake, binário ou exame de memória foi executado.

Aceite: verificar as features efetivamente declaradas pelo transporte, localizar buffers e operações de limpeza visíveis no Snow, separar arrays sob controle do Snow de segredos geridos pelo backend Ring e classificar a evidência como lacuna estática, sem alegar exploração.

## Evidências de configuração e código

| Área | Evidência | Conclusão limitada |
|---|---|---|
| Feature Cargo | `transports/noise/Cargo.toml` seleciona Snow 0.10 com `features = ["ring-resolver"]` e `default-features = false` no alvo nativo. `snow 0.10.0/Cargo.toml` lista `ring-resolver` como dependência de Ring + `std`; sua tabela de features não declara `zeroize`. | O perfil não ativa uma feature de zeroização do Snow, e esta versão não oferece uma feature com esse nome no manifest examinado. |
| Varredura das fontes Snow | Busca nominal em `snow 0.10.0/src` e `Cargo.toml` não encontrou chamadas, tipos ou dependência `zeroize`. | Resultado da busca restrito às fontes/manifest fixados; não equivale a prova de comportamento do código compilado ou do backend Ring. |
| Saída DH | `handshakestate.rs:165-177` cria `dh_out: [u8; MAXDHLEN]`, preenche pelo resolver e retorna o array. O processamento do token em `handshakestate.rs:270-272` passa `dh_out` a `symmetricstate.mix_key`. | O buffer de resultado DH mantido pelo Snow não recebe zeroização explícita nos trechos de produção lidos. Em P41, a implementação libp2p também cria `ss: [u8; 32]` e copia para esse buffer sem limpeza explícita (`transports/noise/src/protocol.rs:270-278`). |
| Chaining key e HKDF | `symmetricstate.rs:12-27` guarda `ck` e `h` como arrays ordinários em `SymmetricStateData`. `mix_key` e `mix_key_and_hash` criam arrays `hkdf_output` e `cipher_key`, copiam resultados ao estado/backend e não chamam `zeroize` (`symmetricstate.rs:46-94`). `split` também forma arrays de saída e `cipher_keys` (`symmetricstate.rs:132-141`). | Há material derivado secreto em estado e temporários sem limpeza explícita no código Snow revisado. O ciclo de vida e os segredos internos do objeto `Cipher` Ring não foram inferidos a partir destes arrays. |
| Estado de cifra | `cipherstate.rs:10-31` mantém `Box<dyn Cipher>` e o repassa a `set`; não há implementação `Drop` ou chamada `zeroize` nesse tipo. | A implementação/Drop do `LessSafeKey` de Ring é uma fronteira separada e continua sem revisão; não afirmar que a chave interna do backend persiste nem que é apagada. |

## Risco e classificação

P42 confirma uma lacuna de limpeza explícita nos buffers sob controle de Snow 0.10.0 neste perfil: o resultado DH, o `ck` e temporários do HKDF/cipher são arrays simples e a fonte lida não os zera. Isso amplia P41, que havia localizado somente o array temporário `ss` no adaptador libp2p.

A evidência não mostra que um atacante possa recuperar memória, nem determina como o compilador ou o backend Ring tratam cópias internas. Classificação: questão de higiene de segredo para revisão especializada, não vulnerabilidade confirmada e não decisão de veto isolada. O gate exige que a questão seja resolvida antes de aceitar uso real da biblioteca para o perfil privado.

## Escopo, interfaces e decisão

- Nenhum código, manifest, dependência, API, interface ou configuração Ideal Mesh foi alterado.
- Sem mudança de arquitetura; ADRs, snapshots, SVG e atlas permanecem inalterados.
- Não executados: build, teste, handshake, fuzzing, inspeção de binário ou medição de memória.
- Permanecem pendentes: revisão humana dos buffers e da estratégia de limpeza, inspeção do backend Ring e testes negativos/segurança do handshake.

P42 não atribui nota, não aprova nem veta definitivamente Snow e não aprova adoção. A matriz permanece N/D; o gate A00 continua PENDENTE.
