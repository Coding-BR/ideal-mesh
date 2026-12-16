# P495 — sonda Android nativa

- **Objetivo** — verificar o caminho de compilação e empacotamento de uma atividade Android Rust para o plano P493.
- **Escopo** — ferramenta local sem rede, permissões, identidade ou runtime do protocolo. A atividade exibe seu estado de diagnóstico.
- **Riscos** — empacotar não comprova execução em aparelho. A FFI segue o ABI do NDK e exige validação no dispositivo.
- **Interfaces** — `NativeActivity` e `ANativeWindow` isolados na sonda, conforme ADR-0010.
- **Aceite** — testar o desenho em memória, compilar para AArch64 e inspecionar o APK e o manifesto.
- **Arquitetura** — sem mudança no runtime, nos snapshots ou na decisão A00.
- **Reversão** — remover a sonda, o ADR e as referências.

## Evidências

O build Rust para `aarch64-linux-android` passou com NDK 27.1.12297006 e API mínima 21. A biblioteca exportou `ANativeActivity_onCreate` e os segmentos LOAD apresentaram alinhamento `0x4000`. O APK compilado com SDK 35 passou no zipalign e foi identificado pelo aapt2 como `arm64-v8a`, sem permissões solicitadas.

Em um aparelho conectado ao ADB, com API 36 e ABI arm64, o APK de depuração foi assinado localmente com uma chave de depuração existente. A assinatura foi verificada. A instalação e a abertura passaram, e o marcador privado da sonda retornou `frame_rendered`. A sonda foi removida ao final. As tentativas iniciais consultaram o caminho incorreto do marcador e não comprovaram o desenho. A última execução leu o caminho correto.

O SHA-256 do APK de depuração local foi `EEBBFAB1CC4A115E9B3DF5556A4E428144E73366A68AB0C3F6E0FB7AD4808557`. O APK e a chave não são publicados. Os dois testes unitários do desenho passaram em Linux. Formatação e Clippy para host e Android passaram.

O ensaio não abriu sockets nem verificou comunicação PC–Android. P35, A00 e a autorização específica de rede continuam pendentes conforme P493. Sem mudança no runtime.
