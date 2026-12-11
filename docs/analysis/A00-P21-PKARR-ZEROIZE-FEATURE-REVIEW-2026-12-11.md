# A00 P21 — feature efetiva `zeroize` no PKARR

Data: 11/12/2026

Estado: leitura estática da árvore de features do crate publicado; sem nota, adoção ou mudança arquitetural. Gate A00 pendente.

## Escopo e fontes

Follow-up à revisão de armazenamento de chave P20 para determinar se `ed25519-dalek` recebe a feature `zeroize` na configuração ampla do PKARR. Release PKARR `v9.0.0`, commit `345230027f17b94a322df385d8ce7b3dac294de3`; pacote `pkarr 9.0.0`; lockfile fixa `ed25519-dalek 3.0.0` e `mainline 8.0.1`.

Foram consultados o `.crate` publicado de PKARR, seu manifest e lockfile, o manifest do workspace e os manifests de `relay` e `bindings/js` no SHA fixado. O `.crate` foi extraído em diretório temporário. Nenhum arquivo upstream foi copiado para o Ideal Mesh.

## Verificação

Comando executado sobre o manifest do `.crate` extraído:

```text
cargo tree --locked --manifest-path <temp>\pkarr-9.0.0\Cargo.toml --no-default-features --features full -e features -i ed25519-dalek
```

Resultado relevante: `ed25519-dalek v3.0.0`, alcançado por `pkarr v9.0.0` e `mainline v8.0.1`. As features da dependência exibidas foram `alloc`, `pkcs8` e `signature`; não apareceu `zeroize`. No PKARR, a feature TLS ativa os caminhos `alloc` e `pkcs8`; `signature` decorre de `alloc`. A saída mostrou que `full` também ativa o conjunto de cliente, DHT, endpoints, relays, TLS e `lmdb-cache` do pacote.

Portanto, para a configuração `full` do pacote PKARR publicado, `zeroize` não está habilitada apesar de ser feature padrão na documentação do `ed25519-dalek`: as dependências diretas do PKARR e Mainline desativam features padrão. Como o `Drop` de `SigningKey` está condicionado a `zeroize`, não se deve inferir limpeza por esse caminho nessa configuração.

## Limite de escopo do workspace

O root fixado declara os membros `pkarr`, `relay` e `bindings/js`. O manifest do relay solicita PKARR com `dht` e `lmdb-cache`; o binding JS solicita PKARR com `relays`. Nenhum dos dois declara `ed25519-dalek` diretamente. A árvore `full` do pacote contém esses recursos PKARR e fornece evidência forte para a resolução normal do pacote nesse perfil.

Não foi executado `cargo tree --workspace` em um checkout do workspace com todos os membros, targets e dependências de desenvolvimento. Assim, esta rodada não afirma uma resolução Cargo exaustiva de toda combinação de membros/targets, nem cobre recursos ativados por outros consumidores do crate. A prova direta é limitada ao artefato e comando acima.

## Relação com o Ideal Mesh

| Questão | Evidência | Situação Ideal Mesh |
|---|---|---|
| Limpeza da chave dentro do perfil PKARR `full` | `zeroize` ausente na árvore efetiva do pacote publicado | Não presumir limpeza de segredo em memória |
| Unificação em todo o workspace PKARR | Membros e features de PKARR inspecionados; sem árvore de workspace completa | Não generalizar além do perfil consultado |
| Requisito de chave do Ideal Mesh | API também expõe bytes e permite clonar `Keypair` (P20) | Política própria de segredo, cópias e persistência continua necessária |

Sem nota, adoção ou mudança de arquitetura; matriz permanece N/D.

## Limites de execução

Foi executado apenas `cargo tree` para resolução e exibição de metadados/features. Cargo consultou o índice e o cache de dependências necessários à resolução. Não houve compilação, teste, benchmark nem execução de binário. Isto não é auditoria criptográfica nem demonstra o tratamento de cópias transitórias, alocadores, dumps de processo ou memória do sistema operacional.
