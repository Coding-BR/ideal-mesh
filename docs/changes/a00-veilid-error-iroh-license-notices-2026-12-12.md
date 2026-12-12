# A00 P161 — rastreamento do erro Veilid e avisos Iroh

- **Data:** 12/12/2026
- **Objetivo e escopo:** rastrear o erro que formata uma chave secreta em Veilid `v0.5.8` até a inicialização/API e confirmar o teor dos arquivos BSD3 incluídos nos crates Iroh `v1.6.0`, usando os mesmos pins de P10.
- **Mudanças:** relatório P161; ficha Veilid atualizada para registrar que o registro de componentes gera log com o erro e `api_startup` o retorna à aplicação. A ficha delimita que não foi encontrada resposta de protocolo remota nesse caminho. Ficha Iroh vinculada ao teor dos avisos BSD3.
- **Efeito e limites:** exposição da chave no evento de log de inicialização e na mensagem do erro confirmada estaticamente; destino dos logs e tratamento pelo integrador continuam desconhecidos. Avisos BSD3 apontam origem Tailscale, com `iroh` indicando `src/socket**`; licenças/notices da distribuição completa continuam pendentes. Nenhuma conclusão jurídica.
- **Verificação:** leitura estática dos fontes upstream nos SHAs P10 e dos relatórios P9/P11. Nenhum build, teste, benchmark, pacote, binário ou rede executado.
- **Decisão:** fichas parciais; matriz N/D, gate A00 pendente, sem seleção ou adoção.
- **Arquitetura e snapshots:** sem mudança.
