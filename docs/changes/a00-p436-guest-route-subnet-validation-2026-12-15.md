# Registro A00 P436 — validação de sub-redes no guest

Data: 15/12/2026.

- **Objetivo:** impedir que o observador considere local uma rota privada fora das sub-redes configuradas na interface correspondente.
- **Escopo:** avaliação de rotas IPv4 e IPv6 no observador P35, testes sintéticos e documentação da coleta.
- **Riscos:** configurações legítimas com rotas adicionais podem exigir revisão. A verificação não demonstra isolamento do host, ausência de NAT ou bloqueio efetivo de tráfego.
- **Interfaces:** o JSON mantém o schema existente e a contagem de rotas não locais passa a incluir prefixos fora da interface. Nenhuma configuração de rede do usuário é alterada.
- **Aceite:** rejeitar rotas privadas fora da sub-rede, prefixos inválidos e rotas mais amplas que a sub-rede da interface. Preservar casos locais válidos e testar a coleta em namespaces sintéticos na CI.
- **Arquitetura:** sem mudança de arquitetura ou snapshots. P35 e A00 continuam pendentes.

## Verificação local

Formatação e 27 testes regulares passaram com Rust 1.98.1 GNU LLVM no Windows. Os testes cobrem prefixos inválidos, rotas IPv4/IPv6 fora da sub-rede e rota válida mais específica. O teste Linux em namespaces foi ampliado para inserir uma rota privada fora da sub-rede e conferir sua rejeição na CI hospedada. Ele permanece ignorado na execução local comum.

Para reverter, reverter o commit P436. Evidências anteriores coletadas com a versão antiga do observador não demonstram a nova verificação e devem ser recolhidas para esse critério.
