# A00 P104 — dashboard, acesso e retenção Freenet

- Fixado o código público do dashboard no commit `a293c7d9f25a8121d118680a8eeb4697eb5d9322`.
- Separados os logs JSONL brutos, cujo acesso SSH/grupo é descrito em guia operacional antigo, do banco SQLite do dashboard, que armazena o JSON completo e define retenção padrão de 24 h.
- Registrada a interface pública e o caminho WebSocket via reverse proxy; proxy, autenticação e deployment real não foram verificados.
- A retenção do JSONL segue contraditória entre guia antigo, relatos de rotação e comentários atuais do dashboard. Sem host, banco, coletor ou execução.
