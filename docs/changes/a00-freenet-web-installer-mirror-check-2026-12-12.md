# A00 P150 — source mirror do instalador Freenet

- **Data:** 12/12/2026
- **Objetivo e escopo:** comparar `scripts/install.sh` do commit Freenet fixado com `hugo-site/static/install.sh` em `freenet/web` `main` no SHA `5832f4ddb4becf17e7d53c3237326e6d8f4b482d`.
- **Mudança:** confirmado que o source mirror contém a mesma política Ed25519 legacy e o mesmo retorno de sucesso sem validar a assinatura quando OpenSSL 3 falta. O arquivo completo difere por alterações de instruções/mensagens; os blocos de assinatura e download examinados não mudaram.
- **Efeito/riscos:** P149 agora tem evidência de que o fallback persiste também no arquivo estático do repositório do site. O arquivo servido por `freenet.org`, o workflow de deploy e a recepção por usuários continuam não verificados.
- **Pins/evidência:** core `b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac`; web `main` observado em `5832f4ddb4becf17e7d53c3237326e6d8f4b482d`; SHA-256 integral core `1d28ba29a7411bd3641a189c5f345c2623e17af7564406d578dc5065b32d1359`, mirror `7790de7fef907529a67d4d4db876f3eb5c765c94334e85ea997cf1e835db0754`.
- **Verificação:** comparação Git e leitura estática; branch remota e HEAD clonado coincidiram. Nenhum script, teste, build, deployment, endpoint ou instalação executado/observado; `git diff --check` aplicado à documentação.
- **Critérios de aceite:** pin de source mirror, identificação da igualdade/diferença por bloco e limite explícito para estado servido.
- **Decisão:** mantém o risco de P149; sem nota/adoção. Gate A00 PENDENTE.
- **Arquitetura e snapshots:** sem mudança.
