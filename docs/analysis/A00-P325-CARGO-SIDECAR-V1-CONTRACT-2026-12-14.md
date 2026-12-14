# A00 P325 — contrato proposto do sidecar Cargo v1

Data: 14/12/2026. **Proposta documental de formato e invariantes; nenhum código, JSON Schema executável, build, teste ou runtime foi adicionado/executado.**

## Objetivo e base

P325 consolida os requisitos P315, P318, P319 e P321–P324 num contrato versionado de sidecar para inventário Cargo por workspace. O artefato guarda a seleção pedida, o grafo resolvido, features por Package ID, a proveniência das declarações e os vínculos com cada BOM CycloneDX.

A ferramenta atual em sbom.rs gera um BOM de uma raiz, normal/build, sem seleção workspace/exclusões/dev ou arestas tipadas. dependency_atlas.rs ingere três SBOMs fixos e não consome sidecar. Portanto, este contrato não descreve a saída atual e não autoriza afirmar que o coletor já cumpre o formato.

## Estrutura proposta

O sidecar contém cinco áreas: identificador/schema, seleção reproduzível, BOMs ligados à raiz, catálogo de Package IDs e arestas com declarações preservadas. Exemplo esquemático:

    {
      "schema": "ideal-mesh.cargo-sidecar",
      "schema_version": 1,
      "selection": {
        "profile_id": "freenet-p292-test-workspace-linux-x86_64",
        "upstream_commit": "<commit completo>",
        "manifest": "Cargo.toml",
        "cargo_version": "1.95.0",
        "rustc_version": "<rustc -vV>",
        "build_host": "x86_64-unknown-linux-gnu",
        "target": "x86_64-unknown-linux-gnu",
        "target_cfg": ["<cfg efetivo e ordenado>"],
        "rustflags_sha256": "<sha256 ou null>",
        "cargo_config_sha256": ["<hashes em ordem de precedência>"],
        "cargo_lock_sha256_lf": "<sha256>",
        "roots": ["<Cargo Package ID>"],
        "exclusions": ["freenet-ping-types"],
        "edge_kinds": ["normal", "build", "dev"],
        "no_default_features": true,
        "requested_features": ["trace", "websocket", "redb", "wasmtime-backend", "testing", "freenet/quic-panic-injection", "freenet/test-network"],
        "nextest_filters": ["<filtros da suite; metadado, não filtro do grafo>"]
      },
      "boms": [
        {
          "root_package_id": "<Cargo Package ID>",
          "bom_ref": "pkg:cargo/freenet@0.2.177",
          "sha256": "<hash dos bytes exatos do BOM>",
          "component_package_ids": ["<Cargo Package ID>"]
        }
      ],
      "packages": [
        {
          "package_id": "<Cargo Package ID opaco>",
          "bom_ref": "pkg:cargo/serde_with@3.25.0",
          "feature_observations": [
            {"source": "cargo tree", "scope": "<selection.profile_id>", "features": ["<observadas>"]},
            {"source": "cargo metadata resolve.nodes[].features", "scope": "<workspace metadata bruto>", "features": ["<observadas>"]}
          ]
        }
      ],
      "edges": [
        {
          "from_package_id": "<Cargo Package ID>",
          "to_package_id": "<Cargo Package ID>",
          "kind": "normal",
          "target": null,
          "declarations": [
            {
              "req": "^3",
              "optional": false,
              "uses_default_features": false,
              "features": ["alloc", "macros"],
              "rename": null,
              "active_for_target": true
            }
          ]
        }
      ]
    }

Os valores entre sinais <...> são placeholders; o exemplo não é um sidecar gerado. Para P292, a seleção inclui também as features de pacote pedidas na linha de comando e a seleção completa do workspace. nextest_filters registra o filtro de teste, mas nunca reduz o grafo Cargo.

## Semântica dos campos

