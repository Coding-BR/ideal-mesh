# Registro de mudança — manifests `no_std` na publicação Cargo

Data: 13/12/2026. Etapa: A00, reconciliação documental de archives.

P240 relaciona as diferenças de `Cargo.toml.orig` para `form_urlencoded@1.2.2`, `idna@1.1.0` e `percent-encoding@2.3.2` aos quatro manifests alterados pelo PR upstream #1064. Os três archives P233 e o archive adicional `data-url@0.3.2` apontam ao mesmo commit e têm `dirty=true`; a correção `no_std` → `no-std` foi publicada no crates.io antes de ser integrada ao source. O quarto archive teve checksum oficial conferido e metadata inspecionada. Isso sustenta fortemente a hipótese de ajuste temporário dos manifests para publicação, sem provar a execução exata do publicador.

Arquivos atualizados: relatório P240, referências P233/README/CHANGELOG/ETAPA-00/MATRIZ e este registro. Dados e hashes P233/P235 preservados. Sem mudança de dependência, snapshot ou arquitetura. Nenhum teste, build ou código de candidato executado. Gate A00 permanece PENDENTE.
