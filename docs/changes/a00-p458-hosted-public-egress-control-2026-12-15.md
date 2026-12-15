# Registro A00 P458 — controle de saída pública

- **Objetivo:** medir a negação de uma conexão TCP a um destino público real no perfil hospedado P456/P457.
- **Escopo:** resolver `github.com:443` no runner, confirmar uma conexão IPv4 no host antes e depois dos ensaios, e sondar o mesmo endereço numérico nos contêineres isolados. Não enviar dados de aplicação ou endereços para os logs.
- **Riscos:** o resultado cobre um destino e uma família de endereços. A disponibilidade da rede e do DNS do runner é uma dependência da medição. Falha do controle positivo impede a aprovação do teste.
- **Interfaces:** testes Linux hospedados de isolamento e compilação sintética. Nenhum candidato é executado.
- **Aceite:** conexão positiva no host, negação por rota ou timeout nos contêineres, e nova conexão positiva no host. Evidências serão registradas após a CI.
- **Arquitetura:** sem mudança de arquitetura. P35 e A00 permanecem pendentes de revisão independente.

## Resultado

O [run 49609575333](https://github.com/Coding-BR/ideal-mesh/actions/runs/49609575333) passou nos dois ensaios. O controle TCP público respondeu ao runner antes e depois de cada ensaio e foi negado aos contêineres. A evidência cobre o destino IPv4 testado. O controle UDP é tratado em P459.