- **Seleção:** upstream_commit, manifest relativo, versões Cargo/rustc, host, triple alvo, cfg efetivo ordenado, hash de rustflags e configurações Cargo, hash LF de Cargo.lock, roots, exclusões, kinds e flags/features pedidas. O cfg gravado precisa incluir os valores usados pelo avaliador, inclusive cfg customizado. Hashes identificam entradas, mas não substituem valores necessários à avaliação; se cfg efetivo não puder ser determinado, falha fechada.
- **BOMs:** um item por root real da seleção. component_package_ids identifica a closure efetivamente emitida naquele BOM; sha256 usa os bytes exatos do arquivo. Caminhos absolutos da máquina não entram no formato.
- **Packages:** package_id conserva a string opaca de Cargo; bom_ref aponta para CycloneDX. `feature_observations` identifica ferramenta, seleção/escopo e lista observada. Não há campo genérico `resolved_features` enquanto não existir evidência de que a fonte representa as unidades pretendidas. Colisão entre Package IDs e PURL interrompe a geração.
- **Edges:** uma linha por (from Package ID, to Package ID, kind, target). Kind é normalizado para normal, build ou dev; target mantém a expressão original, com null para declaração sem predicate. A linha entra no perfil alvo apenas se ao menos uma declaração correspondente estiver ativa.
- **Declarations:** array que preserva multiplicidade para cada edge, contendo req, optional, uses_default_features, features, rename e active_for_target. Em P323, as duas declarações serde_with continuam separadas porque os pedidos de features diferem.
- **Identidade:** referências entre sidecar e BOM usam Package IDs e bom_ref; nunca reconstroem Package ID a partir de name@version. bom_ref deve resolver para exatamente um componente.

## Determinismo e hashes

1. Arrays de roots, exclusions, kinds, features, Package IDs e edges têm ordem definida por bytes UTF-8; strings de Package ID não são normalizadas.
2. Edges ordenam por from_package_id, to_package_id, kind e target. Dentro de edge, declarações ordenam por tupla canônica de campos; duplicatas idênticas continuam repetidas, sem depender da ordem de leitura do Cargo.
3. Serialização UTF-8, ordem de propriedades fixada pelo schema e newline final LF. A política deve ser testada com geração repetida.
4. Cada BOM guarda SHA-256 de seus bytes finais. O hash do sidecar fica no recibo, nunca dentro do próprio sidecar. O recibo associa commit, snapshot, alvo, relatório e hash do sidecar sem autorreferência.
5. O hash de Cargo.lock segue a política LF já usada no gerador legado e declarada em propriedades do SBOM.

## Invariantes do validador e do atlas

- IDs dos packages são únicos; cada bom_ref aponta para um componente único e colisões de PURL falham.
- Roots e endpoints de edge pertencem ao conjunto de Package IDs; cada edge contém ao menos uma declaração ativa para o target.
- Cada declaração selecionada se associa a um único Package ID de destino conforme o crosswalk P324; várias declarações do mesmo edge são mantidas. Zero ou destino ambíguo interrompe a saída.
- Para cada BOM, a closure indicada por component_package_ids coincide com a alcançabilidade a partir de root_package_id no grafo selecionado.
- Projetando edges da closure para bom_ref e removendo duplicatas de destino, a união deve ser exatamente o dependsOn CycloneDX. Kinds e target permanecem no sidecar, mesmo quando CycloneDX os agrega.
- Toda referência BOM do sidecar existe no BOM ligado; nenhum componente/dependency CycloneDX fica fora do crosswalk.
- O atlas lê uma lista variável de BOMs e sidecars, associa-os por hash e profile ID e rejeita mistura de seleção, target ou commit. Os comandos P217/P218 continuam compatíveis até uma migração aprovada.

## Pendências antes de implementar

