# Registro de mudança — opção Docker para a bancada P35 (P306)

- **Data:** 14/12/2026.
- **Objetivo:** avaliar uma opção local de isolamento de rede para preparar a primeira rodada P35.
- **Escopo:** documentação P35, comportamento oficial do Docker Desktop/driver `none` e inventário read-only do host. Nenhum candidato executado.
- **Interfaces afetadas:** procedimento documental da bancada; nenhuma interface do runtime ou do produto.
- **Riscos e limites:** rede `none` é limite do contêiner, não isolamento completo do host; Docker Desktop e mounts podem ter efeitos externos. A documentação oficial não substitui validação do ambiente efetivo.
- **Critério de aceite:** distinguir contenção por contêiner dos requisitos de host/VM, preservar o egress bloqueado, imagem por digest, cache offline e áreas descartáveis.
- **Resultado:** `--network none` é registrado como opção candidata, sujeita a validação e sem substituir os requisitos P35. Nenhuma regra do host, setting, imagem ou snapshot foi alterado.
- **Verificação:** consulta à documentação Docker e `git diff --check`; nenhum contêiner, teste, build ou candidato foi iniciado.
