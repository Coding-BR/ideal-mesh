# Registro de mudança — caminhos de divergência de dependências

Data: 13/12/2026. Etapa: A00, análise estática.

P227 acrescenta rotas mínimas de exemplo para 21 purls/perfis de sete famílias, derivadas das arestas direcionadas P225, e compara a relação direta/transitiva com os manifests nos três commits já fixados. Foram registrados 11 purls diretos na raiz, dez transitivos e distância máxima de cinco arestas. A conferência encontrou todas as arestas das rotas no CSV P225.

O relatório esclarece que a declaração Freenet `curve25519-dalek = 5.0.0` é de desenvolvimento; a versão `5.1.0` no grafo normal/build entra por `x25519-dalek`, enquanto `4.1.3` é dependência direta runtime pelo alias `curve25519-dalek-v4`. Também registra que Tokio no root libp2p aparece como dev-dependency, embora o grafo do perfil contenha Tokio transitivo via Quinn.

Arquivos atualizados: CSV/JSON P227, relatório P227, CHANGELOG, README, ETAPA-00, MATRIZ, fichas FIPS/Freenet/rust-libp2p, P226, histórico P25 e este registro. Sem mudança de dependência, código candidato, notas, ADR, snapshot ou arquitetura. Não foram executados testes, builds, benchmarks ou código de candidato. Gate A00 permanece PENDENTE.
