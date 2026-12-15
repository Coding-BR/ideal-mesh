# Registro A00 P457 — compilação sintética offline

Data: 15/12/2026.

- **Objetivo:** verificar uma compilação Rust sintética com dependência pré-carregada no perfil de contêiner hospedado P456.
- **Escopo:** imagem Rust oficial fixada por digest amd64, origem somente leitura, cache Cargo temporário, rede desativada, capacidades removidas e usuário sem privilégios. Usar `itoa` já presente no lock do workspace.
- **Riscos:** a imagem e o cache são preparados antes do isolamento. O kernel é compartilhado com o runner. O experimento não executa candidatos nem valida a mídia completa P35.
- **Interfaces:** fixture Rust e teste Linux ignorado por padrão, executado na CI hospedada.
- **Aceite:** falha offline quando o archive está ausente, compilação e teste após pré-carga, negação ao controle do host e escrita na origem, limpeza dos recursos exclusivos.
- **Arquitetura:** ferramenta de governança sem mudança de arquitetura.

## Dependência e preparação

O fixture usa `itoa` 1.0.19, já presente no lock do workspace, sob licença MIT ou Apache-2.0. A biblioteca é mantida no projeto upstream de David Tolnay e fornece formatação de inteiros. O teste verifica o archive e o índice contra o lock antes de copiá-los. O código de compilação do fixture é próprio e verifica o bloqueio de acesso ao host. A versão publicada de `itoa` não contém `build.rs`. A alternativa de usar apenas a biblioteca padrão não exercitaria a pré-carga de uma dependência de registro.

A imagem oficial Rust 1.100.1 slim Bookworm é preparada antes do isolamento e fixada pelo digest do manifesto Linux amd64. O contêiner recebe apenas o fixture sintético, o executável de inicialização e o cache verificado. Não há montagem do sistema de arquivos do runner.

## Resultado

O [run 49608372575](https://github.com/Coding-BR/ideal-mesh/actions/runs/49608372575) passou após corrigir a execução no tmpfs de trabalho. A primeira tentativa falhou com `Permission denied` no build script. [Evidência e limites](../analysis/A00-P457-HOSTED-OFFLINE-BUILD-EXPERIMENT-2026-12-15.md). P35 continua sem aceite.
