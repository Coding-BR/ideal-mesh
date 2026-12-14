# Registro de mudança — pins atuais para P35 (P307)

- **Data:** 14/12/2026.
- **Objetivo:** separar o perfil SBOM P25 histórico dos pins para a primeira rodada futura da bancada.
- **Escopo:** release latest e workflow/toolchain do Freenet nos commits `v0.2.176` e `v0.2.177`; comparação com os pins P292. Consulta somente leitura.
- **Interfaces afetadas:** documentação P35, ficha Freenet, matriz e índices A00; nenhuma interface de código.
- **Riscos e limites:** os triples declarados coincidem entre os dois pins Freenet, mas os blobs dos workflows diferem; comandos, gates e scripts não podem ser tratados como equivalentes. A versão latest pode avançar após a data desta consulta.
- **Critério de aceite:** P25 permanece explicitamente histórico; P35 aponta a execução futura para os pins estáveis P292 e para P217 nativo Linux no caso Freenet.
- **Resultado:** pins atuais consultados são FIPS `v0.5.3`, Freenet `v0.2.177` e rust-libp2p `v0.57.1`. Nenhum candidato foi executado ou selecionado.
- **Verificação:** consultas read-only ao GitHub e `git diff --check`; nenhum teste, build, benchmark ou alteração upstream foi realizada.
