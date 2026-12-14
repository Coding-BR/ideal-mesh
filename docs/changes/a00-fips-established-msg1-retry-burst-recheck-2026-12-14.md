# Registro de mudança — recheck de rajada de retries de rekey FIPS (P276)

- **Data:** 14/12/2026.
- **Objetivo e aceite:** comparar o tamanho default do bucket estabelecido à janela real de retries FMP e revalidar o limite compartilhado de handshakes pendentes.
- **Escopo/interfaces:** revisão estática da fórmula de `established_handshake_*`, do trigger/jitter/retry FMP e do call path de `max_pending` no FIPS `master`, SHA `10c95bf451af0ee4115f55a8a126242eec0b91aa`.
- **Resultado:** 6,4 msg1/s no default é capacidade média derivada sobre o período de 120 s e pode recusar parte de uma onda curta sob perdas seletivas; jitter desfasará triggers temporais, mas o trigger por mensagens não depende dele. P272 é corrigido: o loop de recebimento serial mantém o contador pendente em no máximo 1 e `PendingLimit` não ocorre no call path de produção atual.
- **Arquivos:** relatório P276; `README.md`; `CHANGELOG.md`; `docs/audit/ETAPA-00.md`; `docs/audit/CANDIDATOS.md`; `docs/audit/FICHA-FIPS.md`; `docs/audit/MATRIZ.md`; este registro.
- **Verificação:** `git ls-remote` confirmou que o SHA upstream ainda é o pin revisado; fontes/configuração e relatório P272 consultados. Nenhum teste, build, benchmark ou tráfego executado. `git diff --check` passou como higiene documental.
- **Limites:** a estimativa de 640 mensagens em 45 s pressupõe 128 peers, janela completa de jitter temporal, tentativas sem resposta e entrega de todas as cópias ao nó. Não representa medição nem prova de impacto persistente, exploração ou comportamento de deployment. Sem mudança de arquitetura, ADR, snapshot ou seleção; Gate A00 PENDENTE.
