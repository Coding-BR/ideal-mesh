# ADR-0001 — Protocolo primeiro, aplicações depois
Status: proposta normativa v0.7; não implementada.
Decisão: núcleo Rust-first em daemon local (ou firmware Edge); SDK aberto; módulos isolados; nenhuma VPS, blockchain ou IA obrigatória. Aplicações de terceiros podem usar qualquer linguagem. Dependências externas opcionais devem ser declaradas. Motivo: interoperabilidade e menor acoplamento. Alternativas rejeitadas: superaplicativo obrigatório, servidor único, blockchain no caminho de cada pacote. Consequência: contratos versionados, testes de interoperabilidade e adaptadores por plataforma.
