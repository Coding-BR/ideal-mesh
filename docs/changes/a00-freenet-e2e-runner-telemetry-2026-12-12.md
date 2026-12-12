# Registro de alteração — A00 P155

- **Objetivo:** determinar se os nós iniciados pelo E2E de instalação Freenet desativam a telemetria remota por padrão.
- **Escopo:** documentação A00; workflow, config, reporter e registro no nó fixados em `freenet-core` `v0.2.177`, commit `725d894a545d5c80abed12f53253413d800f336f`.
- **Resultado:** ambos os jobs criam estado/configuração novos e iniciam `freenet network` somente com a desativação de auto-update; não passam `--id` nem opt-out de telemetria. A configuração nova habilita telemetria e os guardas de supressão por testes não se aplicam ao binário de release executado como subprocesso. O workflow está, portanto, configurado para permitir envio de eventos do nó ao collector HTTP padrão.
- **Riscos e limites:** exposição potencial de identificador do nó e metadados do runner/atividade de rede. O relatório não observa conexão, payload ou coleta real; o número de eventos depende de execução e conectividade. Collector e retenção seguem cobertos apenas parcialmente por P103/P104.
- **Interfaces/arquitetura:** nenhuma interface Ideal Mesh alterada; sem mudança de arquitetura ou snapshot.
- **Critérios de aceite:** versão fixada; comandos e configuração E2E comparados; default, endpoint, supressão e registro do reporter rastreados até o código; limites estáticos explicitados.
- **Verificação executada:** leitura estática e consultas read-only à API GitHub. Nenhum workflow, teste, script, instalador, build ou nó executado.
