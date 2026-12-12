# A00 P120 — crate `tun` Linux do FIPS

Data: 12/12/2026.

## Objetivo, escopo e aceite

**Objetivo:** fechar a revisão transitiva aberta em P119 para a criação, posse e uso do FD TUN Linux da versão realmente fixada, separando o caminho do Ideal Mesh das demais entradas públicas da dependência.

**Escopo:** FIPS v0.5.3 no commit `f4a5b4a8e61e340e6be7551608109a5c399f8353`; crate `tun` 0.8.14, checksum Cargo `8bb55e468c585e02ef89ba7a1a9848871ac942dfc64547ad4d1166b0f61a98be`, commit upstream `d77c12a7f5536e3f72e668c5b00a4164d5acced2`; criação Linux em `platform/linux/device.rs`, configuração, wrappers POSIX de FD/leitura/escrita e chamada em `src/upper/tun.rs`. Leitura estática de código e testes-fonte. Sem build, teste, Miri, sanitizer, interface TUN ou tráfego.

**Riscos do método:** a árvore Cargo extraída localmente foi correlacionada ao pacote por versão, checksum do lockfile e metadata VCS; nenhuma syscall foi observada. O efeito da API `raw_fd` não foi reproduzido. Não inferir reachability remota a partir de uma configuração de biblioteca local.

**Interfaces e impacto:** `tun::Configuration`, `tun::create`, `raw_fd`, `tun_name`, `ifreq`, `open`, `ioctl`, `Fd`, `Read`/`Write` e `TunDevice`. Sem alteração de código, protocolo ou arquitetura do Ideal Mesh.

**Aceite:** confirmar flags/ownership no caminho efetivamente usado; revisar limites de `ifreq` na fronteira unsafe; dizer se uma discrepância transitiva é alcançável pela chamada do FIPS; preservar o achado P119 sobre o `dup` próprio.

## Evidências

| Fronteira | Evidência estática | Conclusão limitada |
|---|---|---|
| Versão e chamada em produção | `Cargo.lock` fixa `tun` 0.8.14 e o checksum acima. O FIPS usa `Configuration::default()`, define nome, camada L3 e MTU, e chama `tun::create`; não configura `raw_fd`. | A análise corresponde à versão usada pelo perfil auditado. Não foi encontrado caminho do FIPS que use a alternativa `raw_fd` da crate. |
| Criação normal e CLOEXEC | Fora do ramo `raw_fd`, a crate converte o nome para `CString`, rejeita nome com NUL e nome cujo terminador excede `IFNAMSIZ`, zera `ifreq` e copia o nome limitado. Abre `/dev/net/tun` com `O_RDWR | O_CLOEXEC`; o socket de controle usa `SOCK_CLOEXEC`. Retorno negativo passa por `Fd::new`; falha posterior descarta os wrappers RAII. | O FD TUN e o FD de controle criados no caminho usado começam com close-on-exec. Isso não muda o achado P119: o `dup` próprio do writer produz outro FD sem essa flag. |
| Ownership e I/O POSIX | A crate guarda o TUN FD em `Fd`, compartilhado por `Arc` entre reader/writer; `Drop` fecha quando a última posse termina. `read`/`write` recebem fatias válidas, retornam erro para syscall negativa e convertem apenas o resultado não negativo. Embora o manifesto habilite a feature `async`, o FIPS chama `tun::create` e não usa `AsyncDevice`/`create_as_async`. | Não foi identificada dupla posse ou discrepância de comprimento nos wrappers usados. `set_nonblock` não está no call path observado. Recepção sem sinal de truncagem e MTU permanecem nos recortes P60/P61; não são reabertos aqui. |
| Ramo público `raw_fd` e nome | Esse ramo aceita `raw_fd`, copia `config.tun_name` sem validar comprimento e retorna o `Device`. Depois, `request()` zera um `ifreq` e chama `copy_nonoverlapping` com `self.tun_name.len()` para `req.ifr_name`, campo fixo `IFNAMSIZ`; métodos como `set_address` chamam `request()`. | Se um consumidor adotar um FD com `tun_name` suficientemente longo para ultrapassar o objeto `ifreq`, a cópia escreve fora do destino e viola o contrato de `copy_nonoverlapping`; nomes acima do limite do campo já alcançam a área union. É um defeito condicional da API da dependência, com potencial de comportamento indefinido/corrupção local. O Ideal Mesh não configura `raw_fd`, e a criação normal valida o nome antes do ioctl; não foi demonstrada reachability pelo FIPS. |
| Testes-fonte | Os testes vistos em `platform/posix/fd.rs` e `split.rs` cobrem polling/timeout com pipes. Não há teste de `raw_fd` com nome excessivo nem teste Linux de `request()` na fonte examinada. Foram somente lidos. | A condição específica não tem cobertura visível nesses arquivos. Nenhum teste foi executado. |

