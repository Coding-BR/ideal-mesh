# Registro A00 P431 — observador de rede do guest

Data: 15/12/2026.

- **Objetivo:** produzir uma coleta local reproduzível de configuração de rede para auxiliar o aceite P35 nas VMs propostas em P427.
- **Escopo:** ferramenta Rust de leitura para Linux, com avaliação de interfaces, endereços, rotas e regras retornados por `iproute2`. Não gera tráfego de teste, altera o host ou executa candidatos.
- **Riscos:** a configuração pode mudar após a coleta. A visão do guest não demonstra o tipo de switch Hyper-V, a ausência de NAT no host ou a negação efetiva de tráfego. Dados declarados pelo sistema podem ser incompletos.
- **Interfaces:** novo executável `mesh-lab-observe`, workspace e CI G0. A saída contém contagens e resultados, sem IPs, MACs ou nomes de interfaces.
- **Aceite:** testes com configurações sintéticas permitidas e proibidas, falha explícita para coleta inválida e execução de verificação no Linux da CI. O aceite P35 exige evidências independentes do host e de conectividade.
- **Arquitetura:** sem mudança de arquitetura do protocolo, snapshots ou fronteiras de confiança. A bancada segue sem aceite.

## Verificação local

Quinze testes do workspace passaram com Rust 1.98.1 GNU LLVM e `rust-lld`, incluindo cinco do observador. A formatação passou. A coleta Linux real é exercitada no runner da CI, fora da bancada P35. Nenhum guest foi criado ou testado nesta etapa.

Para reverter, reverter o commit P431. Os relatórios de configuração não autenticam a origem dos dados e não autorizam a execução de candidatos.

## CI P431

O [run 49557943354](https://github.com/Coding-BR/ideal-mesh/actions/runs/49557943354) passou no commit `9e4078d5dabbd6c9bf1b26dc7e26692490fdcbe0`. A CI executou os testes, coletou a configuração do próprio runner Linux e publicou os dois executáveis com o recibo verificado. O runner não é a bancada P35.
