# Registro de mudança — evidência de egress Windows para P35 (P309)

- **Data:** 14/12/2026.
- **Objetivo:** verificar a evidência local disponível para aceitar o host Windows como bancada isolada P35.
- **Escopo:** leitura de perfis/regras `ActiveStore`, `.wslconfig` e indicadores de proxy; consideração do push autorizado ao GitHub concluído nesta sessão.
- **Interfaces afetadas:** matriz P35, Etapa 00, README e CHANGELOG; sem alteração de código, snapshot ou configuração do host.
- **Riscos e limites:** a existência de regra com nome “offline” não prova seu efeito. O caminho que permitiu o push não foi identificado; nenhuma sonda extra de rede foi feita.
- **Critério de aceite:** demonstrar bloqueio de egress efetivo no host/VM/backend Docker sem rota alternativa. Não atendido.
- **Resultado:** perfis Windows estão habilitados com saída padrão `Allow`, há regras de bloqueio amplas e uma rota GitHub foi usada com sucesso. O efeito real permanece indeterminado; host não aceito para P35.
- **Verificação:** apenas comandos PowerShell read-only e observação do push autorizado; nenhum teste/build/candidato ou regra do host foi executado/alterado.
