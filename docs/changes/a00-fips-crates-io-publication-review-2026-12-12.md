# A00 P94 — publicação crates.io do FIPS

- Revisados estaticamente o workflow `crate.yml`, `testing/check-crate.sh`, metadados do pacote e notas de release do FIPS `v0.5.3` no SHA fixado.
- Registrados os gates para tags estáveis, pré-lançamentos e despacho manual; o token aparece limitado ao job/ambiente de publicação, cuja configuração real não foi consultada.
- Identificada lacuna de proveniência: o job de checagem envia um `.crate`, mas o publicador não baixa nem compara seu digest e roda `cargo publish` novamente a partir do checkout.
- Conferido o registry ao vivo: `0.5.3` está publicado e não está yanked; SHA-256 do archive servido coincide com o checksum da API, mas não foi comparado com o arquivo da CI.
- Documentadas as checagens de metadados, empacotamento, tamanho e testes do crate extraído, bem como seus limites declarados.
- Atualizados ficha FIPS, inventário de candidatos, ETAPA-00, prontidão A00, README e changelog. Sem mudança arquitetural ou de dependências.
- Sem execução de workflow, script, build, testes ou publicação.
