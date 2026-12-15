# Registro de mudança — plano de contenção Docker para P35 (P381)

- **Data:** 14/12/2026.
- **Objetivo:** especificar uma opção Docker Desktop de dois peers locais sem egress externo para futura validação P35.
- **Escopo:** rede `none`, bridge `--internal`, backend de rede do Docker Desktop, regras Windows observadas e rede das etapas Dockerfile.
- **Resultado:** `none` deixa só loopback e não liga dois peers; `--internal` permite tráfego entre peers, sem rota para outras redes, mas a documentação admite comunicação pelo gateway/host. No Windows, `com.docker.backend.exe` é o processo documentado de rede e pode receber regra de firewall; o processo está ativo, mas uma regra efetiva para ele ainda não foi demonstrada. Proposta inclui cache de inputs anterior, `RUN --network=none`, bridge interna, sem portas/socket/mount de fonte gravável e validação negativa futura.
- **Riscos/limites:** proposta ainda sem validação em runtime. O host continua não aceito; não se infere que a regra ampla P341 cubra o backend nem que a configuração WSL atual bloqueie egress.
- **Interfaces afetadas:** matriz e documentação P35 apenas. Sem alteração no sistema, código, dependências, arquitetura, SPEC, ADR, snapshot, notas ou seleção.
- **Verificação:** leitura local de `network inspect none`, processo backend e política Hyper-V/Windows; consulta à documentação oficial atual do Docker. Nenhum network/container, regra, build, teste, probe ou candidato executado.
- **Aceite:** revisão documental concluída; bancada P35 e Gate A00 seguem pendentes.
