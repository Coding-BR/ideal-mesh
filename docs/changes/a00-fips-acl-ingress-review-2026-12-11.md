# A00 P44 — ACL de ingresso do FIPS

P44 rastreou a ACL do FIPS v0.5.3. A política é default-allow por projeto: `peers.allow` sozinho não cria uma lista estrita; `ALL` em `peers.deny` é necessário para negar peers não listados. O gate de entrada roda após processar Noise `msg1` e aprender a identidade, antes de alocar índice ou enviar `msg2`.

Correção de precisão: a primeira recarga é chamada no tick do rx loop, criado depois de `Node::start`; esse primeiro tick do Tokio é imediato, mas o `select!` prioriza filas antes do tick. `Node::start` inicializa transportes e inicia os dials estáticos antes de devolver o controle ao rx loop, então eles podem consultar o snapshot vazio inicial. O retry forçado roda em chamadas subsequentes mesmo sem mudança de mtime. A duração da janela depende da ordem/carga do runtime e não foi medida. Recargas posteriores preservam o último snapshot válido. Isso é risco operacional condicional, não vulnerabilidade confirmada; não houve execução dos testes nem do candidato.

Também foram inventariados testes `Node` de bloqueio em conexão de saída, ingresso após `msg1`, rejeição após reload em `msg2` e limpeza de registros. Eles chamam `reload_peer_acl()` explicitamente; não cobrem a primeira leitura ilegível nem o tick real de startup.

Relatório [P44](../analysis/A00-P44-FIPS-ACL-INGRESS-REVIEW-2026-12-11.md). Nenhuma alteração upstream, de código Ideal Mesh ou arquitetura; sem nota ou adoção; gate A00 pendente.
