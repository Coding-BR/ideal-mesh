# ADR-0010 — FFI da sonda Android

Status — aceito para a ferramenta local de diagnóstico, 16/12/2026.

O ensaio P493 precisa validar o empacotamento de código Rust para Android. A sonda P495 usa a classe de sistema `android.app.NativeActivity` e as funções públicas do NDK para desenhar uma tela de diagnóstico. A FFI fica isolada na ferramenta e segue os layouts de `native_activity.h` e `native_window.h` do NDK.

A sonda não implementa transporte, autenticação ou código do protocolo. Não concede permissões de rede. O uso desses adaptadores no produto e a escolha da fundação continuam sujeitos à revisão do titular e ao processo A00.

Foi descartada uma camada própria em Java para manter a ferramenta em Rust. Para reverter, remover a sonda e este ADR, preservando o histórico no Git.

Referências — cabeçalhos `native_activity.h` e `native_window.h` do NDK e [implementação de NativeActivity no Android](https://android.googlesource.com/platform/frameworks/base/+/HEAD/core/java/android/app/NativeActivity.java).
