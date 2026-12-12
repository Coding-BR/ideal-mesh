# A00 P95 — precedência da configuração de telemetria

- Revisada estaticamente a configuração de telemetria principal no Freenet `v0.2.176`, commit `b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac`.
- Registrado que um `false` persistido no arquivo impede reativação por `true` explícito na CLI/env; a precedência favorece `false` e o reporter não é criado quando o valor resolvido está desativado.
- Delimitado o achado como assimetria de configuração, sem evidência de coleta contra opt-out. P89 continua sendo a revisão parcial do conteúdo transmitido.
- Recomendada para o Ideal Mesh uma opção desligada por padrão, precedência explícita e testes de tabela; nenhuma implementação ou mudança arquitetural foi feita.
- Atualizados a ficha Freenet, candidatos, ETAPA-00, prontidão A00, README e changelog. Notas N/D e gate pendente.
- Sem execução de builds, testes, workflows ou rede.
