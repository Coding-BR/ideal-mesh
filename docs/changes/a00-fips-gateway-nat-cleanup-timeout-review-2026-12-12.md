# Registro de mudança — A00-P127

- **Data:** 12/12/2026
- **Arquivos:** relatório P127, README, changelog, índices de candidatos/matriz/etapa e ficha FIPS.
- **Mudança:** rastreia o estado de confirmação do cleanup NAT quando o worker ultrapassa o prazo de shutdown.
- **Por quê:** distinguir a duração limitada do shutdown da confirmação real de remoção da tabela.
- **Riscos/interfaces:** `NatDriver::shutdown` retorna `Ok(())` para timeout/desconexão; erro de cleanup vira warning sem alterar o exit code. O gateway registra “shutdown complete” em ambos os casos; tabela residual é possibilidade condicional, não observada.
- **Verificação:** leitura estática do worker, gateway e teste fake de timeout. Sem build, teste, Netlink, comando, daemon ou tráfego.
- **Critérios de aceite:** rastrear Stop → cleanup → timeout → log/exit; distinguir evidência existente de estado do kernel não observado; conferir ADR/snapshots inalterados.
- **Decisão:** expor resultado de cleanup não confirmado e definir recuperação; nenhuma alteração arquitetural ou em snapshots.
