# A00 P402 — consolidação da precondição de idade na fixture FMP

Data: 15/12/2026. Aplicação documental da qualificação P401 aos roteiros P393 e P399, para que a instrução executável da fixture inclua o lado hub e preserve seu papel de responder. Revisão estática no pin FIPS v0.5.3 f4a5b4a8e61e340e6be7551608109a5c399f8353; nenhum teste, build, patch upstream ou tráfego foi executado.

## Ajustes incorporados

P393 agora especifica envelhecer os dois registros ActivePeer de cada um dos três enlaces depois da convergência: a cópia do spoke e a cópia correspondente no hub. O backdate deve cobrir o trigger local com jitter e os gates inbound de link/sessão. Assim, a classificação EstablishedLink pelo endereço continua sendo tratada como pré-condição do limiter, não como prova de que o handler adotará RekeyRespond.

O hub permanece com rekey.enabled=true para responder, mas after_secs e after_messages ficam em u64::MAX. Os spokes conservam trigger finito. Isso permite chamar check_rekey no hub para lifecycle sem iniciar três rekeys concorrentes do próprio hub.

P399 agora declara que esses passos são pré-condições para iniciar seu T0–T4. Após a primeira admissão, a fixture deve confirmar que o peer do hub continua sendo o original e que ele armazena pending responder antes de descartar o msg2.

## Limites

Esta consolidação elimina uma ambiguidade de implementação nos roteiros, mas não implementa o seam do relógio/observador nem o teste multi-peer. Os pontos para idade de ambos os lados existem no helper aged_link_pair e test_backdate_session_established. P292-FIP-02, Gate A00 e P35 continuam pendentes. [P401 — fundamento dos gates](A00-P401-FIPS-V053-HUB-SPOKE-REKEY-AGE-PRECONDITION-2026-12-15.md) · [P393 — fixture](A00-P393-FIPS-V053-MULTIPEER-FMP-LIMITER-FIXTURE-TRACE-2026-12-14.md) · [P399 — agenda](A00-P399-FIPS-V053-FMP-RETRY-SPACING-TRACE-2026-12-15.md).
