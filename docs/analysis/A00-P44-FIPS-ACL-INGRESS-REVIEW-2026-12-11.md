# A00 P44 — ACL de ingresso e autorização de peers no FIPS

Data: 11/12/2026.

## Objetivo, escopo e aceite

Objetivo: detalhar o achado P14 sobre ACL de peer no FIPS e separar a política documentada default-allow dos casos em que uma configuração de ingresso pretendida pode não estar carregada.

Escopo: leitura estática do FIPS v0.5.3 no commit `f4a5b4a8e61e340e6be7551608109a5c399f8353`: parser e avaliador da ACL, inicialização/reload, decisões de conexão de entrada/saída, testes presentes no código e a referência de segurança upstream. O clone correspondente ficou fora deste repositório, limpo, fixado no SHA e não foi executado.

Aceite: reconstruir a precedência das regras, documentar o modo necessário para uma allowlist estrita, distinguir arquivo ausente de arquivo ilegível na primeira carga e em recargas posteriores, e localizar a posição do gate no handshake. Não executar build, teste, daemon ou tráfego de rede.

## Evidências

| Área | Evidência | Conclusão limitada |
|---|---|---|
| Precedência | `PeerAcl::check` avalia primeiro `peers.allow`/`ALL`, depois `peers.deny`/`ALL`, e por fim retorna `DefaultAllow`. O arquivo de segurança upstream descreve a mesma ordem. [Código](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/acl.rs#L336-L378) · [Guia](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/docs/reference/security.md#L210-L242) | A regra é default-allow de forma explícita. Uma entrada allow também prevalece sobre entrada deny para o mesmo peer. |
| Allowlist estrita | A documentação diz que `peers.allow` sozinho não é exclusivo; para bloquear todos os não listados é necessário escrever `ALL` em `peers.deny`. O teste `test_acl_allowlist_miss_falls_through_to_default_allow` fixa essa semântica. [Teste](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/acl.rs#L1268-L1288) | Não tratar “há entradas na allowlist” como sinônimo de ingresso fechado. `effective_mode` e `default_decision` são campos separados; em ACL com allow entries e sem deny-all, o default continua `allow`. |
| Arquivos ausentes | O loader trata `NotFound` como ACL vazia. `test_acl_missing_files_default_open` e a matriz de estado registram modo `default_open` com decisão `allow`. [Loader e testes](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/acl.rs#L404-L423) · [Teste](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/acl.rs#L1218-L1234) | Instalação sem arquivos ACL permite peers não listados. O guia upstream apresenta isso como postura configurável, não como falha escondida. |
| Arquivo ilegível na inicialização | Se a primeira leitura de qualquer arquivo configurado falha, `PeerAclReloader` registra erro, publica `PeerAcl::new()` e arma retry (`retry_pending = true`). Como essa ACL vazia retorna `DefaultAllow`, o código permite peers sem regra até uma recarga bem-sucedida; `status.stale` representa o estado de retry. [Construtor e estado](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/acl.rs#L626-L657) | Há uma janela de fail-open por erro de leitura no primeiro carregamento. O trecho não informa sua duração real nem comprova quando a primeira recarga ocorre em cada execução. |
| Erro em recarga posterior | Depois de haver snapshot, o caminho `hold_snapshot` preserva a ACL carregada, marca retry e não publica a política vazia. [Retenção](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/acl.rs#L621-L635) | A política durante erro de reload difere do erro inicial: mantém o último snapshot válido. |
| Gate de conexão | A entrada processa Noise `msg1`, aprende a identidade do peer e então chama `authorize_peer` antes de `PeerEvent::Authorized`, alocação do índice e envio de `msg2`. Saídas verificam no início de `initiate_connection_from` e novamente no handshake de saída. [Entrada](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/handlers/handshake.rs#L699-L742) · [Gate de entrada](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/handlers/handshake.rs#L1281-L1297) · [Saída](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/lifecycle/mod.rs#L599-L625) | O gate é baseado na identidade obtida no protocolo criptográfico; não evita o processamento criptográfico inicial do `msg1`. Para peer negado, os trechos consultados não mostram alocação do índice nem envio de `msg2` após a rejeição. |
| Caminhos por SO | O código usa `/etc/fips` em Linux/Unix, `/usr/local/etc/fips` em macOS/FreeBSD e `C:\ProgramData\fips` no Windows. Em macOS/FreeBSD avisa se encontra arquivos legados em `/etc/fips`, mas deixa de lê-los; o reloader oferece fallback de caminho legado no Windows. [Constantes e aviso](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/acl.rs#L22-L70) · [Fallback Windows](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/acl.rs#L111-L138) | Após migração, um `peers.deny` deixado no caminho antigo em macOS/FreeBSD não compõe a ACL efetiva; há aviso no startup. O efeito operacional depende de o operador migrar o arquivo e perceber o aviso. |

## Testes declarados no código e limite de evidência

Há testes unitários no módulo ACL para arquivos ausentes, allowlist sem `deny ALL`, regra `deny ALL`, precedência, matriz de status e retenção do último snapshot em erro de recarga. Os testes de permissão ilegível usam `#[cfg(unix)]`; o comentário local aponta lacuna Windows e que jobs rodando como root podem não exercer o caminho EACCES. A revisão estática não localizou teste dedicado à ACL ilegível já na construção inicial. [Testes ACL](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/acl.rs#L1190-L1370) · [Testes de reload/limites](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/acl.rs#L1512-L1665)

Os testes são evidência da cobertura escrita no commit, não de resultado executado. Nenhum foi rodado nesta revisão; não há observação de runtime, temporização da primeira recarga, configuração real dos instaladores ou tratamento operacional dos logs/status.

## Risco e classificação

A política default-allow é intencional e descrita na documentação upstream. Para Ideal Mesh, isso significa que autenticar a chave do peer não basta para declarar a malha privada: o perfil de ingresso precisa especificar e verificar autorização separadamente. Uma allowlist estrita exige `ALL` em `peers.deny`, com exceções em `peers.allow` devido à precedência allow-first.

O risco operacional mais forte encontrado é um ACL configurado, mas ilegível na primeira carga: o processo inicia com ACL vazia e permite o default até conseguir recarregar. A mudança de caminho de ACL em macOS/FreeBSD cria outro caso condicional se regras deny forem deixadas no caminho legado; o código emite aviso e a fonte consultada não confirma que o operador o verá. Isso é risco de postura/configuração, não vulnerabilidade confirmada. Recargas após um snapshot válido seguram o último estado lido, segundo a implementação examinada.

Para um protótipo de malha privada, exigir perfil explícito de `deny ALL` mais peers autorizados, política fail-closed de início se essa for a exigência do produto, e testes negativos em todos os SOs de destino para arquivo ausente, ilegível, caminho legado, recarga e revogação. A evidência atual não aprova adoção do FIPS nem valida runtime.

## Interfaces, decisão e pendências

- Nenhum arquivo upstream foi alterado ou importado; nenhum código, dependência, API Ideal Mesh ou configuração local foi modificada.
- Sem mudança arquitetural; ADRs, snapshots, SVG e atlas permanecem inalterados.
- Não executados: build, testes do candidato, daemon, handshake, fuzzing, benchmark ou teste de rede.
- A00 permanece PENDENTE; matriz N/D, sem nota, veto final, aprovação ou decisão de seleção.
- Revisão humana deve avaliar se a inicialização fail-open atende ao perfil pretendido e validar a experiência de configuração nos caminhos por plataforma antes de qualquer protótipo.
