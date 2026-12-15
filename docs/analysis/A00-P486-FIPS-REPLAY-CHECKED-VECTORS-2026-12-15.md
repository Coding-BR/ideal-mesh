# A00 P486 — precondições dos vetores de replay

## Evidência estática

No pin FIPS v0.5.3, [ReplayWindow](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/noise/replay.rs) rejeita u64::MAX em check. A implementação de accept indexa a bitmap diretamente para contadores anteriores e não verifica se a distância cabe na janela. Os caminhos [Noise e FMP](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/noise/session.rs) verificam o contador, autenticam o ciphertext e só então chamam accept.

O vetor P472 de chamada antiga direta e o limite que aceita u64::MAX exercitam entradas fora desse fluxo. Em particular, uma distância antiga grande pode produzir índice fora da bitmap em 64 bits. O resultado sintético da versão 1 não representa uma obrigação da API do pin para tais chamadas.

## Versão 2

O [gerador](../../tools/mesh-lab-observe/tests/fixtures/p292_replay_vectors_v2.rs) exige check positivo imediatamente antes de accept. A [fixture](../../tools/mesh-lab-observe/tests/fixtures/p292-fips-replay-v2.json) cobre duplicatas, borda de janela, distância acima de 32 bits, avanço grande e limite u64. O ensaio recusa sequências inválidas antes de criar o adaptador e deixa de chamar accept quando o adaptador rejeita o contador.

O adaptador de estado não autentica mensagens. A sequência real precisa de testes Noise/FMP com ciphertext e AAD válidos, além de controles negativos de autenticação. A versão 1 fica disponível como modelo sintético histórico.

Execute a suíte local com cargo test --locked -p mesh-lab-observe --test replay_vectors. O teste do candidato no pin exige autorização e bancada P35. O resultado sintético não fecha P292-FIP-01 ou A00.