## Resultado e classificação

**Achado transitivo condicional: cópia sem limite no caminho `raw_fd` da crate `tun` 0.8.14.** `Configuration::raw_fd` e `Configuration::tun_name` são interfaces públicas. O construtor do ramo `raw_fd` guarda qualquer comprimento de nome, mas `request()` copia esse comprimento para a representação fixa `ifreq`. Um consumidor que combine FD adotado, nome arbitrariamente longo e uma operação que invoque `request()` pode provocar uma escrita fora do objeto. A recomendação é validar o nome também no ramo `raw_fd` e manter a cópia limitada ao tamanho do campo.

O caminho atual do Ideal Mesh não aciona essa condição: cria a interface pelo caminho normal, no qual `tun_name` é convertido e limitado antes da cópia, e não define `raw_fd`. Portanto, P120 registra um defeito da API pública da dependência, não um bypass remoto ou achado alcançável pela configuração TUN atual do FIPS. A condição não foi reproduzida e não recebeu classificação de severidade.

No mesmo caminho normal, os dois FDs criados pela crate recebem CLOEXEC e são fechados por RAII. O FD duplicado pelo código próprio continua sendo a exceção já registrada em P119.

## Limites e próximos passos

- Restrito à crate `tun` 0.8.14 e ao alvo Linux. Outras plataformas e versões não foram extrapoladas.
- Sem build, testes, Miri, sanitizer, syscall, processo filho, TUN real ou tráfego.
- Pedir correção upstream para validar `tun_name` ao adotar `raw_fd`, antes de `request()` poder ser chamado; adicionar teste de limite ao método que constrói `ifreq`.
- Para o Ideal Mesh, corrigir separadamente o `dup` próprio com close-on-exec atômico (P119). Não copiar a chamada no-code sem revisão de upstream.
- Matriz N/D, revisão humana, fallback e decisão de seleção continuam pendentes; gate A00 PENDENTE.
- Sem mudança de arquitetura; ADRs e snapshots mantidos.

## Fontes fixadas

- [Lockfile FIPS no SHA auditado](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/Cargo.lock#L3740-L3759)
- [Chamada TUN do FIPS](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/upper/tun.rs#L312-L328)
- [Criação Linux, validação do nome, CLOEXEC e `request()` em `tun` 0.8.14](https://github.com/meh/rust-tun/blob/d77c12a7f5536e3f72e668c5b00a4164d5acced2/src/platform/linux/device.rs#L60-L169)
- [Configuração pública `raw_fd`/`tun_name` em `tun` 0.8.14](https://github.com/meh/rust-tun/blob/d77c12a7f5536e3f72e668c5b00a4164d5acced2/src/configuration.rs#L82-L160)
- [Leitura/escrita POSIX e ownership por `Arc` em `tun` 0.8.14](https://github.com/meh/rust-tun/blob/d77c12a7f5536e3f72e668c5b00a4164d5acced2/src/platform/posix/split.rs)
- [Contrato de destino de `ptr::copy_nonoverlapping`](https://doc.rust-lang.org/std/ptr/fn.copy_nonoverlapping.html)
- [P119 — FD writer TUN próprio](A00-P119-FIPS-LINUX-TUN-WRITER-FD-REVIEW-2026-12-12.md)
