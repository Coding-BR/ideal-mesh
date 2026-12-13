# Registro de mudança — origem provável dos arquivos `pregenerated/` de ring

Data: 13/12/2026. Etapa: A00, análise estática de archive Cargo.

P242 acrescenta a P236 a diferença de 55 segundos entre o commit `0.17.14.` e o registro do archive no crates.io, confirma o checksum oficial e inventaria o workflow público no commit fixado. O `build.rs` possui um modo que gera os caminhos/tipos encontrados; o manifest os inclui e o archive registra `dirty=true`. O workflow CI não publica crates.io, o que torna plausível a preparação local/manual, mas não identifica o comando, a árvore de trabalho ou os bytes gerados. P235 permanece sem equivalência completa para `ring`.

Arquivos atualizados: relatório P242, P236, README, CHANGELOG, ETAPA-00, MATRIZ e este registro. Contagens/hashes P235 preservados. Sem mudança de dependência, snapshot ou arquitetura. Nenhum teste, build ou script foi executado. Gate A00 permanece PENDENTE.
