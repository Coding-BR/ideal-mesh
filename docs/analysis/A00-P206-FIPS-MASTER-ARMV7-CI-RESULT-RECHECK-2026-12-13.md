# A00 P206 — resultado do cross-check ARMv7 no FIPS `master`

Data: 13/12/2026.

## Objetivo e escopo

Completar a lacuna de evidência do P205: verificar se o CI público executou o job que declara `armv7-linux-androideabi` no mesmo SHA FIPS analisado. Consultei somente a API pública do GitHub e a definição do workflow; não executei build ou teste, e nenhum arquivo upstream foi alterado por esta revisão.

## Evidência

- O run [48923912973](https://github.com/jmcorgan/fips/actions/runs/48923912973) é evento `push`, tem `head_sha` `f89d36765d0e2acf028aea2e5a82481036c13052`, e terminou com conclusão `success`.
- O job [Android cross-check (aarch64, armv7)](https://github.com/jmcorgan/fips/actions/runs/48923912973/job/150476260476) e sua etapa “Clippy the library for Android” terminaram com `success`.
- No workflow fixado nesse mesmo SHA, o job instala `aarch64-linux-android,armv7-linux-androideabi` e executa `cargo ndk -t arm64-v8a -t armeabi-v7a clippy --lib -- -D warnings`. [Definição do job](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/.github/workflows/ci.yml#L386-L425).

## Resultado e limites

Há confirmação de que o código da biblioteca passou pelo cross-check Clippy para o alvo Android ARMv7 naquele SHA. Isso comprova cobertura de compilação/checagem estática do alvo no CI público. Não é execução em hardware/emulador, não roda os testes de `ReplayWindow`, não exercita o cenário de reaceitação e não demonstra que o comportamento de runtime foi mitigado. Portanto, a conclusão estática de P205 permanece pertinente.

O resultado não cobre o build OpenWrt Cortex-A7 declarado no script de empacotamento. Nenhum pacote ARM, teste de replay ou artefato de runtime foi inspecionado. Sem mudança de nota, adoção ou arquitetura; Gate A00 continua pendente.
