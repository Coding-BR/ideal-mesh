# A00 P108 — artefatos de deployment do dashboard Freenet

Data: 12/12/2026

## Escopo

Inventário estático da árvore completa do repositório público `freenet/freenet-telemetry-dashboard` no commit `a293c7d9f25a8121d118680a8eeb4697eb5d9322`, o mesmo fixado em P104/P107. A API de árvore do GitHub informou `truncated=false` e 74 caminhos; `main` apontava para esse mesmo SHA na consulta local. Nenhum host foi acessado e nenhum teste/workflow foi executado.

## Resultado

A árvore do snapshot não contém configuração de Nginx, Caddy, proxy, Docker/Compose, serviço systemd, script de deployment ou arquivo de autorização. Há um único workflow GitHub Actions: `.github/workflows/test.yml`, acionado em push para `main` e pull requests. Ele executa pytest e verificações de sintaxe Python/JavaScript, sem etapa de publicação ou deployment ([workflow fixado](https://github.com/freenet/freenet-telemetry-dashboard/blob/a293c7d9f25a8121d118680a8eeb4697eb5d9322/.github/workflows/test.yml#L1-L55), [árvore fixada](https://github.com/freenet/freenet-telemetry-dashboard/tree/a293c7d9f25a8121d118680a8eeb4697eb5d9322)).

## Consequência para a fronteira de acesso

O repositório confirma o comportamento da aplicação lido em P107, mas não documenta a infraestrutura que encaminha `/ws` nem a instalação da UI. Portanto, não é possível concluir por este snapshot se a implantação aplica autenticação, allowlist de IP, WAF, limites adicionais, TLS/headers específicos ou controles de cache. A ausência desses arquivos no repositório não prova que controles externos não existam; significa que sua configuração e revisão não estão disponíveis nesta fonte pública.

P104 e P107 permanecem estáticos: a UI pública é evidência da interface, enquanto a autorização e o reverse proxy reais continuam sem prova. Para fechar essa lacuna seriam necessárias a configuração/deployment de produção e uma revisão da política efetiva, fora do repositório auditado. Sem endpoint, host, tráfego ou teste; A00 PENDENTE, matriz N/D, sem classificação de vulnerabilidade ou decisão de adoção.
