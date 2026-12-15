# Registro de mudança — recuperação de msg2 de rekey perdido (P398)

- **Data:** 15/12/2026.
- **Objetivo:** determinar o que o FIPS v0.5.3 já prova quando o msg2 de rekey se perde e o initiator reenvia o mesmo msg1.
- **Escopo:** revisão estática da fixture `rekey_pair_with_held_msg2`, do teste de recuperação, do snapshot de handshake e das decisões `ResendRekeyMsg2`/`PendingSession`.
- **Resultado:** o teste existente compara o msg2 reenviado byte a byte, confirma que o responder mantém o mesmo índice pending, o initiator completa o rekey e ambos fazem cutover/tráfego autenticado. Isso fornece controle de par para P393.
- **Limites:** não cobre três peers, saturação/refill do bucket EstablishedLink ou clock fake do wrapper FMP. Nenhum teste/build/tráfego foi executado; P292-FIP-02 segue pendente.
- **Arquitetura:** sem mudança arquitetural, de código ou de dependências.
