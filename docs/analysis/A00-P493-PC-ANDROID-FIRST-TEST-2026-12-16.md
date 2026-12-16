# P493 — primeiro teste PC e Android

Proposta para revisão do titular em 16/12/2026. O objetivo é trocar uma mensagem sintética nos dois sentidos entre um PC e um smartphone Android na mesma LAN. O escopo G1 proposto em P419 continua com dois peers Linux. O marco móvel histórico M1 inclui dois PCs e smartphone e permanece por cumprir.

**Atualização P500** — o titular escolheu priorizar o piloto PC–Android após A00 e o aceite P35, antes do aceite completo G1. A revisão de P419 e a autorização do ensaio de rede seguem pendentes. A sequência original abaixo fica preservada como proposta histórica. [Decisão](../changes/a00-p500-owner-pc-android-sequence-2026-12-16.md).

## Sequência proposta

1. Concluir A00 e obter aceite da bancada P35 e das decisões G1. Registrar a escolha da fundação e a revisão independente.
2. Demonstrar identidade e transporte autenticados entre dois peers Linux no escopo aprovado.
3. Definir com o titular se o ensaio PC–Android será uma extensão de G1 ou um marco posterior. A proposta é um cliente Android em primeiro plano e um processo de teste no PC.
4. Após autorização do marco móvel, integrar o código Rust aprovado ao aplicativo Android e executar a matriz abaixo. A etapa não inclui descoberta automática completa, relay, WAN ou serviço permanente.
5. Expandir para dois PCs e smartphone e descoberta local para verificar o marco M1 completo.

## Interface Android proposta

A biblioteca Rust expõe uma interface nativa pequena para iniciar e encerrar a sessão de teste e entregar eventos de conexão, recebimento e falha. A integração Android usa NDK/JNI, com ciclo de vida explícito e sem segredos em logs. O aplicativo pede permissão de rede local quando exigida pelo SDK alvo e respeita a recusa. O primeiro ensaio usa endereço informado pelo operador e não exige microfone. A interface gráfica e o adaptador de plataforma dependem de decisão de arquitetura para qualquer código fora de Rust.

Fontes oficiais consultadas em 16/12/2026

- [Android NDK e JNI](https://developer.android.com/ndk/guides/jni-tips)
- [Permissão de rede local](https://developer.android.com/privacy-and-security/local-network-permission)
- [Permissões em tempo de execução](https://developer.android.com/training/permissions/requesting)

A documentação Android indica proteção de rede local para apps que visam SDK 37 ou superior. Para alvos até 36, a permissão INTERNET cobre acesso local conforme a orientação consultada. Fixar versão do sistema e SDK alvo no recibo e revalidar a documentação ao implementar.

## Matriz de aceite proposta

| Caso | Evidência esperada |
|---|---|
| PC → Android | Mensagem sintética recebida uma vez pelo celular, com confirmação local. |
| Android → PC | Resposta sintética recebida uma vez pelo PC. |
| Dispositivo não autorizado | Sessão recusada e nenhuma entrega de mensagem. |
| Mensagem alterada | Recusa sem entrega ao aplicativo. |
| Permissão negada ou revogada | Interface informa indisponibilidade e não tenta conectar até autorização. |
| Wi-Fi interrompido | Estado de desconexão visível; nova conexão exige autenticação. |
| Encerrar aplicativo | Sessão e recursos de rede liberados. |

Registrar modelos e versões dos dispositivos de teste, SDK/NDK, alvo Rust, commit, hashes, passos e resultados. Usar dados sintéticos e omitir endereços e chaves dos registros públicos. O teste PC–Android exige autorização específica de rede e ambiente; P35 e A00 continuam pendentes. Nenhum dispositivo foi conectado nesta análise.
