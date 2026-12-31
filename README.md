# android-rust: interface leve para o J1 Ace

Esqueleto da interface em Rust para o Galaxy J1 Ace (SM-J110M), Android 5.1.1 (API 22). A ideia é ir por etapas: primeiro a interface, depois kernel e drivers, se der.

## Estado atual

- Programa Rust que grava log em arquivo (`/sdcard/j1ace-shell.log` no aparelho).
- Configuração de build para `armv7-linux-androideabi` com linker da API 22.
- **Ainda não há janela nem APK.** Isso vem no próximo passo.

## Restrições do aparelho

- Sem terminal e sem ADB: o build é feito no computador, e o APK é instalado pelo gerenciador de arquivos (com "fontes desconhecidas" permitido).
- Sem logcat: os erros vão para o arquivo de log no cartão.

## Como compilar no computador (quando houver NDK)

1. Instale o Rust, o target e o `cargo-ndk`:

   ```sh
   rustup target add armv7-linux-androideabi
   cargo install cargo-ndk
   ```

2. Tenha o NDK instalado e aponte `ANDROID_NDK_HOME` para ele.

3. Confirme a arquitetura do aparelho antes de gerar o APK. O alvo mais provável é `armeabi-v7a` (32 bits).

4. Compile para a API 22:

   ```sh
   cargo ndk -t armeabi-v7a --platform 22 build --release
   ```

## Próximos passos

1. Confirmar a arquitetura do J1 Ace (TWRP com terminal, ou app de informações compatível com 5.1).
2. Empacotar em APK com `NativeActivity` e `minSdkVersion 22`.
3. Desenhar a primeira tela com OpenGL ES 2.0 (ou renderização por software).
4. Só depois avaliar kernel e drivers.
