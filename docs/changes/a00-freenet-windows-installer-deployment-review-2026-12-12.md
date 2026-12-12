# Registro de alteração — A00 P152

- **Objetivo:** revisar a autenticidade do instalador Windows Freenet e confirmar o script efetivamente servido.
- **Escopo:** documentos de auditoria A00; fonte Freenet apenas lida no commit fixado `b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac`; endpoint `https://freenet.org/install.ps1` consultado por HTTPS.
- **Resultado:** o conteúdo servido coincide byte a byte com o blob do source mirror `freenet/web` no commit implantado `5832f4d`. Sem OpenSSL 3, o manifesto Ed25519 não é verificado, mas os executáveis precisam passar Authenticode; versões legacy sem assinatura Authenticode exigem assinatura Ed verificada. `freenet.exe` tem vínculo de versão; não foi encontrada validação equivalente para `fdev.exe`, permitindo uma hipótese condicional de replay de artefato assinado antigo. O instalador não lê a `.sigset` híbrida do updater.
- **Riscos:** diferença de política entre bootstrap Windows, bootstrap shell e updater; ausência da verificação híbrida no bootstrap Windows; hipótese condicional de downgrade de `fdev.exe` se um artefato antigo assinado estiver disponível e o manifesto/canal forem controlados. Nenhum ataque, replay ou comprometimento foi observado.
- **Interfaces/arquitetura:** nenhuma interface do Ideal Mesh alterada; sem mudança de arquitetura ou snapshot.
- **Critérios de aceite:** igualdade do conteúdo live/source, caminho sem OpenSSL e exigências Authenticode descritos com limites claros.
- **Verificação executada:** GET HTTPS, comparação de Git blob SHA-1 e SHA-256 e revisão estática de código, testes-fonte e workflows. Testes/builds/instalação não executados.
