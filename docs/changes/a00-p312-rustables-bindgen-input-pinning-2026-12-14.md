# Registro de mudança — inputs de bindgen do rustables (P312)

- **Data:** 14/12/2026.
- **Objetivo:** explicitar os inputs do host que Cargo.lock não fixa para a FFI gerada por rustables.
- **Escopo:** rustables 0.8.8, bindgen 0.72.1, clang-sys 1.9.1, headers UAPI Linux e saída sys.rs em OUT_DIR; leitura estática.
- **Interfaces afetadas:** P292, P35, ficha FIPS, Etapa 00, candidatos, README e CHANGELOG; sem código, snapshot, arquitetura ou ADR.
- **Resultado:** o futuro recibo P35 deve ligar pacote/hash dos headers, versão/caminho/hash de libclang, BINDGEN_EXTRA_CLANG_ARGS e qualquer variante específica de alvo, além do hash do sys.rs ao lock/commit/alvo. Não se observou divergência entre hosts.
- **Limites:** nenhum sys.rs foi gerado ou comparado; comportamento ABI e compatibilidade não foram testados. P35 e Gate A00 permanecem pendentes.