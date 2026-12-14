# A00 P324 — cruzamento das declarações Cargo com as arestas resolvidas

Data: 14/12/2026. **Análise estática do código local e da metadata P321 para Linux x86_64 GNU; nenhum candidato Cargo foi executado e nenhum teste/build/runtime foi executado.**

## Objetivo e base

- **Objetivo:** estabelecer uma regra de associação entre cada declaração de dependência em `packages[].dependencies[]` e sua aresta resolvida em `resolve.nodes[].deps[]`, preservando Package IDs, kinds, target e atributos de feature.
- **Código local:** `tools/mesh-architecture/src/sbom.rs` e `tools/mesh-architecture/src/dependency_atlas.rs`.
- **Metadata:** Freenet P292, P321, pin `v0.2.177`; `metadata-target.json`, SHA-256 `F8E962C06644423327DB0019AB651DE78BF0C311B85C5187C10EF93D946706CD`, recalculado e igual ao P321.
- **Escopo dos números:** grafo `resolve` inteiro do metadata filtrado para Linux (571 pacotes/nós), não apenas a árvore selecionada de 1.686 pares+kind de P321.

## Estrutura observada e limites de chaves simples

Cargo expõe duas camadas úteis, mas com campos diferentes:

- `resolve.nodes[].deps[].pkg` é o Package ID de destino; `dep_kinds[]` conserva `kind` e `target`. No grafo medido, `kind: null` representa o kind normal.
- `packages[].dependencies[]` conserva `req`, `source`, `kind`, `target`, `optional`, `uses_default_features`, `features` e `rename`; não contém o Package ID resolvido de destino.
- O `name` em `resolve.nodes[].deps[]` pode ser o nome do alvo Rust da dependência, diferente do nome do pacote Cargo.

| Medida no metadata Linux | Resultado |
|---|---:|
| Pacotes / nós `resolve` | 571 / 571 |
| Registros `dep_kinds` | 1.856 |
| Chaves distintas `(from Package ID, to Package ID, kind, target)` | 1.856 |
| Correspondências exatas usando `rename` ou `name` normalizado para `_` contra `resolve.nodes[].deps[].name` | 1.854 |
| Falhas dessa chave de nome | 2 |
| Correspondências únicas por nome/source do pacote de destino + kind + target | 1.842 |
| Correspondências múltiplas sem filtrar `req` | 14 |
| Correspondências ausentes usando a identidade do pacote de destino | 0 |

Os dois casos que escapam à chave de nome são `prettytable-rs@0.10.0` (alvo lib `prettytable`) e `utf-8@0.7.6` (alvo lib `utf8`). `rename` é `null` nos registros; a string de `resolve` não é uma chave universal para o nome do pacote Cargo.

As 14 correspondências múltiplas sem considerar a versão requerida se agrupam assim:

| Pacotes resolvidos observados | Requisitos de origem concorrentes |
|---|---|
| `rand@0.9.4`, `rand@0.10.1` | `^0.9`, `^0.10` |
| `glam@0.30.10`, `glam@0.31.1`, `glam@0.32.1`, `glam@0.33.2` | `^0.30`, `^0.31`, `^0.32`, `^0.33` |
| `embedded-io@0.4.0`, `0.6.1` | `^0.4`, `^0.6` |
| `indexmap@1.9.3`, `2.14.0` | `^1.8`, `^2.0` |
| `jiff@0.2.35`, `1.0.3` | `^0.2.0`, `^1.0.0` |
| `schemars@0.9.0`, `1.2.1` | `^0.8.16`, `^0.9.0`, `^1.0.2` |

Isso mostra que nome/source/kind/target identificam candidatos, mas não selecionam necessariamente uma declaração. O `req` precisa ser avaliado com semântica compatível com Cargo; P324 não implementou um parser parcial nem assume que a ordem da metadata resolva o empate. O manifest de `tools/mesh-architecture` lista somente `serde_json` e `sha2`; avaliar uma dependência direta para semver exigirá análise própria. P324 não seleciona um crate nem propõe parser parcial.

## Caso P323

Para `freenet-stdlib@0.12.2 → serde_with@3.25.0`, o objeto resolvido contém um Package ID de destino e dois `dep_kinds`: normal com target `null` e normal com `cfg(any(unix, windows))`. O pacote de origem contém duas declarações correspondentes: a global pede `macros, alloc` e desativa default features; a condicionada habilita default features. A projeção em arestas não pode substituir esses registros de declaração.

## Contrato recomendado para o crosswalk

1. Usar Package IDs completos como identidade; tratá-los como strings opacas. Manter a relação resolvida `(from ID, to ID, kind, target)` separada dos registros de declaração.
2. Para cada declaração, localizar pacotes candidatos pelo nome/source do pacote de destino, kind e target; avaliar `req` com semântica de versões do Cargo para identificar o Package ID de destino. Exigir exatamente um destino por declaração selecionada; preservar todas as declarações que convergem para o mesmo destino/kind/target.
3. Usar `resolve.nodes[].deps[].name` apenas como dado auxiliar. As duas exceções por alvo lib mostram que ele não deve ser a chave primária do pacote.
4. Preservar todas as declarações que apontam ao mesmo destino/kind/target, incluindo `features`, `uses_default_features`, `optional`, `req` e target original. Se duas linhas ativas têm pedidos diferentes, ambas continuam no sidecar; a aresta CycloneDX é a união deduplicada dos destinos.
5. Interromper com erro descritivo quando uma declaração selecionada tiver zero ou mais de um Package ID de destino compatível, ou quando uma aresta resolvida não tiver nenhuma declaração correspondente. Não tratar várias declarações correspondentes ao mesmo destino como ambiguidade.
6. Só projetar Package IDs em `bom-ref` depois de confirmar cobertura dos componentes e ausência de colisão no PURL; conservar Package IDs no sidecar para auditoria.

Antes da implementação, o teste de aceitação do crosswalk deverá provar: cada aresta resolvida tem ao menos uma declaração correspondente; cada declaração selecionada se liga a um único destino; os dois casos `serde_with` de P323 permanecem distintos; os dois aliases acima ligam ao Package ID certo; os 14 grupos de requisitos de versão não geram destinos ambíguos; e declarações múltiplas do mesmo destino continuam preservadas. O comportamento deve ser coberto por fixtures sintéticas positivas e negativas e, quando Gate A00 permitir execução, pelo pin real. Esses testes ainda não foram implementados ou executados.

## Limites e próximo passo

A contagem de 1.856 é do metadata de workspace inteiro filtrado para Linux; ela não substitui a seleção P292, a árvore combinada nem o grafo exato de unidades compiladas. O comando atual em `sbom.rs` ainda limita a árvore a uma raiz e `normal,build`, sem dev, target/cfg nas arestas ou features resolvidas por Package ID. P324 define o requisito de crosswalk, não fecha CLI, serialização integral do sidecar nem compatibilidade de schema CycloneDX. O próximo trabalho documental é consolidar o schema determinístico e o fluxo de atlas; código segue antes do Gate A00 bloqueado. Sem nova dependência, mudança de arquitetura, snapshot ou ADR.


## Atualização P325 — contrato de sidecar

P325 propõe a separação de edges resolvidas, declarações, Package IDs, BOM refs e seleção/hash do perfil. O crosswalk P324 permanece requisito: cada declaração ativa deve mapear a um destino único, mantendo todas as declarações convergentes. P325 não resolve ainda a origem de features workspace nem escolhe parser semver; nenhuma implementação foi iniciada.
