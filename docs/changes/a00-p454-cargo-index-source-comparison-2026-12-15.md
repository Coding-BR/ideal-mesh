# Registro A00 P454 — comparação com índice público

Data: 15/12/2026.

- **Objetivo:** comparar os metadados completos das versões selecionadas nas mídias P448/P449 com uma coleta independente do índice público crates.io.
- **Escopo:** adicionar `bundle index-compare MEDIA LOCK SOURCE` para comparar JSON por valor, incluindo dependências, recursos e estado de retirada. A coleta HTTPS permanece fora do observador.
- **Riscos:** a resposta pública pode mudar entre coletas. HTTPS e a comparação não autenticam a autoria dos pacotes. Divergências exigem análise antes do uso.
- **Interfaces:** CLI e relatório JSON do observador Rust. Nenhum código de candidato é executado.
- **Aceite:** testes positivos e negativos, comparação das três mídias, registro dos hashes da coleta e das diferenças observadas.
- **Arquitetura:** mudança restrita à ferramenta de governança.

## Resultado

As 1.929 versões selecionadas coincidiram integralmente com os objetos JSON coletados de crates.io. Não houve arquivos ou versões ausentes nem checksums divergentes. Veja [evidência e hashes](../analysis/A00-P454-CARGO-INDEX-SOURCE-COMPARISON-2026-12-15.md). A coleta HTTPS não autentica a autoria dos pacotes e P35 segue pendente.
