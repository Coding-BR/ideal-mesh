# A00 P163 — redaction de segredo em Debug no Freenet

- **Data:** 12/12/2026
- **Objetivo e escopo:** comparar a configuração Freenet v0.2.176 ao requisito local de não registrar segredos, com atenção aos dados mantidos por `Config` e aos argumentos de segredo.
- **Mudanças:** criado relatório P163; ficha Freenet registra a redaction manual de `Secrets`, a serialização que pula os bytes secretos e o teste-fonte de cipher/nonce.
- **Efeito e limites:** não foi demonstrada exposição dos bytes de keypair, cipher e nonce por `Debug`/Serde nesse caminho. Caminhos permanecem visíveis; consumidores externos e demais canais não foram auditados.
- **Verificação:** leitura estática do checkout no SHA `b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac`; teste-fonte lido, não executado.
- **Decisão:** ficha parcial, notas N/D, sem adoção; gate A00 pendente.
- **Arquitetura e snapshots:** sem mudança.
