# A00 P20 — armazenamento local da chave PKARR

Data: 11/12/2026
Estado: leitura estática parcial de chave/arquivo e manifests; sem nota, adoção ou mudança arquitetural. Gate A00 pendente.

## Escopo

Revisão complementar ao P19 da chave Ed25519 usada para assinar registros e, quando habilitada, autenticar o endpoint TLS. Commit PKARR: `345230027f17b94a322df385d8ce7b3dac294de3`. Fontes: [implementação de `Keypair`](https://github.com/Pubky/pkarr/blob/345230027f17b94a322df385d8ce7b3dac294de3/pkarr/src/types/keys.rs), [manifest PKARR](https://github.com/Pubky/pkarr/blob/345230027f17b94a322df385d8ce7b3dac294de3/pkarr/Cargo.toml), [manifest Mainline publicado](https://static.crates.io/crates/mainline/mainline-8.0.1.crate), [lockfile fixado](https://github.com/Pubky/pkarr/blob/345230027f17b94a322df385d8ce7b3dac294de3/Cargo.lock) e [análise P19](A00-P19-PKARR-TLS-ENDPOINT-AUTH-REVIEW-2026-12-11.md).

## Evidência

### Segredo em arquivo

- `Keypair::secret_key()` devolve os 32 bytes do segredo; `Keypair::from_secret_key()` cria uma chave de assinatura a partir deles. O tipo de `Keypair` deriva `Clone`, então cópias adicionais em memória são permitidas.
- `from_secret_key_file()` lê o arquivo como texto, remove whitespace e interpreta hexadecimal, exigindo ao final 32 bytes. `write_secret_key_file()` serializa o segredo em hexadecimal e usa `std::fs::write`, que sobrescreve o destino existente.
- O helper não cifra o segredo nem oferece formato com senha/keystore. Em Unix, chama `set_permissions(0o600)` depois de gravar; não há setter ACL específico para Windows nesse caminho. Isso mostra a política da biblioteca, não prova que as ACLs herdadas de um destino Windows sejam fracas. A chamada também não descreve gravação atômica ou criação com modo restrito desde a abertura; o risco efetivo depende do diretório e do sistema de arquivos.
- A API de arquivo é desativada em `wasm_browser`; a persistência em outros alvos fica por conta do aplicativo.

[Métodos e permissões](https://github.com/Pubky/pkarr/blob/345230027f17b94a322df385d8ce7b3dac294de3/pkarr/src/types/keys.rs#L12-L103)

### Zeroização em memória

No PKARR, `ed25519-dalek = { version = "3", default-features = false }`; o lockfile do commit resolve `ed25519-dalek 3.0.0`. O artefato `mainline 8.0.1` usado nesse lock também declara a dependência `ed25519-dalek` com `default-features = false`. Na release 3.0.0, a documentação do crate descreve `zeroize` como feature padrão, e a implementação de `SigningKey::Drop` é condicionada a essa feature. Os manifests diretos consultados não ativam `zeroize` explicitamente. [Manifest PKARR](https://github.com/Pubky/pkarr/blob/345230027f17b94a322df385d8ce7b3dac294de3/pkarr/Cargo.toml#L17-L22), [feature set do Mainline](https://static.crates.io/crates/mainline/mainline-8.0.1.crate), [features do ed25519-dalek 3.0.0](https://docs.rs/crate/ed25519-dalek/3.0.0/features), [Drop condicionado à feature](https://docs.rs/crate/ed25519-dalek/3.0.0/source/src/signing.rs)

Não executei `cargo tree -e features`; portanto, ativação efetiva por unificação de features no workspace não é afirmada. A exposição de bytes pela API, o `Clone` de `Keypair` e a ausência de ativação explícita nos manifests revistos significam que zeroização efetiva não está demonstrada por esta leitura. Também não foi feita análise de cópias transitórias, alocadores, dumps de processo ou memória do SO.

### Testes-fonte

Os testes visíveis em `keys.rs` cobrem roundtrip de gravação/leitura, chave hex inválida e comprimento inválido. Não verificam conteúdo em repouso, permissões Unix/ACL Windows, escrita interrompida, sobrescrita, redaction nem limpeza de memória. Foram inspecionados sem execução. [Testes de arquivo](https://github.com/Pubky/pkarr/blob/345230027f17b94a322df385d8ce7b3dac294de3/pkarr/src/types/keys.rs#L571-L613)

## Relação com o Ideal Mesh

| Requisito | Evidência nesta rodada | Situação Ideal Mesh |
|---|---|---|
| Proteção local em repouso | Arquivo hexadecimal sem criptografia; `0600` somente em Unix | Exige decisão por SO/keystore e avaliação do caminho de criação |
| Segredo fora de logs | `secret_key()` expõe os bytes ao chamador; não foi encontrada emissão de log nesse helper | Requer redaction e revisão dos chamadores |
| Separação de papéis | A mesma `Keypair` pode assinar o registro e servir como chave RPK TLS (P19) | Separação de identidade de rede, conteúdo e finanças continua necessária |
| Rotação, revogação e recuperação | Sem fluxo encontrado nos caminhos examinados | N/D |
| Limpeza em memória | A feature `zeroize` é condicional; ativação efetiva do grafo não conferida | N/D, não presumir limpeza |

Esta evidência não conclui que PKARR seja inseguro: descreve a superfície e a responsabilidade entregue ao consumidor. Para o Ideal Mesh, persistência segura, papéis de chave, política de backup/rotação/revogação e comprovação da configuração de zeroização continuam decisões próprias, sem uma escolha de keystore nesta etapa.

## Conclusão e limites

P20 identifica uma API simples de arquivo cujo conteúdo é o segredo em hexadecimal. Unix recebe `0600` depois da gravação; para Windows, a API não define ACL. O ciclo operacional e as políticas de chaves continuam sob controle do consumidor. Nenhuma nota foi atribuída; não houve adoção nem alteração de código.

Somente documentação e índices A00 foram alterados. Não houve `cargo tree`, build, teste, benchmark ou execução de binário. A inspeção do arquivo `.crate` Mainline serviu para ler o manifest; não foi adicionado ao projeto. Isto não é auditoria criptográfica nem parecer de segurança. Gate A00 permanece pendente.
