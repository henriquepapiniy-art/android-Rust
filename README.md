# android-rust: interface leve para o J1 Ace

Esqueleto da interface em Rust para o Galaxy J1 Ace (SM-J110M), Android 5.1.1 (API 22). A ideia é ir por etapas: primeiro a interface, depois kernel e drivers, se der.

## Estado atual

- `src/lib.rs`: biblioteca carregada pelo `NativeActivity`. Registra os eventos do ciclo de vida em `/sdcard/j1ace-shell.log`.
- `android/AndroidManifest.xml`: manifesto mínimo com `minSdkVersion 22`.
- `.github/workflows/build.yml`: compila para `armeabi-v7a` com API 22, empacota, assina e publica `j1ace-shell.apk` como artefato.
- **Ainda não desenha nada na tela.** A janela fica preta até o próximo passo.

## Restrições do aparelho

- Sem terminal e sem ADB: o build roda no GitHub Actions e o APK é instalado pelo gerenciador de arquivos, com "fontes desconhecidas" permitido.
- Sem logcat: os erros e eventos vão para o arquivo de log no cartão.

## Como gerar o APK

1. Faça push na branch `esqueleto-app` (ou rode o workflow manualmente em **Actions > build-j1ace > Run workflow**).
2. Baixe o artefato `j1ace-shell-apk-api22` na página da execução.
3. Copie o `j1ace-shell.apk` para o aparelho e instale pelo gerenciador de arquivos.
4. Abra o app e veja o arquivo `/sdcard/j1ace-shell.log`.

O APK é assinado com uma chave de depuração gerada no próprio build. Não é para publicar na Play Store.

## Compilar no computador (opcional)

```sh
rustup target add armv7-linux-androideabi
cargo install cargo-ndk
cargo ndk -t armeabi-v7a --platform 22 build --release
```

Isso gera só a biblioteca. O empacotamento está no workflow.

## Próximos passos

1. Testar o APK no J1 Ace e confirmar o log.
2. Desenhar a primeira tela com OpenGL ES 2.0 (ou renderização por software).
3. Só depois avaliar kernel e drivers.
