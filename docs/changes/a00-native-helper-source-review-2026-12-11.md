# A00 P36 — auxiliares nativos

A revisão estática delimitou o caminho Go/Perl opcional do AWS-LC por AWS_LC_SYS_NO_PREGENERATED_SRC e os flags do CMake para testes/ferramenta/modificação de fonte. No Freenet, tikv-jemalloc-sys copia a fonte para OUT_DIR, passa uma versão explícita ao configure e tem make tests/make check condicionado a JEMALLOC_SYS_RUN_JEMALLOC_TESTS.

Relatório [P36](../analysis/A00-P36-NATIVE-HELPER-SOURCE-REVIEW-2026-12-11.md). A busca dirigida não encontrou comandos explícitos de download; isso não prova ausência de rede em ferramentas externas. Nenhum script, build ou teste foi executado, o ambiente efetivo de P25 não foi preservado, não houve mudança arquitetural e o gate A00 permanece pendente.
