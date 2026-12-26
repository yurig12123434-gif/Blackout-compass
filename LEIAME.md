# Blackout City - prototipo (NAO COMPILADO ainda)

## Gerar o APK sem PC (GitHub Actions)
1. Crie um repositorio e envie o CONTEUDO deste zip (incluindo a pasta .github).
2. Aba Actions > APK > Run workflow.
3. Baixe o artefato "blackout-city", extraia e instale app-debug.apk no A54.
Se falhar, copie o primeiro "error" do log e mande na conversa.

## No PC
Requer Rust, Android SDK 35, NDK, JDK 17, Gradle 8.10.2 e cargo-ndk.
Rode os comandos "run" de .github/workflows/apk.yml (ajuste ANDROID_NDK_HOME),
depois: adb install -r android/app/build/outputs/apk/debug/app-debug.apk

## Controles
Metade esquerda: andar. Metade direita: olhar. USAR: porta, interruptor, placa.

## Teste
Anote FPS, p95 e p99 em cada preset, no inicio e apos 10 min.

## Fora desta versao
Audio, Rapier (colisao por caixas propria), limite de 60 FPS, escala de resolucao,
ajustes salvos, dispositivo ficticio, area segura real, streaming, rampas.
