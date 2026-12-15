# ADR-0006 — versão das observações P35

Estado: implementado na ferramenta local, aguardando revisão independente. Data: 2026-12-15.

## Contexto

O observador P431 emitia schema 1. A validação de sub-redes adicionada em P436 altera o significado de uma observação aprovada. A revisão offline precisa distinguir os dois comportamentos.

## Decisão

Emitir schema 2 para `p35-guest-network-observation` e `p35-evidence-review`. A revisão exige observações de guest no schema 2. Manifestos e sondas TCP continuam no schema 1. Uma observação antiga ou com versão desconhecida exige nova coleta.

O número de schema declara o contrato da ferramenta. A origem dos arquivos e a configuração do host continuam exigindo verificação independente. Nenhum relatório aceita P35 automaticamente.

## Consequências

Consumidores devem reconhecer a nova versão de saída e recolher observações anteriores. O protocolo Ideal Mesh e suas fronteiras de confiança permanecem inalterados.

Para reverter, restaurar a versão anterior da ferramenta e revisar a compatibilidade dos relatórios. Referência técnica em [P436](../changes/a00-p436-guest-route-subnet-validation-2026-12-15.md).
