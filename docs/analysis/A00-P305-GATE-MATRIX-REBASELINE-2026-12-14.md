# A00 P305 — rebaseline da matriz após P301–P304

Data: 14/12/2026. **Revisão documental do estado local no commit `fd33c743d73a24de51847bbc7c1c2b2e04b08f16`; sem novas consultas aos candidatos e sem execução de testes/builds.**

## Deltas incorporados

| Candidato | Evidência mais recente | Efeito na matriz |
|---|---|---|
| Freenet `v0.2.177` | P301 confirma estado de contrato público nos caminhos GET revisados. P302 confirma simulação selecionada com 332 testes aprovados e mantém GET sob churn severo como diagnóstico nightly sem limiar. P303 confirma que CI cobre precedência e worker OTLP em loopback, mas não egress nem o caminho release integrado. | Apenas refina P292-FRE-03. P149/bootstrap continua aberto; ainda falta critério e teste do app. Nenhuma nota ou seleção. |
| Ideal Mesh | P304 inventaria o workspace: uma ferramenta de governança, sem daemon, contrato de aplicação, cliente Freenet ou cifra. Os 21 nós do snapshot v0.9 continuam `planned`. | Os critérios de integração Freenet ficam condicionados a Gate A00, ADR e implementação futura. Nenhum status de componente é promovido. |
| FIPS e rust-libp2p | P296–P298 refinam evidência estática de replay/rekey FIPS; P299–P300 refinam semântica de renovação e cobertura Noise+QUIC rust-libp2p. Não houve consulta ou execução nova nesta rebaseline. | Permanecem as lacunas do P291 e P292-FIP/LIB. Não altera nota ou comparação. |

## Estado decisório

As atualizações P301–P304 melhoram a delimitação do plano, mas não produzem evidência comparativa de comportamento do Ideal Mesh. A matriz permanece N/D para os três candidatos, nenhum foi aprovado ou selecionado, e o ADR-0005 continua pendente. G1 ainda requer requisitos e limiares aprovados; a bancada P35 e os casos comparativos permanecem pré-condições para execução.

P305 atualiza o índice da matriz com os novos limites e preserva o histórico P291 como fotografia anterior. Não muda pesos, critérios eliminatórios, dependências, snapshot, arquitetura ou política. Gate A00 segue PENDENTE.
