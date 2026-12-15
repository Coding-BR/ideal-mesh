# Registro A00 P432 — sonda TCP controlada

Data: 15/12/2026.

- **Objetivo:** apoiar a etapa de conectividade P35 com uma tentativa TCP explícita a um único destino autorizado.
- **Escopo:** comando Rust local para registrar o resultado de uma conexão e sua duração. Rótulos sintéticos permitem correlacionar as medições do guest e do controle independente.
- **Riscos:** timeout e recusa podem ocorrer por indisponibilidade ou rejeição local. O rótulo e a origem são declarados pelo operador. A sonda não comprova isolamento nem aceita P35.
- **Interfaces:** `mesh-lab-observe probe ROLE VANTAGE CASE ADDRESS TIMEOUT_MS`. Sem DNS, varredura, repetição automática ou conteúdo de aplicação.
- **Aceite:** validar entradas, diferenciar resultados, omitir endereços na saída e testar uma conexão sintética de loopback. Testes de rede reais exigem autorização da bancada e destinos controlados.
- **Arquitetura:** sem mudança de arquitetura do protocolo, snapshots ou dependências. Nenhum candidato A00 é executado.

## Verificação local

Vinte testes do workspace passaram com Rust 1.98.1 GNU LLVM e `rust-lld`. A sonda e a CLI foram exercitadas em loopback sintético. Entradas inválidas e categorias de erro foram verificadas. A formatação passou. Nenhuma sonda foi executada contra o host ou a rede da bancada.

Para reverter, reverter o commit P432. A coleta passiva P431 permanece disponível.
