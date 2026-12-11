# A00 — registro documental: nomes assinados e endpoints PKARR

Data: 11/12/2026

## Escopo

P17 complementa P14–P16 com leitura estática do Pubky/PKARR `v9.0.0`, commit `345230027f17b94a322df385d8ce7b3dac294de3`, focada em identificação de serviço, registros assinados, resolução e frescor.

## Evidência registrada

- A chave Ed25519 pública gera o TLD DNS/URI z-base32; o pacote DNS canônico é assinado junto do timestamp.
- A descoberta opcional de endpoint usa A/AAAA e HTTPS/SVCB; pode encadear para outra chave PKARR ou recorrer a DNS convencional para domínio ICANN.
- O TTL e `last_seen` tratam validade/cache; timestamp assinado ordena publicações. Revogação, recuperação e rotação de chave permanecem sem demonstração neste escopo.
- O cliente padrão habilita DHT Mainline e relays HTTP; é configurável. Governança, diversidade e disponibilidade dos relays não foram examinadas.
- PKARR não define grants de aplicação nem política de autorização por operação.
- Testes existentes foram consultados estaticamente, não executados.

## Impacto

Documentação e índices A00 apenas. Sem mudança normativa, dependência, API, código ou arquitetura. Matriz continua N/D; nenhum candidato foi selecionado.

## Verificações

Fontes fixadas por SHA e leitura estática de documentação, implementação e casos de teste. Sem build, teste, benchmark, tráfego de rede ou revisão humana.

## Risco e reversão

Esta evidência limitada não avalia operação da DHT/relays, auditoria criptográfica, licença por arquivo, política de nomes humanos, recuperação de chaves ou identidade de sessão. Reverter o registro e suas entradas remove apenas evidência documental.
