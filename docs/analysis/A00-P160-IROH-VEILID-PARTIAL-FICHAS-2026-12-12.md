# A00 P160 — fichas parciais de Iroh e Veilid

Data: 12/12/2026.

## Objetivo e escopo

Consolidar nas fichas obrigatórias as evidências já reunidas para Iroh e Veilid, ambos candidatos P0 no inventário. A ficha não amplia a revisão de código: resume os commits e limites documentados em P9–P13 e explicita o que permanece desconhecido.

## Evidências incorporadas

| Candidato | Pin consolidado | Evidência existente | Limites principais |
|---|---|---|---|
| Iroh | `v1.6.0`, `9432590936f1bb9b7ad6d3933d5584c0da1478fd` | Papel de endpoint/transporte e lockfile (P10); ciclo de chave/handshake e autorização da aplicação (P11); lista de licenças dos pacotes `iroh`/`iroh-relay` (P9). | Persistência/ACL do consumidor, notices e headers por arquivo, limites de recursos, telemetria/updates, `unsafe`/FFI, testes e interop. |
| Veilid | `v0.5.8`, `759da70be95497cfaa2e0bb8c122b16c8cac449e` | Papel e grafo de dependências (P10); identidade, armazenamento e mensagem de erro com segredo (P11); assinatura de `NodeInfo`/envelope e exceção de bootstrap (P12); amostra de arquivos do pacote (P9). | Consumidores do erro, política de bootstrap/deployment, fallback por plataforma, autorização de aplicação, licenças completas, `unsafe`/FFI, testes e interop. |

As novas [fichas de Iroh](../audit/FICHA-IROH.md) e [Veilid](../audit/FICHA-VEILID.md) preservam cada pin, resumem evidência favorável e riscos, e marcam lacunas como pendentes. Nenhum resultado de execução foi acrescentado.

## Resultado e decisão

As duas fichas continuam parciais. Nenhum critério recebeu nota; a matriz permanece N/D, a revisão humana falta e o gate A00 continua PENDENTE. Não foi escolhida dependência nem alterada arquitetura.

## Verificação e limites

Leitura das fichas, fontes e relatórios locais P9–P13 no repositório. Nenhum build, teste, benchmark, binário, pacote, deployment ou rede foi executado. As conclusões aplicam-se somente aos commits fixados e não são atualização de release.

## Fontes

- [P9 — arquivos de licença nos pacotes](A00-P9-PACKAGED-LICENSE-REVIEW-2026-12-11.md)
- [P10 — intake estático Iroh/Veilid](A00-P10-IROH-VEILID-STATIC-INTAKE-2026-12-11.md)
- [P11 — identidade e chaves](A00-P11-IDENTITY-KEYS-REVIEW-2026-12-11.md)
- [P12 — autenticação e bootstrap Veilid](A00-P12-VEILID-PEER-AUTH-BOOTSTRAP-2026-12-11.md)
- [P13 — mapa dos requisitos de identidade](A00-P13-IDENTITY-AUTH-REQUIREMENTS-MAP-2026-12-11.md)
