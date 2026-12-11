# A00 P15 — revisão de controle local e API: FIPS, Freenet e rust-libp2p

Data: 11/12/2026
Estado: revisão estática complementar; sem build, teste, rede ou exploração.

## Fontes e método

- FIPS v0.5.3, Freenet core v0.2.176 e rust-libp2p v0.57.1, nos SHAs registrados em P0/P14.
- Escopo: superfície local de administração/API, padrão de bind, fronteira de acesso por usuário/processo e tokens observados.
- Esta leitura não é auditoria completa de todas as operações HTTP, grants, contratos ou protocolos. Não foram atribuídas notas.

## Evidências

### FIPS — control socket e API nativa

O control socket vem habilitado por padrão e oferece consultas e comandos que alteram o estado do nó, incluindo connect e disconnect. O parser compartilhado lê JSON e encaminha o pedido; nos trechos percorridos não há desafio ou credencial no protocolo.

- **Unix:** o socket fica protegido pelo acesso do sistema de arquivos, com grupo fips e modo 0770; o diretório gerenciado usa 0750. Isso delega autorização à conta/grupo local, não a uma identidade de aplicação do Ideal Mesh. [Bind e permissão Unix](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/utils/sockbind.rs#L20-L61), [modo final](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/utils/sockbind.rs#L115-L127), [aceitação local](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/control/mod.rs#L135-L200).
- **Windows:** o listener usa 127.0.0.1. O próprio código registra que qualquer usuário local pode conectar e que não há ACL de sistema de arquivos nessa porta; não foi encontrado handshake de autenticação por usuário. [Listener Windows](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/control/mod.rs#L219-L301).
- **Comandos:** a interface inclui operações mutáveis, então acesso ao socket representa autoridade administrativa sobre o daemon. [Despacho de comandos](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/control/commands.rs#L1-L55), [protocolo comum](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/control/mod.rs#L40-L112).

A API nativa de datagramas é separada e desligada por padrão. A configuração adverte que qualquer processo que abra seu socket pode enviar tráfego sob a identidade do nó e receber tráfego mesh. Seu protocolo e autenticação de ponta a ponta não foram revisados em P15. [Configuração da API nativa](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/config/node.rs#L960-L975).

### Freenet — HTTP/WebSocket client API

O servidor HTTP/WebSocket é uma superfície local privilegiada, distinta do transporte P2P. O padrão é loopback; a documentação alerta que qualquer origem que alcance o endereço/porta pode ler e alterar estado de contratos, identidades e chaves. A configuração de bind não transforma o API em protocolo autenticado de peer. [Bind e impacto declarados](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/config.rs#L4995-L5017).

Para um bind não-loopback, a camada de rede limita fontes a loopback, RFC1918/ULA e CIDRs adicionais configurados; isso é uma fronteira por endereço, não autenticação por usuário. Configurar CIDRs pode também alargar o bind, e deve ser tratado como decisão de exposição. [CIDRs e comportamento de bind](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/config.rs#L5055-L5086), [filtro no servidor](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/server.rs#L1056-L1071).

O modo hospedado é opt-in e desligado por padrão. Desligado, userToken é ignorado e toda conexão fica no contexto single-user; por isso um processo local (ou fonte de rede autorizada após mudar o bind) compartilha o acesso daquele nó. Ligado, o token separa contexto por usuário e é obrigatório para o client API WebSocket, mas o nó só o aceita se o salto até o nó vier de loopback com X-Forwarded-Proto: https, como evidência de um proxy TLS na mesma máquina. Tokens apresentados fora disso são recusados; a proteção do trecho navegador→proxy depende da configuração do proxy. [Configuração e advertências de hosted mode](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/config.rs#L5088-L5128), [regra de token](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/client_events/websocket.rs#L1202-L1239), [recusa do WebSocket tokenless em hosted mode](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/client_events/websocket.rs#L1554-L1582).

P15 não rastreia todos os tokens de origem de contrato, grants nativos, rotas HTTP de permissão, escopos de cada operação ou revogação de sessão. Esses itens continuam N/D para os requisitos de IPC/API autorizado do Ideal Mesh.

### rust-libp2p — superfície da biblioteca

rust-libp2p é uma biblioteca de transporte e protocolos P2P; não foi encontrada nela uma API de administração de daemon equivalente ao control socket do FIPS ou à client API do Freenet. O recurso UDS é um transporte; a política do processo local e qualquer protocolo administrativo cabem ao aplicativo consumidor. A cadeia de builder exige um transporte autenticado/multiplexado, mas isso autentica o canal P2P, não usuários locais. [Recurso UDS](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/libp2p/Cargo.toml#L84-L87), [contrato do builder](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/libp2p/src/builder/phase.rs#L115-L130). A implementação de IPC da aplicação não foi auditada.

## Relação com requisitos Ideal Mesh

- **IPC autenticado e autorizado por operação:** parcialmente delimitado no FIPS, por permissões Unix de grupo; Windows restringe a loopback, mas não distingue usuários locais. Freenet mantém o client API em loopback por padrão e tem modo hospedado com token; fora desse modo, o nó é single-user. Nenhuma dessas evidências demonstra o modelo final de capabilities do Ideal Mesh.
- **API exposta na rede:** no Freenet, o alcance e o filtro de fonte dependem do bind/CIDRs; o aviso do código atribui acesso a estado e chaves a qualquer origem que alcance a porta. Modo hosted exige token de usuário e proxy TLS local, mas não foi feita auditoria completa do proxy nem de cada rota.
- **rust-libp2p:** não fornece por si só painel/API local de daemon. UDS não substitui autorização de processo.
- **Identidade Mesh Names, capacidades, auditoria por operação, revogação de grants e proteção de sessão entre processos:** N/D.

## Encaminhamento

Separar três decisões na arquitetura do Ideal Mesh: (1) quem pode abrir o IPC local, (2) quais operações cada identidade local pode executar, e (3) quais operações uma conexão remota pode solicitar. Um bind loopback ou uma permissão de grupo é uma fronteira de implantação, não substitui sozinho política de serviço e capacidade.

Este registro não altera requisitos, arquitetura ou código e não aprova nenhum candidato.

## Limites

Leitura estática de arquivos selecionados nos commits P0. Sem testes, build, análise dinâmica, validação de configuração em SOs, avaliação de todas as rotas/token lifetimes nem teste do reverse proxy. A matriz de notas continua N/D.