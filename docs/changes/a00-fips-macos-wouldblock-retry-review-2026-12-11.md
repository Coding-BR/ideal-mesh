# A00 — retry `WouldBlock` do UDP macOS no FIPS

**Objetivo:** verificar se o retry/descarte limitado do envio UDP macOS cobre erros `WouldBlock`.

**Escopo/interfaces:** revisão estática do FIPS v0.5.3 no SHA registrado em P74; socket não bloqueante, `SendBackpressurePacer`, helper de envio e worker ordenado. Sem alteração upstream ou arquitetural no Ideal Mesh.

**Risco:** o pacer zera os contadores e retorna `false` para `WouldBlock`; o helper então repete o syscall mesmo com a flag de descarte. Sob retorno persistente, um item pode reter o envio ordenado. O efeito em runtime não foi medido.

**Aceite desta análise:** seguir classificação, contadores e loop de retry; limitar a conclusão à condição do syscall. `git diff --check`; sem build, testes ou runtime.
