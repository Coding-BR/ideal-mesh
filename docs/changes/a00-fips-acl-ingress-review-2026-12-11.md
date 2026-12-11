# A00 P44 — ACL de ingresso do FIPS

P44 rastreou a ACL do FIPS v0.5.3. A política é default-allow por projeto: `peers.allow` sozinho não cria uma lista estrita; `ALL` em `peers.deny` é necessário para negar peers não listados. O gate de entrada roda após processar Noise `msg1` e aprender a identidade, antes de alocar índice ou enviar `msg2`.

Um arquivo configurado, mas ilegível na primeira carga, faz o reloader publicar ACL vazia e tentar novamente, permitindo default-allow até uma recarga bem-sucedida. Uma falha de recarga posterior mantém o último snapshot. Isso é risco operacional de fail-open, não vulnerabilidade confirmada; não houve execução dos testes nem do candidato.

Relatório [P44](../analysis/A00-P44-FIPS-ACL-INGRESS-REVIEW-2026-12-11.md). Nenhuma alteração upstream, de código Ideal Mesh ou arquitetura; sem nota ou adoção; gate A00 pendente.
