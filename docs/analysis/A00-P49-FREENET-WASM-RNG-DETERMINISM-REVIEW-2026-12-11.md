# A00 P49 — rastreamento de aleatoriedade WASM e determinismo no Freenet

Data: 11/12/2026.

## Escopo

Leitura estática do Freenet core v0.2.176, commit `b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac`, para detalhar a chamada `freenet_rand::__frnt__rand__rand_bytes`, sua fonte de bytes e os validadores de conformance consultados. Complementa P47 e P48; não executa testes, build, módulo WASM ou tráfego.

## Caminho observado

1. O linker Wasmtime registra `freenet_rand` como função host geral. O wrapper resolve a memória da instância WASM que chamou a função e chama `native_api::rand::rand_bytes`; o import não recebe uma seed nem dados de operação. [Registro no linker](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/wasm_runtime/engine/wasmtime_engine.rs#L3769-L3778)
2. `rand_bytes` valida o ID/memória e o intervalo do ponteiro, cria `rand::rng()` e preenche o buffer com `fill_bytes`. Não há parâmetro de seed, derivação pelo ID do contrato, verificação contrato-versus-delegate, nem escopo determinístico no corpo da função. [Implementação](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/wasm_runtime/native_api.rs#L1887-L1914)
3. O core fixa `rand` 0.9.4 no `Cargo.lock`. No código dessa versão, `rng()` retorna o `ThreadRng` local à thread, cujo estado é mantido em `ReseedingRng<Core, OsRng>`. Assim, o caminho observado usa RNG do host sem entrada determinística fornecida pelo contrato. A segurança criptográfica dessa dependência não foi auditada nesta rodada. [Versão fixada](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/Cargo.lock#L5673-L5675) · [ThreadRng do rand 0.9.4](https://github.com/rust-random/rand/blob/0.9.4/src/rngs/thread.rs#L88-L125)

## Validação e limites da evidência

O detector `imports_host_clock` reconhece o par exato de namespace e função do relógio. Um teste de fonte afirma que um módulo com imports de log e `freenet_rand` não é sinalizado como importador do relógio. Isso valida a fronteira do detector do relógio; não é teste de segurança do RNG e não foi executado nesta revisão. [Detector](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/conformance/host_clock.rs#L50-L73) · [Controle negativo com rand](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/conformance/host_clock.rs#L142-L149)

Na busca estática pelos diretórios `conformance`, `wasm_runtime` e pela documentação de contratos examinada, não encontrei um validador ou regra de contrato que proíba `freenet_rand` em transições replicadas. A conclusão fica limitada a esses caminhos e não afirma que nenhum contrato implantado use o import.

## Resultado para determinismo

No commit auditado, um contrato que chame o import pode receber bytes diferentes do RNG do host ao avaliar a mesma atualização em peers diferentes. Isso cria uma possibilidade de divergência se esses bytes influenciarem `update_state` ou a decisão de aceitar estado. Não foi demonstrado que exista contrato implantado com esse caminho, nem que qualquer divergência tenha ocorrido; portanto, não é uma vulnerabilidade confirmada.

Para o Ideal Mesh, se atualizações de estado forem replicadas e precisarem convergir, a recomendação é proibir aleatoriedade local do host dentro da transição compartilhada. Quando a aleatoriedade fizer parte do protocolo, deve entrar como dado autenticado ou por mecanismo determinístico definido pelo protocolo. RNG local continua uma capacidade apropriada para delegate/cálculo privado não replicado, sujeito aos demais limites e à política de segredos.

P47 já registrava que o import não é metered por `HostCallGuard`; P49 não reavalia o custo ou o limite de bytes preenchidos. P46/P47 permanecem as fontes sobre execução e limites. Nenhum teste, build ou runtime foi executado; não há mudança de arquitetura, snapshot, nota ou decisão de adoção. Gate A00 permanece PENDENTE.
