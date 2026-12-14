# Registro de mudança — scripts nativos do build FIPS (P311)

- **Data:** 14/12/2026.
- **Objetivo:** identificar dependências do host introduzidas pelos scripts transitivos do perfil FIPS Linux.
- **Escopo:** grafo P218 e scripts pinados de rustables, bindgen/clang-sys, libdbus-sys, ring e secp256k1-sys; consulta às evidências P219/P231/P233/P242.
- **Interfaces afetadas:** P292, P35, ficha FIPS, Etapa 00, candidatos, README e CHANGELOG; sem mudança de código, arquitetura, snapshot ou ADR.
- **Resultado:** além do DBus/pkg-config e compilador C já registrados em P310, P35 deve provisionar libclang compartilhada e headers UAPI Linux para a geração bindgen de rustables. O archive registry de ring usa assembly pré-gerados no caminho Linux x86_64 padrão, sem Perl/NASM.
- **Limites:** análise estática parcial; não cobre todos os build scripts transitivos nem confirma o conteúdo da imagem/host P35. Não houve execução de build, script, teste ou benchmark.