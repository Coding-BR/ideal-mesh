# Registro de mudança — A00-P137

- **Data:** 12/12/2026
- **Arquivos:** relatório P137, README, changelog, índices de candidatos/matriz/etapa, ficha FIPS e readiness P23.
- **Mudança:** compara a identidade padrão e os limites de capabilities das unidades systemd/Debian para FIPS e gateway.
- **Por quê:** avançar a análise de hardening de serviço além da triagem do instalador em P27 e verificar alinhamento com o mínimo privilégio exigido pelo Ideal Mesh.
- **Riscos/interfaces:** as unidades não definem usuário/grupo nem bounding set; sem User= o serviço de sistema é root no padrão systemd. A consequência de uma falha no processo não foi reproduzida.
- **Verificação:** leitura estática das quatro unidades, instalador, guia, chamadas de rede e documentação oficial systemd. Sem instalação, daemon, comandos de rede, build ou testes.
- **Critérios de aceite:** comparar variantes, verificar identidade padrão e controles declarados, mapear permissões privilegiadas comentadas e separar hardening de exploração.
- **Decisão:** construir uma matriz de privilégios por serviço/transport antes de definir unidade não-root ou conjunto de capabilities. Nenhuma alteração de arquitetura ou snapshot.
