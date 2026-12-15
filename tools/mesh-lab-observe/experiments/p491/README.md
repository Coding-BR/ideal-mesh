# P491 — regressão de estado FIPS

A [fonte de teste](fips_replay.rs) usa a API pública `fips::noise::ReplayWindow` do [pin v0.5.3](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/noise/mod.rs). O [manifesto do pin](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/Cargo.toml) define o nome da biblioteca como `fips`.

## Ensaio local

```sh
cargo test --locked -p mesh-lab-observe --test fips_replay_adapter
```

O teste local fornece uma API sintética e injeta falhas de conversão de 32 bits para verificar a sensibilidade das regressões. A CI também executa esse substituto em ARM32 emulado.

## Uso após autorização P35

Em um checkout descartável do SHA `f4a5b4a8e61e340e6be7551608109a5c399f8353`, o operador pode copiar a fonte como `tests/p491_fips_replay.rs`. Registre o hash da fonte e a alteração prevista no plano e no recibo. O checkout, a mídia, a toolchain, o alvo e o bloqueio de saída precisam de revisão prévia.

Com o runner ARM32 aprovado e configurado, execute o teste nesse checkout

```sh
P35_EXPECT_TARGET_ARCH=arm P35_EXPECT_POINTER_WIDTH=32 cargo test --locked --target armv7-unknown-linux-gnueabihf --test p491_fips_replay -- --nocapture
```

Repita no alvo 64-bit de controle com `P35_EXPECT_TARGET_ARCH=x86_64` e `P35_EXPECT_POINTER_WIDTH=64`. Preserve logs, alvo, versão da toolchain e códigos de saída. O pin pode falhar nas regressões de narrowing em ARM32. Uma correção revisada precisa de recibo próprio.

O ensaio cobre estado da janela. Os caminhos autenticados Noise/FMP de P292-FIP-01 e os demais casos exigem evidências separadas. O aceite P35 e a decisão A00 continuam pendentes.
