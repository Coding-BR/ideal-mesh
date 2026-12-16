# P492 — sessão autenticada FIPS

A [fixture](p492_authenticated_tests.rs) testa a sessão após handshake com chaves sintéticas. Inclui replay antigo após avanço, tag inválida, AAD incorreto e verificação do maior counter. O caminho com AAD usa a API de sessão, sem executar o worker FMP.

## Verificação local

```sh
cargo test --locked -p mesh-lab-observe --test authenticated_fixture_mock
```

O teste local compila a fixture com um substituto por referências em memória. Ele verifica a lógica do ensaio e não valida criptografia.

## Montagem na bancada autorizada

Após aceite P35, em checkout descartável do SHA FIPS `f4a5b4a8e61e340e6be7551608109a5c399f8353`, copie a fixture para `src/noise/tests/p492_authenticated_tests.rs`. Acrescente ao fim de `src/noise/tests.rs` a declaração de módulo de teste `mod p492_authenticated_tests;`. Registre os hashes da fixture e das alterações no plano e no recibo.

Execute a suíte filtrada em ARM32 e em controle 64-bit com toolchain e runner aprovados

```sh
cargo test --locked --lib --target armv7-unknown-linux-gnueabihf p492_authenticated_tests -- --nocapture
```

O pin pode falhar na rejeição de replay em ARM32. A execução real, a verificação do alvo e o controle do worker FMP seguem pendentes. A fixture não cobre o handshake completo ou a transição de sessão por rekey.
