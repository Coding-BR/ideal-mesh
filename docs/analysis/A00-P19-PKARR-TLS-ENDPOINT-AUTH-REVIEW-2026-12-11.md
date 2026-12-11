# A00 P19 — autenticação TLS de endpoints PKARR

Data: 11/12/2026
Estado: rastreamento estático parcial no release `v9.0.0`; sem nota, adoção ou mudança arquitetural. Gate A00 pendente.

## Escopo

P19 complementa P17. Segue a feature TLS opcional do PKARR desde os registros HTTPS/SVCB assinados até a validação de certificado Raw Public Key (RPK), examinando como ela se compara à identidade e autenticação de serviço do Ideal Mesh. SHA upstream: `345230027f17b94a322df385d8ce7b3dac294de3`.

Fontes fixadas: [spec TLS](https://github.com/Pubky/pkarr/blob/345230027f17b94a322df385d8ce7b3dac294de3/design/tls.md), [feature Cargo](https://github.com/Pubky/pkarr/blob/345230027f17b94a322df385d8ce7b3dac294de3/pkarr/Cargo.toml), [verificador/servidor Rust](https://github.com/Pubky/pkarr/blob/345230027f17b94a322df385d8ce7b3dac294de3/pkarr/src/extra/tls.rs), [resolução de endpoints](https://github.com/Pubky/pkarr/blob/345230027f17b94a322df385d8ce7b3dac294de3/pkarr/src/extra/endpoints/mod.rs), [estrutura de endpoint](https://github.com/Pubky/pkarr/blob/345230027f17b94a322df385d8ce7b3dac294de3/pkarr/src/extra/endpoints/endpoint.rs), [integração Reqwest](https://github.com/Pubky/pkarr/blob/345230027f17b94a322df385d8ce7b3dac294de3/pkarr/src/extra/reqwest.rs), [exemplo de servidor](https://github.com/Pubky/pkarr/blob/345230027f17b94a322df385d8ce7b3dac294de3/pkarr/examples/http-serve.rs) e [testes de chaves](https://github.com/Pubky/pkarr/blob/345230027f17b94a322df385d8ce7b3dac294de3/pkarr/src/types/keys.rs).

## Caminho examinado

1. A feature `tls` habilita endpoints, conversão Ed25519/PKCS#8 e dependências `rustls`/`rustls-webpki`. A implementação é condicionada fora do alvo de navegador WASM. O default `full-client` habilita DHT e relays; TLS entra em composições opcionais, como `reqwest-builder`/`full`, não automaticamente em todo cliente PKARR. [Manifest e features](https://github.com/Pubky/pkarr/blob/345230027f17b94a322df385d8ce7b3dac294de3/pkarr/Cargo.toml#L102-L160), [gating do módulo](https://github.com/Pubky/pkarr/blob/345230027f17b94a322df385d8ce7b3dac294de3/pkarr/src/extra/mod.rs#L3-L10)
2. O cliente resolve `HTTPS` e `SVCB`; cada `Endpoint` mantém a chave pública do `SignedPacket` que publicou o registro. Resolução por chave PKARR pode seguir outros registros PKARR. [Resolução](https://github.com/Pubky/pkarr/blob/345230027f17b94a322df385d8ce7b3dac294de3/pkarr/src/extra/endpoints/mod.rs#L59-L96), [chave do endpoint](https://github.com/Pubky/pkarr/blob/345230027f17b94a322df385d8ce7b3dac294de3/pkarr/src/extra/endpoints/endpoint.rs#L73-L119)
3. No cliente, `CertVerifier` usa o hostname solicitado para resolver endpoints e compara o SPKI do certificado recebido com a chave pública derivada do endpoint PKARR. Certificados com intermediários são rejeitados; apenas a assinatura Ed25519 é anunciada. O registro assinado fornece o vínculo nome → chave; o handshake prova posse da chave privada correspondente. [Verificador](https://github.com/Pubky/pkarr/blob/345230027f17b94a322df385d8ce7b3dac294de3/pkarr/src/extra/tls.rs#L18-L115)
4. O servidor pode criar um certificado RPK e `rustls::ServerConfig` a partir de `Keypair`. O exemplo usa o mesmo `Keypair` para assinar os registros HTTPS/A/AAAA e configurar TLS passthrough. A configuração do cliente e do servidor chama `with_no_client_auth`; esse caminho autentica o servidor, não o cliente. [Configuração RPK](https://github.com/Pubky/pkarr/blob/345230027f17b94a322df385d8ce7b3dac294de3/pkarr/src/extra/tls.rs#L128-L187), [exemplo](https://github.com/Pubky/pkarr/blob/345230027f17b94a322df385d8ce7b3dac294de3/pkarr/examples/http-serve.rs#L36-L53)
5. A conversão `From<Client> for reqwest::ClientBuilder` instala tanto o resolver PKARR quanto a configuração RPK. Clientes que precisam de TLS convencional/nomes ICANN ou outro comportamento terão de compor a configuração apropriada; o helper é específico para endpoints PKARR. [Integração Reqwest](https://github.com/Pubky/pkarr/blob/345230027f17b94a322df385d8ce7b3dac294de3/pkarr/src/extra/reqwest.rs#L46-L59), [limites de compatibilidade da spec](https://github.com/Pubky/pkarr/blob/345230027f17b94a322df385d8ce7b3dac294de3/design/tls.md#L7-L23)

## Limites e riscos a investigar

- A feature é opcional e não está no conjunto default de rede. O produto consumidor precisa habilitá-la e realmente usar o verificador no transporte usado.
- Não há autenticação mútua nesse helper. Ele não estabelece a identidade do cliente, grants por aplicação, autorização de método/operação, isolamento IPC ou política de admissão de peers.
- O exemplo reutiliza a mesma chave Ed25519 para assinar registros e autenticar o servidor TLS. A separação/rotação/revogação de chaves e o impacto de comprometimento dessa chave não aparecem definidos neste escopo.
- O verificador executa resolução de endpoints de forma síncrona com `block_on` durante a validação do certificado. O comentário no código registra que o cache de `SignedPacket` pode ter mudado desde a resolução inicial e aponta um TODO relacionado a configuração TLS por conexão no Reqwest. Latência, interação com runtimes assíncronos, coerência com TTL/rotação e fail-closed precisam de prova dinâmica; não foram classificados como defeito nesta leitura.
- A spec prevê fallback de compatibilidade por domínio ICANN com certificado TLS tradicional para clientes sem RPK. Essa alternativa conserva dependência de DNS/PKI convencional e não funciona como autenticação auto-certificável offline.
- `tls.rs` não contém módulo de testes. `keys.rs` tem testes de conversão PKCS#8/RPK e `endpoints` tem testes de parsing/resolução, mas os trechos encontrados não demonstram testes de handshake positivo/negativo do `CertVerifier`. Os testes-fonte não foram executados.

## Relação com o Ideal Mesh

Esta feature muda a conclusão estreita de P17: além de registros autenticados, o repositório implementa um caminho opcional de autenticação criptográfica do servidor TLS contra a chave do endpoint PKARR. É evidência positiva para identidade de servidor de uma aplicação que adote a feature e esse transporte. Não substitui o contrato completo de identidade do Ideal Mesh: autenticação bilateral de peers, autorização por operação, chaves de papéis separados, rotação/revogação/recuperação e integração consistente entre nomes, transporte e grants continuam N/D.

Próxima verificação de laboratório, depois do gate aplicável: handshake com chave e registro correspondentes; falha com SPKI errado, host sem registro e registro inválido; atualização/rotação durante cache válido e expirado; encaminhamento de endpoint; compatibilidade com clientes RPK e TLS convencional; comportamento assíncrono sob timeout. Não executar em rede pública.

Sem nota ou adoção. Nenhum código foi integrado. Somente documentação e índices; sem mudança normativa ou arquitetural. Leitura estática de código, configuração e testes-fonte; sem build, teste, tráfego de rede, benchmark ou revisão criptográfica humana. Gate A00 permanece pendente.
