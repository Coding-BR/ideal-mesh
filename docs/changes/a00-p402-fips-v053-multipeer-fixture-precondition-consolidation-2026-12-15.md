# Registro de mudança — consolidação dos roteiros P393/P399 (P402)

- **Data:** 15/12/2026.
- **Objetivo:** levar a correção P401 até as instruções detalhadas da fixture P393/P399.
- **Mudança:** P393 explicita o backdate dos dois registros ActivePeer em cada spoke-hub e a configuração do hub como responder sem trigger local. P399 aponta essas pré-condições antes de T0.
- **Evidência:** gates inbound de 30 s para link/10 s para sessão, configuração por Node e helper existente que envelhece ambos os lados. Revisão somente estática.
- **Limites:** não há patch/teste multi-peer; P292-FIP-02, Gate A00 e P35 permanecem pendentes.
- **Arquitetura:** sem mudança arquitetural, de código ou de dependências; nenhum snapshot atualizado.