1. Definir observações de feature por ferramenta e preservar os seus escopos; não exigir que os vetores `cargo metadata` e `cargo tree` coincidam. P336 reproduz 25/534 pacotes comuns com diferenças (45 nomes extras no metadata), no workspace `resolver = "2"`. O RFC 2957 explica que `resolve.nodes[].features` mantém o resolver original e que o formato não representa seleção de packages/kinds/host-target; P336, portanto, retira o nome genérico `resolved_features` do contrato proposto. A origem individual de `time/serde-well-known` (P332) e `rustc-demangle/std` (P333) permanece sem prova e não deve ser inferida de edges listadas. Se o consumidor exigir features das unidades realmente compiladas/testadas, avaliar unit graph/recibo efetivo antes de fixar o campo. [P326](A00-P326-CARGO-TREE-RESOLVED-FEATURE-RECONCILIATION-2026-12-14.md) · [P332](A00-P332-CARGO-TIME-WEAK-FEATURE-SOURCE-RECHECK-2026-12-14.md) · [P333](A00-P333-CARGO-RUSTC-DEMANGLE-WEAK-FEATURE-RECHECK-2026-12-14.md) · [P335](A00-P335-CARGO-METADATA-INACTIVE-OPTIONAL-EDGE-RECONCILIATION-2026-12-14.md) · [P336](A00-P336-CARGO-METADATA-FEATURE-OBSERVATION-SCOPE-2026-12-14.md).
2. Escolher e revisar como avaliar version requirements com semântica Cargo. mesh-architecture ainda não declara uma dependência semver direta; qualquer crate novo requer análise de licença, manutenção e superfície. Não escrever parser parcial.
3. Capturar cfg/rustflags customizados sem aceitar ambiente divergente ou valores não reproduzíveis; repetir crosswalk e cfg em cada alvo.
4. Definir CLI multi-root, nomes determinísticos dos arquivos, migração do atlas e JSON Schema formal; validar o BOM contra CycloneDX 1.6.
5. Adicionar fixtures/testes positivos e negativos e compatibilidade legada só depois de Gate A00 permitir implementação. Nenhum teste foi criado ou executado nesta etapa.

## Escopo e limites

P325 define uma proposta de contrato, não decisão normativa, implementação, SBOM ou relatório de execução. Não muda arquitetura de produto, ADR, dependências ou snapshots. P35 permanece sem host Linux nativo aceito; Gate A00 segue pendente.

## Adendo P336 — semântica de features

P336 substitui a sugestão de `resolved_features` do exemplo P325 por `feature_observations` com ferramenta e escopo explícitos. `cargo metadata` e `cargo tree` continuam registros distintos; nenhum dos dois é chamado de vetor exato de unidade compilada neste contrato. [P336](A00-P336-CARGO-METADATA-FEATURE-OBSERVATION-SCOPE-2026-12-14.md).


## Adendo P337 — observação por unidade

P337 emite o unit graph sob a seleção Cargo de teste P292 sem compilar. A união das features por Package ID coincide com cargo tree, mas 16 packages têm mais de um vetor entre unidades. Se essa fonte entrar no sidecar, preservar registros por unidade e nomeá-la cargo_unit_graph, com versão/hash da ferramenta, invocação, alvo, schema e hash do arquivo. É um plano Cargo, não prova de compilação ou execução Nextest. O workflow Nextest também aplica filtros que o comando de coleta não reproduziu. [P337](A00-P337-CARGO-TEST-UNIT-GRAPH-FEATURE-OBSERVATION-2026-12-14.md).

## Adendo P339 — filtros e coleta Nextest

P339 confirma pela fonte Nextest 0.9.152 que filtros escolhem testes listados/executados depois da seleção de build Cargo; eles não reduzem o unit graph definido por packages, alvos e features. Embora Nextest encaminhe `--unit-graph`, sua etapa de build interpreta stdout como mensagens Cargo para compor a lista de binários; a compatibilidade com o JSON standalone do unit graph não está demonstrada. Não usar esse caminho como coletor. [P339](A00-P339-NEXTEST-FILTER-UNIT-GRAPH-SCOPE-2026-12-14.md).
