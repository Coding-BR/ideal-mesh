# A00 P416 — fronteira G1/G2 e socket de peer em D5

Data: 15/12/2026. Reconciliação documental de P293/P378 com a SPEC v0.9 e P207. Nenhum candidato, build, teste ou tráfego foi executado.

## Objetivo, escopo e aceite

**Objetivo:** tornar D5 implementável sem puxar daemon/IPC de G2 para G1 nem impossibilitar a conexão direta de peers descrita em D4.

**Escopo:** fronteira de processo e sockets, critérios locais de P293, confiança de teste D3 e semântica anti-replay/downgrade de D6.

**Risco:** interpretar “sem listener remoto” como proibição de qualquer socket de entrada, embora uma conexão direta entre peers normalmente precise de um endpoint alcançável; ou confundir esse endpoint de transporte, restrito ao laboratório, com daemon público/IPC.

**Interfaces afetadas:** propostas de aceite e documentos de auditoria. Nenhum requisito normativo, API, código, dependência, ADR, snapshot ou arquitetura muda.

**Aceite:** separar no plano G1 o processo foreground, o socket peer-a-peer de teste e os serviços daemon/IPC; registrar os itens que ainda precisam de decisão antes de tornar P378 normativo.

## Reconciliação documental

1. **A fronteira de versão favorece foreground em G1.** A SPEC v0.9 define G1 como protótipo de identidade e transporte autenticados e desloca daemon, SDK e políticas para G2. A proposta D5 de P378 — processo iniciado pelo usuário, sem serviço, daemon ou IPC genérico — segue essa norma. P293, porém, inclui “daemon/API local” no objetivo G1 e formula G1-REQ-04 e P293-G1-05 com ACL/IPC por operação. Esses trechos são propostas de aceite, não norma; precisam ser separados por fase.
2. **Conexão direta precisa de uma ponta alcançável.** P378 D4 propõe dois peers em LAN direta, enquanto D5 afirma que o processo “não abre listener remoto”. Se isso proibir qualquer socket de entrada do peer, a combinação fica indefinida ou inviável para os transportes usuais. A documentação deve proibir serviço público e IPC geral, mas permitir explicitamente o socket de transporte necessário ao peer no perfil de laboratório. P35/P381 já distingue rede interna entre peers de egress para fora.
3. **D3 restringe a decisão, mas não escolhe o bootstrap do produto.** Chaves sintéticas pré-provisionadas podem servir como fixture se a autorização for uma lista explícita de identidades/chaves públicas aceitas no ensaio; o caso negativo deve usar identidade ausente dessa lista. Isso não especifica onboarding, pareamento ou recuperação de usuários.
4. **D6 ainda não tem vetores anti-replay/downgrade fechados.** P207 deixa em aberto janela, reordenação, salto, epoch/reconexão, concorrência e binding da negociação. A intenção de testar replay e negociação incompatível pode ser preservada, mas os casos de aceite não devem ser congelados como política final antes dessas decisões.

## Ajuste recomendado para o rascunho D5

- G1 roda como processo Rust foreground iniciado pelo usuário; não cria daemon, serviço de SO, SDK, control socket ou IPC geral. O contrato de daemon/IPC/ACL por operação fica em G2, mantendo a exigência de menor autoridade antes da exposição pública.
- O ensaio pode abrir o socket de transporte de peer estritamente necessário, somente na rede interna da bancada P35, por configuração explícita e durante a execução. Um peer escuta nessa rede; o outro se conecta. A verificação deve detectar binds públicos/wildcard inesperados, listeners de controle, conexões de fora do laboratório e tráfego de saída para WAN. O protocolo e o método de bind continuam para o ADR e o perfil aprovados; este relatório não escolhe QUIC/TCP nem biblioteca.
- Os testes usam apenas identidades e payloads sintéticos. Para este perfil, a fixture define previamente quais peers são autorizados; isso prova o comportamento contra peer não autorizado, não o fluxo de onboarding do produto.
- P293-G1-05 deve distinguir (a) processo/IPC local de G2, (b) socket de transporte para o peer explicitamente permitido em G1 e (c) serviço/listener público, que permanece proibido. A ausência de daemon não demonstra, por si só, isolamento do processo nem proteção de chaves de produto.

## Estado e limites

O ajuste esclarece a proposta, mas não aprova D1–D8, não redefine a semântica P207 e não altera SPEC v0.9 ou ADR. D3 ainda requer decidir a origem/configuração da lista de confiança da fixture; D6 requer política de replay e downgrade; D7 não tem limites de desempenho aprovados; P35 não foi aceito. Gate A00 e seleção de candidato continuam pendentes. Nenhum teste, build, listener ou tráfego foi iniciado.

Fontes locais: [SPEC v0.9](../SPEC-v0.9.md) · [P293 — rastreabilidade G1](A00-P293-G1-PRODUCT-ACCEPTANCE-TRACEABILITY-2026-12-14.md) · [P378 — rascunho D1–D8](A00-P378-G1-SCOPE-RECOMMENDATION-DRAFT-2026-12-14.md) · [P207 — lacunas anti-replay](A00-P207-ANTIREPLAY-NORMATIVE-REQUIREMENTS-CROSSWALK-2026-12-13.md) · [P381 — rede interna de laboratório](A00-P381-DOCKER-INTERNAL-NETWORK-P35-CONTAINMENT-REVIEW-2026-12-14.md).
