# Reserva Labs no computador

Programa para Windows que abre o [Reserva Labs](https://reservaslab049.com.br) numa janela própria, sem abrir o navegador. Ele precisa de internet: as reservas e os avisos chegam ao vivo do site.

## Para quem usa

1. Em [Releases](https://github.com/joaorios34-ai/reserva-labs-desktop/releases/latest), baixe o arquivo que termina em `-setup.exe` e abra.
2. Na primeira vez, o Windows mostra "O Windows protegeu o computador". Toque em **Mais informações** e depois em **Executar assim mesmo**. O aviso aparece porque o programa ainda não tem certificado pago da Microsoft.
3. Entre com o seu e-mail e a sua senha, como no celular.

- **Fechar no X** esconde o programa perto do relógio (bandeja). Para fechar de verdade: botão direito no ícone > **Sair**.
- **Iniciar com o Windows:** botão direito no ícone > **Iniciar com o Windows**. Ele começa escondido na bandeja.
- **Avisos:** com o programa na bandeja, os avisos da coordenação aparecem como notificação do Windows (confere a cada 5 minutos). Clicar abre a aba Avisos. Para desligar: aba Avisos > **Desligar neste computador**.
- **Atualização:** o conteúdo vem do site e está sempre na última versão. O programa em si se atualiza sozinho quando sai versão nova.

## Como funciona

- [Tauri 2](https://tauri.app). A janela usa o WebView2, que já vem no Windows 10 e 11 (instalador de poucos MB).
- `dist/`: tela local "Abrindo…" / "Sem conexão". Confere se o site responde e vai para `https://reservaslab049.com.br/app/`.
- `src-tauri/src/lib.rs`: bandeja, fechar no X escondendo, iniciar com o Windows (`--oculto`), uma cópia só aberta, links de fora abrem no navegador, notificação do Windows e atualização automática.
- O site só alcança um comando do programa: `notificar` (`src-tauri/capabilities/site.json`). Nada de arquivos, programas ou atualização.
- O app do site sabe que está no programa por `window.__TAURI__` (`app/src/lib/push-desktop.js` no repositório do sistema).

## Publicar uma versão

1. Suba a versão em `src-tauri/tauri.conf.json`, `src-tauri/Cargo.toml` e `package.json`.
2. No GitHub: **Actions → Publicar versão → Run workflow** (dá pelo celular). Também funciona criando a tag `v1.0.1`.
3. O GitHub Actions (`.github/workflows/publicar.yml`) gera o instalador, assina a atualização e publica em Releases com o `latest.json`.

A assinatura da atualização usa a chave do Tauri, guardada nos segredos `TAURI_SIGNING_PRIVATE_KEY` e `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`. Ela não tem nada a ver com certificado do Windows. **Se a chave se perder, os programas instalados não se atualizam mais** e todo mundo precisa baixar de novo. Guarde uma cópia fora do computador.

## Rodar no computador (desenvolvimento)

Precisa do Node 22 e do Rust.

```
npm install
npm run tauri dev
```
