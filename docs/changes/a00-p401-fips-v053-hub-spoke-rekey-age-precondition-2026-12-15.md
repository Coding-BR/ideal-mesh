# Registro de mudança — precondição de idade no hub-spoke FMP (P401)

- **Data:** 15/12/2026.
- **Objetivo:** confirmar que os três rekeys hub-spoke de P393/P399 entram no ramo FMP de rekey, não apenas no bucket EstablishedLink.
- **Escopo:** idade de link/sessão no snapshot inbound, gates de 30/10 s, helper de árvore e seam de backdate do FIPS v0.5.3.
- **Resultado:** o receptor avalia os timestamps do próprio ActivePeer. A fixture deve envelhecer as seis cópias de peer (hub e spoke em cada enlace); o helper aged_link_pair já backdata ambos os lados. Deixar rekey habilitado no hub, mas desativar sua iniciação local com after_secs/after_messages em u64::MAX, mantendo gatilhos finitos nos spokes.
- **Limites:** P394/P395 confirmam classe do limiter, não o ramo pós-autenticação. Correção ainda precisa ser implementada na fixture e executada; P292-FIP-02 segue pendente.
- **Arquitetura:** sem mudança arquitetural, de código ou de dependências; nenhum snapshot atualizado.
