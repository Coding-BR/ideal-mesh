# A00 P214 — resultado CI dos limites Relay no rust-libp2p `master`

Data: 13/12/2026.

## Objetivo e escopo

Completar P213 com o resultado público dos jobs no commit atual de `master`, em particular o teste-fonte que cobre o limite de circuitos por peer. O run é do SHA `7105dc9163976f9e748880f6b31a1c8e0bd3fa95`, confirmado como `head_sha` da branch `master`. Não rodei testes ou builds localmente.

## Resultado do CI no SHA exato

- O workflow [Continuous integration #48765916155](https://github.com/libp2p/rust-libp2p/actions/runs/48765916155) foi um evento `push` em `master` e terminou em `failure` no SHA exato.
- O job [Test libp2p-relay](https://github.com/libp2p/rust-libp2p/actions/runs/48765916155/job/149917635955) terminou `success` no runner `ubuntu-latest`, incluindo a etapa “Run all tests”. O workflow fixa essa etapa como `cargo test --package "$CRATE" --all-features`. [Workflow no SHA](https://github.com/libp2p/rust-libp2p/blob/7105dc9163976f9e748880f6b31a1c8e0bd3fa95/.github/workflows/ci.yml#L18-L46). Como o novo teste de fronteira está em `protocols/relay/tests/lib.rs`, o pacote executou a suíte que o contém.
- O job [Test libp2p-kad](https://github.com/libp2p/rust-libp2p/actions/runs/48765916155/job/149917635770) também terminou `success`; isso é resultado do pacote, não cobertura individual de cada achado P140–P144.
- O único job vermelho observado no workflow de integração contínua foi [cargo-deny](https://github.com/libp2p/rust-libp2p/actions/runs/48765916155/job/149917460622). As anotações da API não apresentam diagnóstico. O endpoint de logs retornou HTTP 403 (“Must have admin rights to Repository”), portanto não foi possível identificar a causa e não a atribuo ao patch do relay.
- O workflow separado [Interoperability Testing #48765916100](https://github.com/libp2p/rust-libp2p/actions/runs/48765916100) terminou `failure`: os jobs [native](https://github.com/libp2p/rust-libp2p/actions/runs/48765916100/job/149917750944) e [hole-punch](https://github.com/libp2p/rust-libp2p/actions/runs/48765916100/job/149917751445) falharam; o job Chromium terminou `success`. As anotações públicas apontam saída 1, sem diagnóstico causal acessível nesta consulta.

## Efeito sobre P139/P213 e limites

O resultado do job `Test libp2p-relay` fortalece a evidência de que o teste de fronteira de circuitos passou no `master` consultado. Não transforma o workflow completo em verde: `cargo-deny` e dois jobs de interoperabilidade falharam, com causa não determinada para o primeiro e detalhe insuficiente para atribuir os demais ao limite revisado.

O `v0.57.1` continua marcado como último release oficial; nele, reservas e circuitos por peer ainda permitem N+1. Em `master`, circuitos usa `>=`, tem teste-fonte e o job do pacote passou; reservas continuam usando `>` e não têm teste de fronteira localizado. Logo, só o desvio de circuitos recebeu correção/teste no branch, ainda não em release. Nenhum teste foi executado por esta auditoria; os resultados acima são do CI upstream.

Sem mudança de nota, seleção ou adoção. A00 continua pendente.
