# A00 P94 — publicação crates.io do FIPS

- Revisados estaticamente o workflow `crate.yml`, `testing/check-crate.sh`, metadados do pacote e notas de release do FIPS `v0.5.3` no SHA fixado.
- Registrados os gates para tags estáveis, pré-lançamentos e despacho manual; o token aparece limitado ao job/ambiente de publicação, cuja configuração real não foi consultada.
- O workflow não impõe comparação do digest entre o crate verificado e o publicado; no entanto, a execução pública da tag `v0.5.3` concluiu com sucesso no SHA auditado.
- Comparados em memória o `.crate` do artefato Actions e o archive `0.5.3` do crates.io: ambos têm 2.321.718 bytes e SHA-256 `979b7a14266ce32a783e3c1e78ff796b7a6efc165cbacc7ed47d1d95610cab51`. Igualdade verificada para esta release; não automatizada no workflow para releases futuras.
- Documentadas as checagens de metadados, empacotamento, tamanho e testes do crate extraído, bem como seus limites declarados.
- Atualizados ficha FIPS, inventário de candidatos, ETAPA-00, prontidão A00, README e changelog. Sem mudança arquitetural ou de dependências.
- Sem execução de workflow, script, build, testes ou publicação.
